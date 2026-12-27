// SPDX-License-Identifier: AGPL-3.0-only
//! Deliberately narrow local Unix-socket mailbox for Aide IA. An authorized
//! same-user client may read authorized metadata pages or a prepared selection
//! and deposit ONE proposal for GUI review. No track mutations or media access.
use serde::Deserialize;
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
enum Request { Prompt{token:String}, Metadata{token:String}, Search{token:String,query:SearchQuery}, Propose{token:String,proposal:Proposal} }
#[derive(Clone,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SearchQuery {field:String,#[serde(rename="match")] mode:String,value:String,limit:usize,cursor:Option<String>}
struct CatalogAccess {scope:crate::ai_help::Session,cursors:BTreeMap<String,(SearchQuery,String)>}
pub struct ReceivedProposal {pub json:String,pub scope:Option<crate::ai_help::Session>}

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
        Ok(Self{export,prompt:None,session:e.session,aliases,capability,submitted:false,inbox:None,authenticated:0,catalog:None})
    }
    fn new_catalog(path:&Path,capability:String)->Result<Self,String>{
        let scope=crate::ai_help::Session::catalog_scope(path)?;
        let session=scope.token().to_owned();
        Ok(Self{export:Value::Null,prompt:None,session,aliases:BTreeSet::new(),capability,submitted:false,inbox:None,authenticated:0,catalog:Some(CatalogAccess{scope,cursors:BTreeMap::new()})})
    }
    fn search(&mut self,mut query:SearchQuery)->Value{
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
        let token=match &r{Request::Prompt{token}|Request::Metadata{token}|Request::Search{token,..}|Request::Propose{token,..}=>token};
        if !same(token,&self.capability){return json!({"error":"Accès refusé."})}
        if self.authenticated>=MAX_AUTH_REQUESTS{return json!({"error":"Session épuisée, demandez une nouvelle autorisation."})}
        self.authenticated+=1;
        match r{
            Request::Prompt{..}=>if self.submitted{json!({"error":"Proposition déjà déposée."})}else if let Some(text)=self.prompt.as_ref(){json!({"prompt":{"version":1,"session":self.session,"text":text,"scope":if self.catalog.is_some(){"catalog"}else{"selection"}}})}else{json!({"error":"Aucune demande préparée pour cette session."})},
            Request::Metadata{..}=>if self.submitted||self.catalog.is_some(){json!({"error":"Mode catalogue : utilisez une recherche explicite."})}else{json!({"metadata":self.export})},
            Request::Search{query,..}=>self.search(query),
            Request::Propose{proposal:p,..}=>{
                if self.submitted{return json!({"error":"Une proposition a déjà été déposée. Nouvelle autorisation nécessaire."})}
                if !same(&p.session,&self.session)||p.name.trim().is_empty()||p.name.len()>512||p.name.chars().any(char::is_control)||
                   p.tracks.is_empty()||p.tracks.len()>100||!p.tracks.iter().all(|id|self.catalog.as_ref().map(|c|c.scope.has_alias(id)).unwrap_or_else(||self.aliases.contains(id))){
                    return json!({"error":"Proposition hors du périmètre autorisé."})
                }
                self.inbox=Some(json!({"session":p.session,"name":p.name.trim(),"tracks":p.tracks}).to_string());
                self.submitted=true;self.prompt=None;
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
    expires_at:Instant,
}
impl LocalBridge{
    pub fn start(export:Value)->Result<Self,String>{
        let path=std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("Répertoire de session utilisateur absent.")?;
        Self::start_for(&path,export,TTL)
    }
    pub fn start_catalog(path:&Path)->Result<Self,String>{
        let runtime=std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("Répertoire de session utilisateur absent.")?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        Self::start_mailbox(&runtime,Mailbox::new_catalog(path,token)?,TTL)
    }
    /// Prompt is stored only in the authorized in-memory mailbox, never
    /// on disk, and is retrieved via the existing peer/token/TTL gate.
    pub fn start_prompt(export:Value,prompt:&str)->Result<Self,String>{
        let runtime=std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("Répertoire de session utilisateur absent.")?;
        let text=validate_prompt(prompt)?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        let mut mailbox=Mailbox::new(export,token)?;mailbox.prompt=Some(text);
        Self::start_mailbox(&runtime,mailbox,TTL)
    }
    pub fn start_catalog_prompt(path:&Path,prompt:&str)->Result<Self,String>{
        let runtime=std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("Répertoire de session utilisateur absent.")?;
        let text=validate_prompt(prompt)?;
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        let mut mailbox=Mailbox::new_catalog(path,token)?;mailbox.prompt=Some(text);
        Self::start_mailbox(&runtime,mailbox,TTL)
    }
    fn start_for(runtime:&Path,export:Value,ttl:Duration)->Result<Self,String>{
        let token=random_hex().map_err(|_|"Aléa indisponible.")?;
        Self::start_mailbox(runtime,Mailbox::new(export,token)?,ttl)
    }
    fn start_mailbox(runtime:&Path,mailbox:Mailbox,ttl:Duration)->Result<Self,String>{
        if !private_runtime(runtime){return Err("Répertoire de session non privé (0700) ou invalide.".into())}
        let token=mailbox.capability.clone();
        let mailbox=Arc::new(Mutex::new(mailbox));
        let id=random_hex().map_err(|_|"Aléa indisponible.")?;
        let directory=runtime.join(format!("wapititune-ai-{}",&id[..24]));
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
        let owner=uid();let began=Instant::now();let expires_at=began+ttl;
        let worker=thread::Builder::new().name("wapititune-ai-mailbox".into()).spawn(move||{
            while flag.load(Ordering::Acquire)&&began.elapsed()<ttl{
                match listener.accept(){
                    Ok((mut stream,_))=>{
                        // No unbounded read/write: per-operation timeout plus absolute
                        // read budget in read_request. Reject wrong UID before parsing.
                        if peer_uid(&stream).ok()!=Some(owner){continue}
                        let _=stream.set_read_timeout(Some(IO_DEADLINE));
                        let _=stream.set_write_timeout(Some(IO_DEADLINE));
                        let reply=match read_request(&mut stream){
                            Ok(r) if flag.load(Ordering::Acquire)&&began.elapsed()<ttl=>{
                                match box_.lock(){Ok(mut m)=>m.request(r,owner,owner),Err(_)=>json!({"error":"Session indisponible."})}
                            },
                            _=>json!({"error":"Requête invalide ou session expirée."})
                        };
                        if flag.load(Ordering::Acquire)&&began.elapsed()<ttl{if let Ok(mut v)=serde_json::to_vec(&reply){v.push(b'\n');let _=write_reply(&mut stream,&v);}}
                    },
                    Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(20)),
                    Err(_)=>break,
                }
            }
            flag.store(false,Ordering::Release);
            if let Ok(mut m)=box_.lock(){m.inbox=None;m.prompt=None;m.capability.clear();m.export=Value::Null;m.aliases.clear();m.session.clear();m.catalog=None;}
            drop(listener);cleanup(&dir);
        });
        let worker=match worker{Ok(w)=>w,Err(_)=>{cleanup(&directory);return Err("Impossible de lancer la session locale.".into())}};
        Ok(Self{directory,active,mailbox,worker:Some(worker),expires_at})
    }
    pub fn directory(&self)->&Path{&self.directory}
    pub fn active(&self)->bool{self.active.load(Ordering::Acquire)&&Instant::now()<self.expires_at}
    pub fn take_proposal(&self)->Option<ReceivedProposal>{
        if !self.active(){return None}
        let mut m=self.mailbox.try_lock().ok()?;
        if !self.active(){return None}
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
