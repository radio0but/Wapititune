// SPDX-License-Identifier: AGPL-3.0-only
//! Deliberately narrow local Unix-socket mailbox for Aide IA. An authorized
//! same-user client may read authorized metadata pages or a prepared selection
//! and deposit ONE proposal for GUI review. No track mutations or media access.
use serde::Deserialize;
use sha2::{Digest,Sha256};
use serde_json::{Value,json};
use std::{collections::{BTreeSet,BTreeMap},fs::{self,DirBuilder,OpenOptions},io::{self,Read,Write},
    os::{fd::AsRawFd,unix::{fs::{DirBuilderExt,MetadataExt,OpenOptionsExt,PermissionsExt},net::{UnixListener,UnixStream}}},
    path::{Path,PathBuf},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::{Duration,Instant}};
const TTL:Duration=Duration::from_secs(300);
const IO_DEADLINE:Duration=Duration::from_millis(750);
const MAX_REQUEST:usize=32*1024;
const MAX_EXPORT:usize=512*1024;
const MAX_AUTH_REQUESTS:usize=20_000;
const MAX_PROMPT_BYTES:usize=8192;
const REMOTE_TTL:Duration=Duration::from_secs(2*60*60);
const REMOTE_PROMPTS:usize=20;
const DEFERRED_PROMPTS:usize=100;
const REMOTE_QUERIES:usize=128;
pub fn validate_prompt(prompt:&str)->Result<String,String>{
    let value=prompt.trim();
    if value.is_empty()||prompt.len()>MAX_PROMPT_BYTES||prompt.chars().any(|c|c.is_control()&&c!='\n'&&c!='\t'){return Err("Demande locale vide, invalide ou trop longue (8 Kio UTF-8).".into())}
    Ok(value.to_owned())
}

fn random_hex()->io::Result<String>{
    let mut bytes=[0u8;24];fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b|format!("{b:02x}")).collect())
}
fn same(a:&str,b:&str)->bool{a.len()==b.len()&&a.bytes().zip(b.bytes()).fold(0u8,|x,(a,b)|x|(a^b))==0}
fn uid()->u32{unsafe{libc::geteuid()}}
fn peer_uid(stream:&UnixStream)->io::Result<u32>{
    let mut cred=libc::ucred{pid:0,uid:0,gid:0};let mut n=std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let rc=unsafe{libc::getsockopt(stream.as_raw_fd(),libc::SOL_SOCKET,libc::SO_PEERCRED,(&mut cred as *mut libc::ucred).cast(),&mut n)};
    if rc!=0{return Err(io::Error::last_os_error())}
    if n as usize!=std::mem::size_of::<libc::ucred>(){return Err(io::Error::other("Invalid peer credentials"))}
    Ok(cred.uid)
}
fn private_runtime(path:&Path)->bool{
    path.is_absolute()&&path.canonicalize().ok().as_deref()==Some(path)&&fs::symlink_metadata(path).is_ok_and(|m|m.is_dir()&&m.uid()==uid()&&(m.mode()&0o777)==0o700)
}
// Flatpak exposes its app-specific runtime directory to the host without
// granting access to unrelated runtime sockets. Retain all 0700, uid and
// same-peer checks. Use shorter session names there to fit Linux sun_path.
fn configured_runtime()->Result<PathBuf,String>{
    let root=std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("Répertoire de session utilisateur absent.")?;
    let path=if Path::new("/.flatpak-info").is_file(){
        let visible=root.join("app").join("io.github.radio0but.Wapititune");
        // Flatpak 1.18 maps its per-app runtime directory through this
        // particular symlink inside the sandbox; reject every other alias.
        let canonical=visible.canonicalize().map_err(|_|"Répertoire privé Flatpak indisponible.")?;
        let sandbox=Path::new("/run/flatpak/app/io.github.radio0but.Wapititune");
        if canonical!=visible&&canonical!=sandbox{return Err("Répertoire privé Flatpak inattendu.".into())}
        canonical
    }else{root};
    if !private_runtime(&path){return Err("Répertoire de session non privé (0700) ou invalide.".into())}
    Ok(path)
}
fn flatpak_runtime(path:&Path)->bool{
    path.file_name().is_some_and(|v|v=="io.github.radio0but.Wapititune")&&path.parent().and_then(Path::file_name).is_some_and(|v|v=="app")
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Track {id:String,title:String,artist:String,album:String,genre:String,duration_ms:u64}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Export {version:u8,session:String,tracks:Vec<Track>,instruction:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {session:String,name:String,tracks:Vec<String>}
#[derive(Deserialize)]
#[serde(tag="operation",rename_all="snake_case",deny_unknown_fields)]
enum Request { Prompt{token:String}, Metadata{token:String}, Search{token:String,query:SearchQuery}, Propose{token:String,proposal:Proposal},
    RemoteBegin{token:String,prompt:String,confirmed:bool}, RemoteStatus{token:String}, RemoteConfirm{token:String,session:String,review_hash:String,nonce:String,confirmed:bool},RemoteCancel{token:String,session:String} }
#[derive(Clone,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SearchQuery {field:String,#[serde(rename="match")] mode:String,value:String,limit:usize,cursor:Option<String>}
struct CatalogAccess {scope:crate::ai_help::Session,cursors:BTreeMap<String,(SearchQuery,String)>}
pub struct ReceivedProposal {pub json:String,pub scope:Option<crate::ai_help::Session>}
#[derive(Clone,Copy,PartialEq,Eq)]
enum RemoteStage{Idle,Search,AwaitReview,Reviewing,Reviewed,Confirmed,Committing,Created,Queued,QueueApplying,Cancelled,Blocked}
impl RemoteStage{fn name(self)->&'static str{match self{Self::Idle=>"idle",Self::Search=>"search",Self::AwaitReview|Self::Reviewing=>"pending_review",Self::Reviewed=>"reviewed",Self::Confirmed|Self::Committing=>"pending_commit",Self::Created=>"created",Self::Queued=>"queued",Self::QueueApplying=>"local_approval_in_progress",Self::Cancelled=>"cancelled",Self::Blocked=>"verification_required"}}}
struct RemoteLease{path:PathBuf,deferred:bool,count:usize,queries:usize,started:Option<Instant>,stage:RemoteStage,review:Option<Value>,nonce:Option<String>,hash:Option<String>,receipt:Option<Value>}
impl RemoteLease{fn limit(&self)->usize{if self.deferred{DEFERRED_PROMPTS}else{REMOTE_PROMPTS}}fn expired(&self)->bool{self.started.is_some_and(|s|s.elapsed()>=TTL)&&matches!(self.stage,RemoteStage::Search|RemoteStage::AwaitReview|RemoteStage::Reviewing|RemoteStage::Reviewed|RemoteStage::Confirmed)}}


struct Mailbox{
    export:Value,
    prompt:Option<String>,
    session:String,
    aliases:BTreeSet<String>,
    capability:String,
    submitted:bool,
    inbox:Option<String>,
    authenticated:usize,
    catalog:Option<CatalogAccess>,
    remote:Option<RemoteLease>,
}
impl Mailbox{
    fn new(export:Value,capability:String)->Result<Self,String>{
        if export.to_string().len()>MAX_EXPORT{return Err("Sélection trop volumineuse.".into())}
        let e:Export=serde_json::from_value(export.clone()).map_err(|_|"Export local invalide.")?;
        if e.version!=1||e.session.len()!=48||!e.session.bytes().all(|b|b.is_ascii_hexdigit())||e.tracks.is_empty()||e.tracks.len()>100||e.instruction.len()>1024{
            return Err("Export local invalide.".into())
        }
        let mut aliases=BTreeSet::new();
        for t in e.tracks{
            let valid=t.id.strip_prefix('t').and_then(|s|s.parse::<usize>().ok()).is_some_and(|n|(1..=100).contains(&n));
            if !valid||!aliases.insert(t.id)||[t.title,t.artist,t.album,t.genre].iter().any(|v|v.chars().count()>180||v.chars().any(char::is_control)){
                return Err("Métadonnées locales invalides.".into())
            }
            let _=t.duration_ms;
        }
        Ok(Self{export,prompt:None,session:e.session,aliases,capability,submitted:false,inbox:None,authenticated:0,catalog:None,remote:None})
    }
    fn new_catalog(path:&Path,capability:String)->Result<Self,String>{
        let scope=crate::ai_help::Session::catalog_scope(path)?;
        let session=scope.token().to_owned();
        Ok(Self{export:Value::Null,prompt:None,session,aliases:BTreeSet::new(),capability,submitted:false,inbox:None,authenticated:0,catalog:Some(CatalogAccess{scope,cursors:BTreeMap::new()}),remote:None})
    }
    fn remote_expire(&mut self){if self.remote.as_ref().is_some_and(RemoteLease::expired){self.remote_reset(RemoteStage::Cancelled);}}
    fn remote_reset(&mut self,stage:RemoteStage){if let Some(r)=self.remote.as_mut(){r.stage=stage;r.review=None;r.nonce=None;r.hash=None;r.started=None;r.queries=0;r.receipt=None;}self.catalog=None;self.prompt=None;self.inbox=None;self.aliases.clear();self.submitted=false;}
    fn remote_status(&mut self)->Value{self.remote_expire();let Some(r)=self.remote.as_ref()else{return json!({"error":"Mode distant non autorisé."})};
        json!({"remote":{"status":r.stage.name(),"session":self.session,"review":r.review,"nonce":r.nonce,"review_hash":r.hash,"receipt":r.receipt,"remaining_prompts":r.limit().saturating_sub(r.count),"deferred":r.deferred,"expires_seconds":r.started.map(|s|TTL.saturating_sub(s.elapsed()).as_secs()).unwrap_or(0)}})
    }
    fn remote_begin(&mut self,prompt:&str,confirmed:bool)->Value{
        self.remote_expire();let Some(r)=self.remote.as_mut()else{return json!({"error":"Mode distant non autorisé."})};
        if !confirmed||r.count>=r.limit()||!matches!(r.stage,RemoteStage::Idle|RemoteStage::Created|RemoteStage::Queued|RemoteStage::Cancelled){return json!({"error":"Autorisation ou état distant invalide."})}
        let Ok(prompt)=validate_prompt(prompt)else{return json!({"error":"Demande invalide."})};let Ok(scope)=crate::ai_help::Session::catalog_scope(&r.path)else{return json!({"error":"Bibliothèque indisponible."})};
        self.session=scope.token().into();self.catalog=Some(CatalogAccess{scope,cursors:BTreeMap::new()});self.prompt=Some(prompt);self.inbox=None;self.submitted=false;self.aliases.clear();r.count+=1;r.queries=0;r.stage=RemoteStage::Search;r.started=Some(Instant::now());r.review=None;r.nonce=None;r.hash=None;r.receipt=None;self.remote_status()
    }
    fn remote_confirm(&mut self,session:&str,hash:&str,nonce:&str,confirmed:bool)->Value{
        self.remote_expire();let Some(r)=self.remote.as_mut()else{return json!({"error":"Mode distant non autorisé."})};
        if r.deferred||!confirmed||r.stage!=RemoteStage::Reviewed||!same(session,&self.session)||!r.nonce.as_ref().is_some_and(|n|same(n,nonce))||!r.hash.as_ref().is_some_and(|h|same(h,hash)){return json!({"error":"Confirmation distante invalide ou expirée."})}
        r.nonce=None;r.stage=RemoteStage::Confirmed;json!({"remote":{"status":"pending_commit","session":self.session}})
    }
    fn search(&mut self,mut query:SearchQuery)->Value{
        self.remote_expire();if let Some(r)=self.remote.as_mut(){if r.stage!=RemoteStage::Search||r.queries>=REMOTE_QUERIES||query.value.trim().is_empty(){return json!({"error":"Recherche distante hors périmètre."})}r.queries+=1;}
        if self.submitted{return json!({"error":"Une proposition est déjà en attente de confirmation."})}
        let Some(c)=self.catalog.as_mut()else{return json!({"error":"Recherche catalogue non autorisée dans cette session."})};
        let cursor=query.cursor.take();
        let after=if let Some(token)=cursor{
            let Some((prior,after))=c.cursors.remove(&token)else{return json!({"error":"Curseur inconnu ou déjà utilisé."})};
            if prior!=query{return json!({"error":"Le curseur ne correspond pas au critère."})}after
        }else{String::new()};
        match c.scope.search(&query.field,&query.mode,&query.value,&after,query.limit){
            Ok((tracks,next))=>{
                let next_cursor=if let Some(position)=next{
                    let Ok(token)=random_hex()else{return json!({"error":"Curseur indisponible."})};
                    c.cursors.insert(token.clone(),(query,position));Some(token)
                }else{None};
                json!({"search":{"version":1,"session":self.session,"tracks":tracks,"next_cursor":next_cursor}})
            },
            Err(e)=>json!({"error":e})
        }
    }
    fn request(&mut self,r:Request,peer:u32,owner:u32)->Value{
        if peer!=owner{return json!({"error":"Accès refusé."})}
        let token=match &r{Request::Prompt{token}|Request::Metadata{token}|Request::Search{token,..}|Request::Propose{token,..}|Request::RemoteBegin{token,..}|Request::RemoteStatus{token}|Request::RemoteConfirm{token,..}|Request::RemoteCancel{token,..}=>token};
        if !same(token,&self.capability){return json!({"error":"Accès refusé."})}
        if self.authenticated>=MAX_AUTH_REQUESTS{return json!({"error":"Session épuisée, demandez une nouvelle autorisation."})}
        self.authenticated+=1;self.remote_expire();
        match r{
            Request::RemoteBegin{prompt,confirmed,..}=>self.remote_begin(&prompt,confirmed),
            Request::RemoteStatus{..}=>self.remote_status(),
            Request::RemoteConfirm{session,review_hash,nonce,confirmed,..}=>self.remote_confirm(&session,&review_hash,&nonce,confirmed),
            Request::RemoteCancel{session,..}=>{if !same(&session,&self.session)||!self.remote.as_ref().is_some_and(|r|matches!(r.stage,RemoteStage::Search|RemoteStage::AwaitReview|RemoteStage::Reviewing|RemoteStage::Reviewed|RemoteStage::Confirmed)){return json!({"error":"Annulation distante invalide."})}self.remote_reset(RemoteStage::Cancelled);self.remote_status()},
            Request::Prompt{..}=>if self.submitted{json!({"error":"Proposition déjà déposée."})}else if let Some(text)=self.prompt.as_ref(){json!({"prompt":{"version":1,"session":self.session,"text":text,"scope":if self.catalog.is_some(){"catalog"}else{"selection"}}})}else{json!({"error":"Aucune demande préparée pour cette session."})},
            Request::Metadata{..}=>if self.remote.is_some()||self.submitted||self.catalog.is_some(){json!({"error":"Mode catalogue : utilisez une recherche explicite."})}else{json!({"metadata":self.export})},
            Request::Search{query,..}=>self.search(query),
            Request::Propose{proposal:p,..}=>{
                if self.remote.as_ref().is_some_and(|r|r.stage!=RemoteStage::Search)||self.submitted{return json!({"error":"Une proposition a déjà été déposée ou la session est inactive."})}
                if !same(&p.session,&self.session)||p.name.trim().is_empty()||p.name.len()>512||p.name.chars().any(char::is_control)||
                   p.tracks.is_empty()||p.tracks.len()>100||!p.tracks.iter().all(|id|self.catalog.as_ref().map(|c|c.scope.has_alias(id)).unwrap_or_else(||self.aliases.contains(id))){
                    return json!({"error":"Proposition hors du périmètre autorisé."})
                }
                self.inbox=Some(json!({"session":p.session,"name":p.name.trim(),"tracks":p.tracks}).to_string());
                self.submitted=true;self.prompt=None;
                if let Some(r)=self.remote.as_mut(){r.stage=RemoteStage::AwaitReview;return json!({"accepted":true,"remote":true,"message":"Proposition distante en attente de revue. Aucun enregistrement."})}
                json!({"accepted":true,"message":"Proposition en attente de révision et confirmation dans Wapititune. Aucun enregistrement."})
            }
        }
    }
}
/// Owns the short-lived listener and mailbox. Dropping revokes access,
/// waits at most the bounded I/O deadline for current request, then removes
/// only the two known artifacts and the empty session directory.
pub struct LocalBridge{
    directory:PathBuf,
    active:Arc<AtomicBool>,
    mailbox:Arc<Mutex<Mailbox>>,
    worker:Option<thread::JoinHandle<()>>,
    expires_at:Option<Instant>,
}
impl LocalBridge{
    pub fn start(export:Value)->Result<Self,String>{
        let path=configured_runtime()?;
        Self::start_for(&path,export,TTL)
    }
    /// A separately and explicitly enabled local lease, never enabled by default.
    pub fn start_remote_catalog(path:&Path)->Result<Self,String>{
        let runtime=configured_runtime()?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;Self::start_remote_for(&runtime,path,token,REMOTE_TTL)
    }
    pub fn start_deferred_catalog(path:&Path)->Result<Self,String>{
        let runtime=configured_runtime()?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        Self::start_remote_mode(&runtime,path,token,None,true)
    }
    fn start_remote_for(runtime:&Path,path:&Path,token:String,ttl:Duration)->Result<Self,String>{Self::start_remote_mode(runtime,path,token,Some(ttl),false)}
    fn start_remote_mode(runtime:&Path,path:&Path,token:String,ttl:Option<Duration>,deferred:bool)->Result<Self,String>{
        let mut m=Mailbox::new_catalog(path,token)?;m.catalog=None;m.session.clear();m.remote=Some(RemoteLease{path:path.to_owned(),deferred,count:0,queries:0,started:None,stage:RemoteStage::Idle,review:None,nonce:None,hash:None,receipt:None});Self::start_mailbox_until(runtime,m,ttl)
    }
    pub fn start_catalog(path:&Path)->Result<Self,String>{
        let runtime=configured_runtime()?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        Self::start_mailbox(&runtime,Mailbox::new_catalog(path,token)?,TTL)
    }
    /// Prompt is stored only in the authorized in-memory mailbox, never
    /// on disk, and is retrieved via the existing peer/token/TTL gate.
    pub fn start_prompt(export:Value,prompt:&str)->Result<Self,String>{
        let runtime=configured_runtime()?;
        let text=validate_prompt(prompt)?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        let mut mailbox=Mailbox::new(export,token)?;mailbox.prompt=Some(text);
        Self::start_mailbox(&runtime,mailbox,TTL)
    }
    pub fn start_catalog_prompt(path:&Path,prompt:&str)->Result<Self,String>{
        let runtime=configured_runtime()?;
        let text=validate_prompt(prompt)?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        let mut mailbox=Mailbox::new_catalog(path,token)?;mailbox.prompt=Some(text);
        Self::start_mailbox(&runtime,mailbox,TTL)
    }
    fn start_for(runtime:&Path,export:Value,ttl:Duration)->Result<Self,String>{
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        Self::start_mailbox(runtime,Mailbox::new(export,token)?,ttl)
    }
    fn start_mailbox(runtime:&Path,mailbox:Mailbox,ttl:Duration)->Result<Self,String>{Self::start_mailbox_until(runtime,mailbox,Some(ttl))}
    fn start_mailbox_until(runtime:&Path,mailbox:Mailbox,ttl:Option<Duration>)->Result<Self,String>{
        if !private_runtime(runtime){return Err("Répertoire de session non privé (0700) ou invalide.".into())}
        let token=mailbox.capability.clone();let remote=mailbox.remote.is_some();
        let mailbox=Arc::new(Mutex::new(mailbox));
        let id=random_hex().map_err(|_|"Aléa indisponible.")?;
        let prefix=if flatpak_runtime(runtime){if remote{"wapiti-r-"}else{"wapiti-l-"}}else if remote{"wapititune-ai-remote-"}else{"wapititune-ai-"};
        let directory=runtime.join(format!("{prefix}{}",&id[..24]));
        DirBuilder::new().mode(0o700).create(&directory).map_err(|_|"Impossible de créer la session locale.")?;
        let sock=directory.join("bridge.sock");let cap=directory.join("capability");
        let init=(||->io::Result<UnixListener>{
            let listener=UnixListener::bind(&sock)?;
            fs::set_permissions(&sock,fs::Permissions::from_mode(0o600))?;
            let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&cap)?;
            f.write_all(token.as_bytes())?;f.sync_all()?;
            listener.set_nonblocking(true)?;Ok(listener)
        })();
        let listener=match init{Ok(l)=>l,Err(_)=>{cleanup(&directory);return Err("Impossible d'initialiser le pont local.".into())}};
        let active=Arc::new(AtomicBool::new(true));
        let (flag,box_,dir)=(active.clone(),mailbox.clone(),directory.clone());
        let owner=uid();let began=Instant::now();let expires_at=ttl.map(|t|began+t);
        let worker=thread::Builder::new().name("wapititune-ai-mailbox".into()).spawn(move||{
            while flag.load(Ordering::Acquire)&&ttl.is_none_or(|t|began.elapsed()<t){
                match listener.accept(){
                    Ok((mut stream,_))=>{
                        // No unbounded read/write: per-operation timeout plus absolute
                        // read budget in read_request. Reject wrong UID before parsing.
                        if peer_uid(&stream).ok()!=Some(owner){continue}
                        let _=stream.set_read_timeout(Some(IO_DEADLINE));
                        let _=stream.set_write_timeout(Some(IO_DEADLINE));
                        let reply=match read_request(&mut stream){
                            Ok(r) if flag.load(Ordering::Acquire)&&ttl.is_none_or(|t|began.elapsed()<t)=>{
                                match box_.lock(){Ok(mut m)=>m.request(r,owner,owner),Err(_)=>json!({"error":"Session indisponible."})}
                            },
                            _=>json!({"error":"Requête invalide ou session expirée."})
                        };
                        if flag.load(Ordering::Acquire)&&ttl.is_none_or(|t|began.elapsed()<t){if let Ok(mut v)=serde_json::to_vec(&reply){v.push(b'\n');let _=write_reply(&mut stream,&v);}}
                    },
                    Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(20)),
                    Err(_)=>break,
                }
            }
            flag.store(false,Ordering::Release);
            if let Ok(mut m)=box_.lock(){m.inbox=None;m.prompt=None;m.capability.clear();m.export=Value::Null;m.aliases.clear();m.session.clear();m.catalog=None;m.remote=None;}
            drop(listener);cleanup(&dir);
        });
        let worker=match worker{Ok(w)=>w,Err(_)=>{cleanup(&directory);return Err("Impossible de lancer la session locale.".into())}};
        Ok(Self{directory,active,mailbox,worker:Some(worker),expires_at})
    }
    pub fn directory(&self)->&Path{&self.directory}
    pub fn active(&self)->bool{self.active.load(Ordering::Acquire)&&self.expires_at.is_none_or(|t|Instant::now()<t)}
    pub fn remote_ui_state(&self)->Value{if !self.active(){return json!({"active":false})}let Ok(mut m)=self.mailbox.try_lock()else{return json!({"active":true,"status":"busy"})};m.remote_expire();match m.remote.as_ref(){Some(r)=>json!({"active":true,"status":r.stage.name(),"remaining_prompts":r.limit().saturating_sub(r.count),"deferred":r.deferred,"expires_seconds":self.expires_at.map(|t|t.saturating_duration_since(Instant::now()).as_secs())}),None=>json!({"active":false})}}
    pub fn remote_publish_review(&self,session:&str,review:Value,authority:&str)->bool{if !self.active(){return false}let Ok(mut m)=self.mailbox.lock()else{return false};m.remote_expire();if !same(session,&m.session){return false}let Some(r)=m.remote.as_mut()else{return false};if r.deferred||r.stage!=RemoteStage::Reviewing{return false}let Ok(nonce)=random_hex()else{return false};let hash=format!("{:x}",Sha256::digest(json!({"session":session,"review":review,"authority":authority}).to_string().as_bytes()));r.review=Some(review);r.nonce=Some(nonce);r.hash=Some(hash);r.stage=RemoteStage::Reviewed;true}
    pub fn remote_deferred(&self)->bool{self.mailbox.lock().ok().and_then(|m|m.remote.as_ref().map(|r|r.deferred)).unwrap_or(false)}
    /// This receipt proves only the inbox write, not a created playlist.
    pub fn remote_publish_queued(&self,session:&str,receipt:Value)->bool{
        if !self.active(){return false}let Ok(mut m)=self.mailbox.lock()else{return false};
        if !same(session,&m.session){return false}let Some(r)=m.remote.as_mut()else{return false};
        if !r.deferred||r.stage!=RemoteStage::Reviewing{return false}
        r.stage=RemoteStage::Queued;r.started=None;r.nonce=None;r.hash=None;r.review=None;r.receipt=Some(receipt);m.catalog=None;m.inbox=None;m.prompt=None;true
    }
    pub fn remote_pause_for_local_approval(&self)->bool{
        if !self.active(){return false}let Ok(mut m)=self.mailbox.lock()else{return false};m.remote_expire();
        let Some(r)=m.remote.as_mut()else{return false};if !r.deferred||!matches!(r.stage,RemoteStage::Idle|RemoteStage::Queued|RemoteStage::Cancelled|RemoteStage::Blocked){return false}
        r.stage=RemoteStage::QueueApplying;true
    }
    pub fn remote_resume_after_local_approval(&self,index:&Path)->bool{
        if !self.active(){return false}let Ok(mut m)=self.mailbox.lock()else{return false};
        let Some(r)=m.remote.as_mut()else{return false};if !r.deferred||r.stage!=RemoteStage::QueueApplying{return false}
        r.path=index.to_owned();r.stage=RemoteStage::Idle;r.started=None;r.receipt=None;m.session.clear();true
    }
    pub fn remote_take_confirmed(&self)->Option<String>{if !self.active(){return None}let mut m=self.mailbox.try_lock().ok()?;m.remote_expire();let r=m.remote.as_mut()?;if r.stage!=RemoteStage::Confirmed{return None}r.stage=RemoteStage::Committing;Some(m.session.clone())}
    pub fn remote_fail(&self,session:&str){if let Ok(mut m)=self.mailbox.lock(){if same(session,&m.session)&&m.remote.is_some(){m.remote_reset(RemoteStage::Blocked);}}}
    pub fn remote_finish(&self,session:&str,new_path:&Path,receipt:Value)->bool{if !self.active(){return false}let Ok(mut m)=self.mailbox.lock()else{return false};if !same(session,&m.session){return false}let Some(r)=m.remote.as_mut()else{return false};if r.stage!=RemoteStage::Committing{return false}r.path=new_path.to_owned();r.stage=RemoteStage::Created;r.started=None;r.nonce=None;r.hash=None;r.review=None;r.receipt=Some(receipt);m.catalog=None;m.inbox=None;m.prompt=None;true}
    pub fn take_proposal(&self)->Option<ReceivedProposal>{
        if !self.active(){return None}
        let mut m=self.mailbox.try_lock().ok()?;
        if !self.active(){return None}
        m.remote_expire();if let Some(r)=m.remote.as_mut(){if r.stage!=RemoteStage::AwaitReview{return None}r.stage=RemoteStage::Reviewing;}
        let json=m.inbox.take()?;
        let scope=m.catalog.take().map(|c|c.scope);
        Some(ReceivedProposal{json,scope})
    }
}
impl Drop for LocalBridge{
    fn drop(&mut self){
        self.active.store(false,Ordering::Release);
        if let Some(w)=self.worker.take(){let _=w.join();}
    }
}
fn cleanup(dir:&Path){
    // Never recursively delete a directory or unrelated artifact.
    if !private_runtime(dir){return}
    let _=fs::remove_file(dir.join("capability"));let _=fs::remove_file(dir.join("bridge.sock"));let _=fs::remove_dir(dir);
}
fn read_request(stream:&mut UnixStream)->Result<Request,()>{
    // Non-buffered small reads, absolute deadline defeats slow partial input.
    let started=Instant::now();let mut bytes=Vec::new();let mut buf=[0u8;1024];
    loop{
        let elapsed=started.elapsed();if elapsed>=IO_DEADLINE{return Err(())}
        stream.set_read_timeout(Some(IO_DEADLINE-elapsed)).map_err(|_|())?;
        let n=stream.read(&mut buf).map_err(|_|())?;if n==0{return Err(())}
        if let Some(i)=buf[..n].iter().position(|b|*b==b'\n'){
            if i+1!=n||bytes.len()+i>MAX_REQUEST{return Err(())}
            bytes.extend_from_slice(&buf[..i]);break
        }
        if bytes.len()+n>MAX_REQUEST{return Err(())}
        bytes.extend_from_slice(&buf[..n])
    }
    serde_json::from_slice(&bytes).map_err(|_|())
}

fn write_reply(stream:&mut UnixStream,mut bytes:&[u8])->io::Result<()>{
    let start=Instant::now();
    while !bytes.is_empty(){
        let remaining=IO_DEADLINE.checked_sub(start.elapsed()).ok_or(io::Error::other("Write deadline"))?;
        if remaining.is_zero(){return Err(io::Error::other("Write deadline"))}
        stream.set_write_timeout(Some(remaining))?;
        let n=stream.write(bytes)?;if n==0{return Err(io::Error::other("Write closed"))}
        bytes=&bytes[n..];
    }
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    fn export()->Value{json!({"version":1,"session":"a".repeat(48),"instruction":"data only","tracks":[{"id":"t1","title":"Fictional A","artist":"Artist","album":"Album","genre":"Rock","duration_ms":100},{"id":"t2","title":"Fictional B","artist":"Artist","album":"Album","genre":"Rock","duration_ms":200}]})}
    fn runtime()->PathBuf{
        let p=std::env::temp_dir().join(format!("wp-ai-{}",&random_hex().unwrap()[..12]));
        DirBuilder::new().mode(0o700).create(&p).unwrap();p
    }
    fn send(p:&Path,r:Value)->Value{
        let mut s=UnixStream::connect(p.join("bridge.sock")).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        assert_eq!(peer_uid(&s).unwrap(),uid());
        s.write_all(format!("{r}\n").as_bytes()).unwrap();
        let mut result=String::new();s.read_to_string(&mut result).unwrap();
        serde_json::from_str(&result).unwrap()
    }
    #[test]
    fn mailbox_socket_permissions_auth_scope_replay_revoke_and_expiry(){
        let runtime=runtime();let bridge=LocalBridge::start_for(&runtime,export(),Duration::from_secs(3)).unwrap();
        let p=bridge.directory().to_owned();let token=fs::read_to_string(p.join("capability")).unwrap();
        assert_eq!(fs::metadata(&p).unwrap().mode()&0o777,0o700);
        assert_eq!(fs::metadata(p.join("bridge.sock")).unwrap().mode()&0o777,0o600);
        assert_eq!(fs::metadata(p.join("capability")).unwrap().mode()&0o777,0o600);
        assert!(send(&p,json!({"operation":"metadata","token":"wrong"}))["error"].is_string());
        assert!(send(&p,json!({"operation":"metadata"}))["error"].is_string());
        assert_eq!(send(&p,json!({"operation":"metadata","token":token}))["metadata"],export());
        assert!(send(&p,json!({"operation":"delete","token":token}))["error"].is_string());
        assert!(send(&p,json!({"operation":"propose","token":token,"proposal":{"session":"a".repeat(48),"name":"Mix","tracks":["t3"]}}))["error"].is_string());
        let r=json!({"operation":"propose","token":token,"proposal":{"session":"a".repeat(48),"name":"Mix","tracks":["t2","t1","t2"]}});
        assert_eq!(send(&p,r.clone())["accepted"],true);
        assert!(send(&p,r)["error"].is_string());
        assert_eq!(serde_json::from_str::<Value>(&bridge.take_proposal().unwrap().json).unwrap()["tracks"],json!(["t2","t1","t2"]));
        assert!(bridge.take_proposal().is_none());drop(bridge);assert!(!p.exists());
        let bridge=LocalBridge::start_for(&runtime,export(),Duration::from_millis(90)).unwrap();
        let p=bridge.directory().to_owned();
        thread::sleep(Duration::from_millis(200));assert!(!bridge.active()&&!p.exists());drop(bridge);
        fs::remove_dir(runtime).unwrap();
    }
    #[test]
    fn flatpak_app_runtime_isolated_socket_and_cli(){
        let root=runtime();let app=root.join("app");fs::create_dir(&app).unwrap();let private=app.join("io.github.radio0but.Wapititune");
        DirBuilder::new().mode(0o700).create(&private).unwrap();
        assert!(flatpak_runtime(&private));assert!(private_runtime(&private));
        let bridge=LocalBridge::start_for(&private,export(),Duration::from_secs(10)).unwrap();
        let dir=bridge.directory().to_owned();assert!(dir.file_name().unwrap().to_string_lossy().starts_with("wapiti-l-"));
        let helper=Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/wapititune-assistant.py");
        let cli=|op:&str,args:&[&str]|{let out=std::process::Command::new("python3").arg(&helper).arg(op).args(args).env("XDG_RUNTIME_DIR",&root).output().unwrap();assert!(out.status.success(),"{:?}",out);serde_json::from_slice::<Value>(&out.stdout).unwrap()};
        assert_eq!(cli("list",&[])["sessions"],json!([dir.to_str().unwrap()]));
        assert_eq!(cli("metadata",&[dir.to_str().unwrap()]),export());
        let alias=Path::new("/run/flatpak/app/io.github.radio0but.Wapititune").join(dir.file_name().unwrap());
        assert_eq!(cli("metadata",&[alias.to_str().unwrap()]),export());
        assert_eq!(fs::metadata(dir.join("bridge.sock")).unwrap().mode()&0o777,0o600);
        drop(bridge);assert!(!dir.exists());fs::remove_dir(private).unwrap();fs::remove_dir(app).unwrap();fs::remove_dir(root).unwrap();
    }
    #[test]
    fn remote_lease_separate_review_nonce_and_expiry(){
        let runtime=runtime();let db=runtime.join("fixture.sqlite");crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Persistent ID":"1111111111111111","Name":"Fictional A","Artist":"Fictional"},"2":{"Track ID":2,"Persistent ID":"2222222222222222","Name":"Fictional B","Artist":"Fictional"}},"Playlists":[]}),&db).unwrap();let before=fs::read(&db).unwrap();
        let bridge=LocalBridge::start_remote_for(&runtime,&db,"a".repeat(48),Duration::from_secs(10)).unwrap();let dir=bridge.directory().to_owned();let token=fs::read_to_string(dir.join("capability")).unwrap();
        let request=|v:Value|{let mut v=v;v["token"]=json!(token);send(&dir,v)};
        assert!(request(json!({"operation":"search","query":{"field":"artist","match":"exact","value":"Fictional","limit":2}}))["error"].is_string());
        assert!(request(json!({"operation":"remote_begin","prompt":"Fictional request","confirmed":false}))["error"].is_string());
        assert!(bridge.mailbox.lock().unwrap().request(Request::RemoteBegin{token:token.clone(),prompt:"Fictional".into(),confirmed:true},uid().wrapping_add(1),uid())["error"].is_string());
        let begin=request(json!({"operation":"remote_begin","prompt":"Fictional request","confirmed":true}));let session=begin["remote"]["session"].as_str().unwrap().to_owned();let result=request(json!({"operation":"search","query":{"field":"artist","match":"exact","value":"Fictional","limit":2}}));let a=result["search"]["tracks"][0]["id"].as_str().unwrap();let b=result["search"]["tracks"][1]["id"].as_str().unwrap();
        assert!(request(json!({"operation":"search","query":{"field":"title","match":"contains","value":"","limit":100}}))["error"].is_string());
        assert_eq!(request(json!({"operation":"propose","proposal":{"session":session,"name":"Fictional","tracks":[a,b,a]}}))["remote"],true);
        assert!(bridge.remote_take_confirmed().is_none());let mut received=bridge.take_proposal().unwrap();let review=received.scope.as_mut().unwrap().review(&db,&received.json).unwrap();assert!(bridge.remote_publish_review(&session,review,"synthetic revision"));let info=request(json!({"operation":"remote_status"}));let n=info["remote"]["nonce"].as_str().unwrap();let h=info["remote"]["review_hash"].as_str().unwrap();
        assert!(request(json!({"operation":"remote_confirm","session":session,"nonce":n,"review_hash":h,"confirmed":false}))["error"].is_string());assert!(request(json!({"operation":"remote_confirm","session":session,"nonce":"bad","review_hash":h,"confirmed":true}))["error"].is_string());
        assert_eq!(request(json!({"operation":"remote_confirm","session":session,"nonce":n,"review_hash":h,"confirmed":true}))["remote"]["status"],"pending_commit");assert!(request(json!({"operation":"remote_confirm","session":session,"nonce":n,"review_hash":h,"confirmed":true}))["error"].is_string());assert_eq!(bridge.remote_take_confirmed().as_deref(),Some(session.as_str()));assert!(bridge.remote_take_confirmed().is_none());
        let(_,ids)=received.scope.take().unwrap().consume(&db,true).unwrap();assert_eq!(ids,vec!["1","2","1"]);assert_eq!(before,fs::read(&db).unwrap());assert!(bridge.remote_finish(&session,&db,json!({"name":"Fictional","track_count":3,"playlist_pid":"synthetic"})));let second=request(json!({"operation":"remote_begin","prompt":"Another fictional request","confirmed":true}));assert_ne!(second["remote"]["session"],session);bridge.mailbox.lock().unwrap().remote.as_mut().unwrap().started=Some(Instant::now()-TTL);assert_eq!(request(json!({"operation":"remote_status"}))["remote"]["status"],"cancelled");assert!(request(json!({"operation":"search","query":{"field":"artist","match":"exact","value":"Fictional","limit":2}}))["error"].is_string());drop(bridge);assert!(!dir.exists());fs::remove_file(db).unwrap();fs::remove_dir(runtime).unwrap();
    }
    #[test]
    fn prompt_is_bounded_scoped_and_memory_only(){
        assert!(validate_prompt("   ").is_err());assert!(validate_prompt(&"é".repeat(4097)).is_err());assert!(validate_prompt("bad\0text").is_err());
        let runtime=runtime();let mut mailbox=Mailbox::new(export(),"a".repeat(48)).unwrap();mailbox.prompt=Some(validate_prompt("  Une liste fictive\nMerci  ").unwrap());
        assert!(mailbox.request(Request::Prompt{token:"a".repeat(48)},uid().wrapping_add(1),uid())["error"].is_string());
        let bridge=LocalBridge::start_mailbox(&runtime,mailbox,Duration::from_secs(2)).unwrap();
        let p=bridge.directory().to_owned();let token=fs::read_to_string(p.join("capability")).unwrap();
        assert!(send(&p,json!({"operation":"prompt","token":"wrong"}))["error"].is_string());
        let answer=send(&p,json!({"operation":"prompt","token":token}));
        assert_eq!(answer["prompt"],json!({"version":1,"session":"a".repeat(48),"scope":"selection","text":"Une liste fictive\nMerci"}));
        let names=fs::read_dir(&p).unwrap().map(|r|r.unwrap().file_name().to_string_lossy().into_owned()).collect::<BTreeSet<_>>();
        assert_eq!(names,BTreeSet::from(["bridge.sock".to_owned(),"capability".to_owned()]));
        assert_eq!(send(&p,json!({"operation":"propose","token":token,"proposal":{"session":"a".repeat(48),"name":"Mix","tracks":["t1"]}}))["accepted"],true);
        assert!(send(&p,json!({"operation":"prompt","token":token}))["error"].is_string());
        drop(bridge);assert!(!p.exists());fs::remove_dir(runtime).unwrap();
    }
    #[test]
    fn peer_uid_check_and_no_arbitrary_export(){
        let mut mailbox=Mailbox::new(export(),"secret".into()).unwrap();
        assert!(mailbox.request(Request::Metadata{token:"secret".into()},uid().wrapping_add(1),uid())["error"].is_string());
        let mut bad=export();bad["tracks"][0]["Location"]=json!("file:///private/secret");
        assert!(Mailbox::new(bad,"secret".into()).is_err());
        let runtime=runtime();fs::set_permissions(&runtime,fs::Permissions::from_mode(0o755)).unwrap();
        assert!(LocalBridge::start_for(&runtime,export(),TTL).is_err());fs::remove_dir(runtime).unwrap();
    }
}

#[cfg(test)]
mod catalog_tests{
    use super::*;
    #[test]
    fn forty_thousand_catalogue_search_is_bounded_and_aliases_stable(){
        let dir=std::env::temp_dir().join(format!("wp-catalog-{}",&random_hex().unwrap()[..12]));
        DirBuilder::new().mode(0o700).create(&dir).unwrap();
        struct Clean(PathBuf);impl Drop for Clean{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
        let _clean=Clean(dir.clone());let db=dir.join("catalog.sqlite");
        let mut tracks=serde_json::Map::new();
        for i in 1..=40000{
            let artist=if i<=120{"Étoile Fiction".to_owned()}else if i<=125{"Boogie Fiction".to_owned()}else{format!("Noise artist {}",i%1000)};
            tracks.insert(i.to_string(),json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":format!("Synthetic catalogue item {i:05}"),"Artist":artist,"Album":"Fictional album","Genre":"Rock","Location":"/private/not-a-real-file","Comments":"private tag","Total Time":1000,"Year":2001,"Rating":80,"Play Count":7}));
        }
        crate::catalog::build_catalog(&json!({"Tracks":tracks,"Playlists":[]}),&db).unwrap();
        let original=fs::read(&db).unwrap();let token="a".repeat(48);
        let mut m=Mailbox::new_catalog(&db,token.clone()).unwrap();
        let run=|m:&mut Mailbox,query:Value|{let req:Request=serde_json::from_value(json!({"operation":"search","token":token,"query":query})).unwrap();m.request(req,uid(),uid())};
        let first=std::time::Instant::now();
        let a=run(&mut m,json!({"field":"artist","match":"exact","value":"ÉTOILE FICTION","limit":100}));
        eprintln!("40k exact artist first page: {:.2} ms",first.elapsed().as_secs_f64()*1000.0);
        let rows=a["search"]["tracks"].as_array().unwrap();assert_eq!(rows.len(),100);
        assert!(!a.to_string().contains("private"));assert!(rows.iter().all(|r|r["artist"]=="Étoile Fiction"));
        assert_eq!(rows[0]["year"],2001);assert_eq!(rows[0]["rating"],80);assert_eq!(rows[0]["play_count"],7);assert!(rows[0]["persistent_id"].is_string());
        let mut cursor=None;let mut seen=0;
        for _ in 0..400 {
            let mut query=json!({"field":"title","match":"contains","value":"","limit":100});
            if let Some(c)=cursor.take(){query["cursor"]=c;}
            let page=run(&mut m,query);seen+=page["search"]["tracks"].as_array().unwrap().len();
            cursor=page["search"].get("next_cursor").cloned().filter(|v|!v.is_null());
        }
        assert_eq!(seen,40000);assert!(cursor.is_none());
        let cursor=a["search"]["next_cursor"].as_str().unwrap();
        let b=run(&mut m,json!({"field":"artist","match":"exact","value":"ÉTOILE FICTION","limit":100,"cursor":cursor}));
        assert_eq!(b["search"]["tracks"].as_array().unwrap().len(),20);assert!(b["search"]["next_cursor"].is_null());
        assert!(run(&mut m,json!({"field":"artist","match":"exact","value":"ÉTOILE FICTION","limit":100,"cursor":cursor}))["error"].is_string());
        let c=run(&mut m,json!({"field":"artist","match":"contains","value":"Boogie","limit":10}));
        assert_eq!(c["search"]["tracks"].as_array().unwrap().len(),5);
        let same=run(&mut m,json!({"field":"title","match":"exact","value":rows[0]["title"],"limit":1}));
        assert_eq!(same["search"]["tracks"][0]["id"],rows[0]["id"]);
        assert!(run(&mut m,json!({"field":"artist; DROP TABLE","match":"exact","value":"fiction","limit":1}))["error"].is_string());
        assert!(run(&mut m,json!({"field":"artist","match":"contains","value":"a","limit":100}))["error"].is_string());
        assert!(run(&mut m,json!({"field":"artist","match":"exact","value":"' OR 1=1 --","limit":1}))["search"]["tracks"].as_array().unwrap().is_empty());
        assert!(run(&mut m,json!({"field":"title","match":"contains","value":"Synthetic","limit":101}))["error"].is_string());
        assert!(m.request(Request::Metadata{token:token.clone()},uid(),uid())["error"].is_string());
        let session=a["search"]["session"].as_str().unwrap();
        let p=json!({"session":session,"name":"Mix","tracks":[rows[0]["id"],c["search"]["tracks"][0]["id"],rows[0]["id"]]});
        let invalid=json!({"session":session,"name":"Mix","tracks":["c_fabricated"]});
        let submit=|m:&mut Mailbox,p:Value|m.request(serde_json::from_value(json!({"operation":"propose","token":token,"proposal":p})).unwrap(),uid(),uid());
        assert!(submit(&mut m,invalid)["error"].is_string());assert_eq!(submit(&mut m,p.clone())["accepted"],true);assert!(submit(&mut m,p)["error"].is_string());
        let received=m.inbox.take().unwrap();let mut scope=m.catalog.take().unwrap().scope;
        assert_eq!(scope.review(&db,&received).unwrap()["tracks"][0]["title"],rows[0]["title"]);
        assert!(scope.consume(&db,false).is_err());
        assert_eq!(fs::read(&db).unwrap(),original);
    }
}
