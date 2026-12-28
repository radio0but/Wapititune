// SPDX-License-Identifier: AGPL-3.0-only
//! Linux system-browser authorization. Tokens remain in memory; no inference.
use crate::siwc_protocol as protocol;
#[path = "siwc_callback_page.rs"]
mod callback_page;
use callback_page::Language;
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::{fs::{self,File,OpenOptions},io::{Read,Write},net::{TcpListener,TcpStream,Ipv4Addr},os::fd::{AsRawFd,FromRawFd},os::unix::{fs::{MetadataExt,OpenOptionsExt,DirBuilderExt},process::CommandExt},path::{Path,PathBuf},process::{Command,Stdio},sync::{Arc,atomic::{AtomicBool,Ordering},mpsc},thread,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
const JWKS:&str="https://auth.openai.com/.well-known/jwks.json";
const REVOKE:&str="https://auth.openai.com/api/accounts/oauth/revoke";
const MAX_BODY:usize=1024*1024;
const TTL:Duration=Duration::from_secs(600);
type Result<T>=std::result::Result<T,&'static str>;
fn uid()->u32{unsafe{libc::geteuid()}}
fn now()->Result<u64>{Ok(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|"Horloge invalide")?.as_secs())}
fn client_id(id:&str)->bool{id.starts_with("oaiapp_")&&id.len()>7&&id.len()<=256&&id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-')}
fn safe_string(s:&str,max:usize)->bool{!s.is_empty()&&s.len()<=max&&!s.chars().any(char::is_control)}
fn private_dir(path:&Path)->Result<()> {
    let m=fs::symlink_metadata(path).map_err(|_|"Répertoire compte inaccessible")?;
    if !m.is_dir()||m.uid()!=uid()||m.mode()&0o777!=0o700||fs::canonicalize(path).ok().as_deref()!=Some(path){return Err("Répertoire compte non privé")};Ok(())
}
fn read_private(path:&Path)->Result<Vec<u8>>{
    let mut f=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|_|"Profil compte inaccessible")?;
    let m=f.metadata().map_err(|_|"Profil compte inaccessible")?;
    if !m.is_file()||m.uid()!=uid()||m.mode()&0o777!=0o600||m.nlink()!=1||m.len()>MAX_BODY as u64{return Err("Profil compte non privé")}
    let mut b=vec![];std::io::Read::by_ref(&mut f).take(MAX_BODY as u64+1).read_to_end(&mut b).map_err(|_|"Profil compte illisible")?;
    if b.len()>MAX_BODY{return Err("Profil compte trop grand")}Ok(b)
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Registration{client_id:String,subject:String,email:String}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Profiles{host:String,registrations:Vec<Registration>}
struct Store{dir:PathBuf,_lock:File,profiles:Profiles}
impl Drop for Store{fn drop(&mut self){unsafe{libc::flock(self._lock.as_raw_fd(),libc::LOCK_UN);}}}
impl Store{
    fn open()->Result<Self>{let parent=crate::settings::settings_path().map_err(|_|"Préférences indisponibles")?.parent().ok_or("Préférences indisponibles")?.to_owned();
        // Settings are already initialized by the app. Never write outside the explicit config root.
        let root=fs::canonicalize(&parent).map_err(|_|"Préférences indisponibles")?;
        let m=fs::metadata(&root).map_err(|_|"Préférences indisponibles")?;if !m.is_dir()||m.uid()!=uid()||m.mode()&0o022!=0{return Err("Préférences non privées")}
        Self::at(root.join("siwc"))
    }
    fn at(dir:PathBuf)->Result<Self>{
        match fs::DirBuilder::new().mode(0o700).create(&dir){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},_=>return Err("Création du profil impossible")}
        private_dir(&dir)?;
        let lock=OpenOptions::new().read(true).write(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(dir.join("lock")).map_err(|_|"Verrou de compte indisponible")?;
        let m=lock.metadata().map_err(|_|"Verrou invalide")?;if !m.is_file()||m.uid()!=uid()||m.mode()&0o777!=0o600||m.nlink()!=1{return Err("Verrou invalide")}
        if unsafe{libc::flock(lock.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}!=0{return Err("Une autre connexion est en cours")}
        let file=dir.join("profiles.json");
        let profiles=match fs::symlink_metadata(&file){Ok(_)=>serde_json::from_slice::<Profiles>(&read_private(&file)?).map_err(|_|"Profil compte invalide")?,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Profiles{host:protocol::new_host_id()?,registrations:vec![]},_=>return Err("Profil compte inaccessible")};
        if profiles.registrations.len()>32||profiles.registrations.iter().any(|v|!client_id(&v.client_id)||!safe_string(&v.subject,512)||!safe_string(&v.email,320)) {return Err("Profil compte invalide")}
        // Reuse Attempt's host-validation, without network or side effects.
        protocol::Attempt::begin(&profiles.host,None,1455,false)?;
        let store=Self{dir,_lock:lock,profiles};if !file.exists(){store.save()?}Ok(store)
    }
    fn save(&self)->Result<()>{private_dir(&self.dir)?;let dst=self.dir.join("profiles.json");
        if fs::symlink_metadata(&dst).is_ok(){read_private(&dst)?;}
        let tmp=self.dir.join(format!(".profiles-{}",protocol::new_host_id()?.replace(':',"-")));
        let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&tmp).map_err(|_|"Enregistrement du profil impossible")?;
        let result=(||{let bytes=serde_json::to_vec(&self.profiles).map_err(|_|"Profil invalide")?;f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|_|"Enregistrement du profil impossible")?;fs::rename(&tmp,&dst).map_err(|_|"Enregistrement du profil impossible")?;File::open(&self.dir).and_then(|d|d.sync_all()).map_err(|_|"Enregistrement du profil incertain")?;Ok(())})();if result.is_err(){let _=fs::remove_file(&tmp);}result
    }
    fn register(&mut self,reg:Registration)->Result<()> {
        if let Some(old)=self.profiles.registrations.iter_mut().find(|r|r.client_id==reg.client_id){if old.subject!=reg.subject{return Err("Identité différente du compte choisi")}*old=reg;}else{if self.profiles.registrations.len()>=32{return Err("Trop de profils")}self.profiles.registrations.push(reg);}
        self.save()
    }
}
/// Only known public metadata, never a token. An empty store is not created by browsing settings.
pub fn profiles()->Result<Value>{let parent=crate::settings::settings_path().map_err(|_|"Préférences indisponibles")?;let dir=parent.parent().ok_or("Préférences indisponibles")?.join("siwc");if !dir.exists(){return Ok(json!([]))}let s=Store::open()?;Ok(json!(s.profiles.registrations.iter().enumerate().map(|(i,r)|json!({"id":i,"email":r.email})).collect::<Vec<_>>()))}
fn b64(s:&str)->Result<Vec<u8>>{if s.len()>90_000||s.len()%4==1{return Err("Jeton invalide")};let mut out=Vec::new();let mut acc=0u32;let mut bits=0;for b in s.bytes(){let v=match b{b'A'..=b'Z'=>b-b'A',b'a'..=b'z'=>b-b'a'+26,b'0'..=b'9'=>b-b'0'+52,b'-'=>62,b'_'=>63,_=>return Err("Jeton invalide")};acc=(acc<<6)|v as u32;bits+=6;if bits>=8{bits-=8;out.push((acc>>bits)as u8);acc&=(1<<bits)-1;}}if acc!=0{return Err("Jeton invalide")}Ok(out)}
fn der(tag:u8,bytes:&[u8])->Vec<u8>{let mut v=vec![tag];if bytes.len()<128{v.push(bytes.len()as u8)}else{let n=bytes.len().to_be_bytes();let p=n.iter().position(|b|*b!=0).unwrap();v.push(0x80|(n.len()-p)as u8);v.extend(&n[p..]);}v.extend(bytes);v}
fn integer(bytes:&[u8])->Result<Vec<u8>>{if bytes.is_empty()||bytes[0]==0{return Err("Clé invalide")};let mut v=Vec::new();if bytes[0]&0x80!=0{v.push(0)}v.extend(bytes);Ok(der(2,&v))}
fn rsa_spki(n:&[u8],e:&[u8])->Result<Vec<u8>>{if n.len()<256||n.len()>1024||n.len()==256&&n[0]&0x80==0||e.len()>4||e.is_empty()||e.last().unwrap()&1==0||e.iter().fold(0u64,|a,b|a*256+*b as u64)<3{return Err("Clé RSA invalide")};let mut ints=integer(n)?;ints.extend(integer(e)?);let mut bit=vec![0];bit.extend(der(0x30,&ints));let mut seq=vec![0x30,0x0d,0x06,0x09,0x2a,0x86,0x48,0x86,0xf7,0x0d,0x01,0x01,0x01,0x05,0x00];seq.extend(der(3,&bit));Ok(der(0x30,&seq))}
fn sealed_input(data:&[u8])->Result<File>{let fd=unsafe{libc::memfd_create(c"wapititune-oidc-public".as_ptr(),libc::MFD_CLOEXEC)};if fd<0{return Err("Vérification cryptographique indisponible")};let mut f=unsafe{File::from_raw_fd(fd)};f.write_all(data).map_err(|_|"Vérification indisponible")?;Ok(f)}
fn verify_rsa(key:&[u8],sig:&[u8],msg:&[u8])->Result<()> {
    let key=sealed_input(key)?;let sig=sealed_input(sig)?;let (k,s)=(key.as_raw_fd(),sig.as_raw_fd());
    let mut c=Command::new("/usr/bin/openssl");c.args(["dgst","-sha256","-keyform","DER","-verify","/proc/self/fd/100","-signature","/proc/self/fd/101"]).env_clear().stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    // Only public verification key and signature are inherited, never tokens.
    unsafe{c.pre_exec(move||{if k==100||k==101||s==100||s==101{return Err(std::io::Error::from_raw_os_error(libc::EBUSY))}if libc::dup2(k,100)<0||libc::dup2(s,101)<0{return Err(std::io::Error::last_os_error())}Ok(())});}
    let mut p=c.spawn().map_err(|_|"OpenSSL indisponible")?;let result=p.stdin.take().ok_or("Vérification indisponible")?.write_all(msg);if result.is_err(){let _=p.kill();}let status=p.wait().map_err(|_|"Vérification indisponible")?;if result.is_err()||!status.success(){return Err("Signature du jeton invalide")}Ok(())
}
#[derive(Deserialize)] struct Header{alg:String,kid:String,#[serde(default)]crit:Option<Value>,#[serde(default)]jku:Option<Value>,#[serde(default)]x5u:Option<Value>,#[serde(default)]jwk:Option<Value>}
#[derive(Deserialize)] struct Claims{iss:String,aud:Value,exp:u64,iat:u64,#[serde(default)]nbf:Option<u64>,nonce:String,sub:String,#[serde(default)]email:Option<String>,#[serde(default)]azp:Option<String>}
fn verified_identity(token:&str,jwks:&Value,client:&str,nonce:&str,time:u64)->Result<(Registration,u64)>{
    if token.len()>65536||!client_id(client){return Err("Jeton invalide")}let p=token.split('.').collect::<Vec<_>>();if p.len()!=3{return Err("Jeton invalide")}
    let h:Header=serde_json::from_slice(&b64(p[0])?).map_err(|_|"En-tête de jeton invalide")?;
    if h.alg!="RS256"||!safe_string(&h.kid,256)||h.crit.is_some()||h.jku.is_some()||h.x5u.is_some()||h.jwk.is_some(){return Err("Algorithme ou clé du jeton refusé")}
    let keys=jwks["keys"].as_array().ok_or("Clés OpenAI indisponibles")?;if keys.len()>128{return Err("Clés OpenAI invalides")};let mut matching=keys.iter().filter(|k|k["kid"].as_str()==Some(h.kid.as_str()));let k=matching.next().ok_or("Clé OpenAI inconnue")?;if matching.next().is_some()||k["kty"]!="RSA"||k.get("alg").is_some_and(|v|v!="RS256")||k.get("use").is_some_and(|v|v!="sig")||k.get("key_ops").is_some_and(|v|!v.as_array().is_some_and(|a|a.iter().any(|x|x=="verify"))){return Err("Clé OpenAI invalide")}
    let n=b64(k["n"].as_str().ok_or("Clé invalide")?)?;let e=b64(k["e"].as_str().ok_or("Clé invalide")?)?;let sig=b64(p[2])?;if sig.len()!=n.len(){return Err("Signature invalide")}
    verify_rsa(&rsa_spki(&n,&e)?,&sig,format!("{}.{}",p[0],p[1]).as_bytes())?;
    let c:Claims=serde_json::from_slice(&b64(p[1])?).map_err(|_|"Identité invalide")?;
    let aud=if let Some(a)=c.aud.as_str(){a==client}else if let Some(a)=c.aud.as_array(){a.len()==1&&a[0]==client||a.len()>1&&a.iter().all(Value::is_string)&&a.iter().any(|a|a==client)&&c.azp.as_deref()==Some(client)}else{false};
    if c.iss!=protocol::ISSUER||!aud||c.azp.as_deref().is_some_and(|a|a!=client)||c.exp<=time||c.iat>time.saturating_add(60)||c.exp<=c.iat||c.nbf.is_some_and(|v|v>time)||c.nonce!=nonce||!safe_string(&c.sub,512){return Err("Identité, audience, nonce ou expiration invalide")}
    let email=c.email.filter(|e|safe_string(e,320)).unwrap_or_else(||"Compte ChatGPT".into());Ok((Registration{client_id:client.into(),subject:c.sub,email},c.exp))
}
trait Transport{fn get(&self,url:&str)->Result<Vec<u8>>;fn post(&self,url:&str,body:&str)->Result<Vec<u8>>;}
struct Https;
impl Https{fn request(&self,url:&str,body:Option<&str>)->Result<Vec<u8>>{
    if !matches!(url,protocol::TOKEN_ENDPOINT|protocol::DISCOVERY_ENDPOINT|JWKS|REVOKE)||body.is_some()!=(url==protocol::TOKEN_ENDPOINT||url==REVOKE){return Err("Point de terminaison refusé")}
    let mut c=Command::new("/usr/bin/curl");c.arg("--disable").args(["--silent","--proto","=https","--tlsv1.2","--max-redirs","0","--noproxy","*","--connect-timeout","5","--max-time","15","--max-filesize","1048576","--write-out","\n%{http_code}"]).env_clear().stdin(if body.is_some(){Stdio::piped()}else{Stdio::null()}).stdout(Stdio::piped()).stderr(Stdio::null());
    if body.is_some(){c.args(["--header","Content-Type: application/x-www-form-urlencoded","--data-binary","@-"]);}c.arg(url);
    let mut child=c.spawn().map_err(|_|"Transport HTTPS indisponible")?;
    if let Some(body)=body{if child.stdin.take().ok_or("Transport indisponible")?.write_all(body.as_bytes()).is_err(){let _=child.kill();let _=child.wait();return Err("Échange HTTPS interrompu")}}
    let mut data=vec![];let read=child.stdout.take().ok_or("Transport indisponible")?.take(MAX_BODY as u64+5).read_to_end(&mut data);if read.is_err()||data.len()>MAX_BODY+4{let _=child.kill();}let status=child.wait().map_err(|_|"Transport indisponible")?;
    if read.is_err()||!status.success()||data.len()<4||data.len()>MAX_BODY+4{return Err("Réponse HTTPS OpenAI refusée ou indisponible")}
    if !data.ends_with(b"\n200"){
        // Server text is untrusted. Surface only a fixed recognized OAuth code.
        if url==protocol::TOKEN_ENDPOINT{if let Ok(v)=serde_json::from_slice::<Value>(&data[..data.len()-4]){
            if v["error"]=="invalid_client"{return Err("invalid_client : client enregistré refusé par OpenAI. Vérifiez le compte et sa connexion dans les paramètres ChatGPT.")}
            if v["error"]=="invalid_grant"{return Err("invalid_grant : autorisation expirée; recommencez avec le même compte.")}
        }}
        return Err("Réponse HTTPS OpenAI refusée ou indisponible")
    }
    data.truncate(data.len()-4);Ok(data)
}}
impl Transport for Https{fn get(&self,url:&str)->Result<Vec<u8>>{self.request(url,None)}fn post(&self,url:&str,body:&str)->Result<Vec<u8>>{self.request(url,Some(body))}}
#[derive(Deserialize)]struct TokenResponse{id_token:String,access_token:String,#[serde(default)]refresh_token:Option<String>,token_type:String,expires_in:u64,scope:String}
/// Session credentials never leave this module or persist; identity must be newly verified after restart.
pub struct Session{registration:Registration,access_token:String,refresh_token:Option<String>,scope:String,expires:Instant}
impl Session{pub fn summary(&self)->Value{json!({"connected":Instant::now()<self.expires,"email":self.registration.email,"plan":Instant::now()<self.expires&&protocol::plan_scope_granted(&self.scope),"expires_seconds":self.expires.saturating_duration_since(Instant::now()).as_secs()})}}
fn exchange(p:protocol::PendingExchange,transport:&dyn Transport,expected:Option<&Registration>)->Result<Session>{
    let body=transport.post(protocol::TOKEN_ENDPOINT,&p.token_exchange_body())?;let t:TokenResponse=serde_json::from_slice(&body).map_err(|_|"Réponse de jeton invalide")?;
    if !t.token_type.eq_ignore_ascii_case("Bearer")||!safe_string(&t.access_token,65536)||t.expires_in==0||t.expires_in>86400||!t.scope.split_ascii_whitespace().any(|v|v=="openid")||t.refresh_token.as_ref().is_some_and(|t|!safe_string(t,65536)){return Err("Droits ou jeton invalides")}
    let jwks:Value=serde_json::from_slice(&transport.get(JWKS)?).map_err(|_|"Clés OpenAI invalides")?;
    let time=now()?;let (registration,id_exp)=verified_identity(&t.id_token,&jwks,&p.client_id,p.expected_nonce(),time)?;
    if expected.is_some_and(|e|e.client_id!=registration.client_id||e.subject!=registration.subject){return Err("Identité différente du compte choisi")}
    Ok(Session{registration,access_token:t.access_token,refresh_token:t.refresh_token,scope:t.scope,expires:Instant::now()+Duration::from_secs(t.expires_in.min(id_exp-time))})
}
fn form_escape(s:&str)->String{s.bytes().map(|b|if b.is_ascii_alphanumeric()||b"-_.~".contains(&b){(b as char).to_string()}else{format!("%{b:02X}")}).collect()}
fn revoke(mut session:Session,transport:&dyn Transport)->Result<()>{session.access_token.clear();let Some(token)=session.refresh_token.take()else{return Ok(())};let d:Value=serde_json::from_slice(&transport.get(protocol::DISCOVERY_ENDPOINT)?).map_err(|_|"Découverte OpenAI invalide")?;if d["issuer"]!=protocol::ISSUER||d["revocation_endpoint"]!=REVOKE{return Err("Révocation distante non confirmée")};transport.post(REVOKE,&format!("token={}&token_type_hint=refresh_token&client_id={}",form_escape(&token),form_escape(&session.registration.client_id)))?;Ok(())}
pub fn sign_out(session:Session)->mpsc::Receiver<Result<()>>{let(tx,rx)=mpsc::channel();thread::spawn(move||{let _=tx.send(revoke(session,&Https));});rx}
fn callback_request(stream:&mut TcpStream,port:u16)->Result<String>{stream.set_read_timeout(Some(Duration::from_millis(250))).map_err(|_|"Callback indisponible")?;let deadline=Instant::now()+Duration::from_secs(2);let mut raw=vec![];while !raw.ends_with(b"\r\n\r\n"){if raw.len()>=16*1024||Instant::now()>deadline{return Err("Callback trop long")};let mut b=[0];if stream.read(&mut b).ok()!=Some(1){return Err("Callback incomplet")}raw.push(b[0]);}let text=std::str::from_utf8(&raw).map_err(|_|"Callback invalide")?;let mut lines=text[..text.len()-4].split("\r\n");let mut first=lines.next().ok_or("Callback invalide")?.split(' ');if first.next()!=Some("GET"){return Err("Méthode refusée")};let target=first.next().ok_or("Callback invalide")?;if first.next()!=Some("HTTP/1.1")||first.next().is_some(){return Err("Callback invalide")};let mut host=None;
    for line in lines{let(k,v)=line.split_once(':').ok_or("En-tête invalide")?;if k.eq_ignore_ascii_case("host"){if host.replace(v.trim()).is_some(){return Err("Hôte dupliqué")}}else if k.eq_ignore_ascii_case("content-length")||k.eq_ignore_ascii_case("transfer-encoding"){return Err("Corps non autorisé")}}
    if host!=Some(format!("127.0.0.1:{port}").as_str())||!target.starts_with("/auth/callback?"){return Err("Destination de callback invalide")};Ok(target.to_owned())}
fn reply(stream:&mut TcpStream,success:bool,language:Language){
    let body=callback_page::render(language,success);
    let status=if success{"200 OK"}else{"400 Bad Request"};
    let _=stream.set_write_timeout(Some(Duration::from_secs(1)));
    // A static local page must not initiate any requests or disclose the
    // callback URL. The application alone validates/exchanges the response.
    let _=write!(stream,"HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Language: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",language.code(),body.len());
}

pub struct BrowserLogin{cancel:Arc<AtomicBool>,rx:Option<mpsc::Receiver<Result<Session>>>}
impl Drop for BrowserLogin{fn drop(&mut self){self.cancel.store(true,Ordering::Release);if let Some(rx)=self.rx.take(){thread::spawn(move||{if let Ok(Ok(s))=rx.recv(){let _=revoke(s,&Https);}});}}}
impl BrowserLogin{pub fn poll(&self)->Option<Result<Session>>{match self.rx.as_ref()?.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Connexion interrompue")),Err(_)=>None}}}
pub fn begin(profile:Option<usize>,plan:bool)->Result<(BrowserLogin,String)>{begin_with_language(profile,plan,"en")}
pub fn begin_with_language(profile:Option<usize>,plan:bool,locale:&str)->Result<(BrowserLogin,String)>{let language=Language::from_locale(locale);for exe in ["/usr/bin/curl","/usr/bin/openssl"]{let m=fs::metadata(exe).map_err(|_|"curl ou OpenSSL manquant")?;if !m.is_file()||m.mode()&0o111==0{return Err("curl ou OpenSSL indisponible")}}let mut store=Store::open()?;let selected=profile.map(|i|store.profiles.registrations.get(i).cloned().ok_or("Compte inconnu")).transpose()?;
    let listener=TcpListener::bind((Ipv4Addr::LOCALHOST,0)).map_err(|_|"Callback local indisponible")?;listener.set_nonblocking(true).map_err(|_|"Callback local indisponible")?;let port=listener.local_addr().map_err(|_|"Callback local indisponible")?.port();let attempt=protocol::Attempt::begin(&store.profiles.host,selected.as_ref().map(|r|r.client_id.as_str()),port,plan)?.with_login_hint(selected.as_ref().map(|r|r.email.as_str()));let url=attempt.authorization_url();let(cancel,worker_cancel)={let a=Arc::new(AtomicBool::new(false));(a.clone(),a)};let(tx,rx)=mpsc::channel();thread::spawn(move||{
        let result=(||{let start=Instant::now();let pending=loop{if worker_cancel.load(Ordering::Acquire)||start.elapsed()>TTL{return Err("Connexion annulée ou expirée")};match listener.accept(){Ok((mut stream,peer))=>{if !peer.ip().is_loopback(){reply(&mut stream,false,language);continue}match callback_request(&mut stream,port){Ok(target)=>{let result=attempt.callback("GET",&target);reply(&mut stream,result.is_ok(),language);break result?},Err(_)=>{reply(&mut stream,false,language);continue}}},Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(30)),_=>return Err("Callback local indisponible")}};
        drop(listener);if worker_cancel.load(Ordering::Acquire){return Err("Connexion annulée")};let session=exchange(pending,&Https,selected.as_ref())?;if worker_cancel.load(Ordering::Acquire){let _=revoke(session,&Https);return Err("Connexion annulée")};if let Err(e)=store.register(session.registration.clone()){let _=revoke(session,&Https);return Err(e)};Ok(session)})();if let Err(mpsc::SendError(Ok(session)))=tx.send(result){let _=revoke(session,&Https);}
    });Ok((BrowserLogin{cancel,rx:Some(rx)},url))}

#[cfg(test)]
mod tests{
 use super::*;
 use std::os::unix::fs::PermissionsExt;
 const CLIENT:&str="oaiapp_synthetic";const NONCE:&str="nonce-fictitious";
 fn tmp()->PathBuf{let d=std::env::temp_dir().join(protocol::new_host_id().unwrap());let mut b=fs::DirBuilder::new();b.mode(0o700).create(&d).unwrap();d}
 fn b64e(bytes:&[u8])->String{const A:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";let mut s=String::new();for c in bytes.chunks(3){let n=(c[0]as u32)<<16|(c.get(1).copied().unwrap_or(0)as u32)<<8|c.get(2).copied().unwrap_or(0)as u32;for j in 0..c.len()+1{s.push(A[((n>>(18-6*j))&63)as usize]as char)}}s}
 struct Key{dir:PathBuf,jwks:Value}
 impl Key{fn create()->Self{let dir=tmp();let p=dir.join("test-key.pem");assert!(Command::new("/usr/bin/openssl").args(["genpkey","-algorithm","RSA","-pkeyopt","rsa_keygen_bits:2048","-out"]).arg(&p).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap().success());let o=Command::new("/usr/bin/openssl").args(["rsa","-in"]).arg(&p).args(["-noout","-modulus"]).output().unwrap();assert!(o.status.success());let m=String::from_utf8(o.stdout).unwrap();let n=m.trim().strip_prefix("Modulus=").unwrap().as_bytes().chunks(2).map(|a|u8::from_str_radix(std::str::from_utf8(a).unwrap(),16).unwrap()).collect::<Vec<_>>();Self{dir,jwks:json!({"keys":[{"kid":"test","kty":"RSA","alg":"RS256","use":"sig","n":b64e(&n),"e":"AQAB"}]})}}
 fn sign(&self,h:Value,c:Value)->String{let msg=format!("{}.{}",b64e(h.to_string().as_bytes()),b64e(c.to_string().as_bytes()));let mut p=Command::new("/usr/bin/openssl").args(["dgst","-sha256","-sign"]).arg(self.dir.join("test-key.pem")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();p.stdin.take().unwrap().write_all(msg.as_bytes()).unwrap();let o=p.wait_with_output().unwrap();assert!(o.status.success());format!("{msg}.{}",b64e(&o.stdout))}}
 impl Drop for Key{fn drop(&mut self){fs::remove_file(self.dir.join("test-key.pem")).unwrap();fs::remove_dir(&self.dir).unwrap();}}
 fn header()->Value{json!({"alg":"RS256","kid":"test","typ":"JWT"})}
 fn claims(nonce:&str)->Value{let now=now().unwrap();json!({"iss":protocol::ISSUER,"aud":CLIENT,"iat":now-1,"exp":now+3600,"nonce":nonce,"sub":"synthetic-subject","email":"fictional@example.invalid"})}
 #[test]fn real_signature_and_claims(){let key=Key::create();let good=key.sign(header(),claims(NONCE));let check=|token:&str,jwks:&Value|verified_identity(token,jwks,CLIENT,NONCE,now().unwrap());assert_eq!(check(&good,&key.jwks).unwrap().0.subject,"synthetic-subject");let mut fields=claims(NONCE);for(f,v)in [("iss",json!("https://example.invalid")),("aud",json!("wrong")),("nonce",json!("wrong")),("exp",json!(1)),("sub",json!("")),("iat",json!(now().unwrap()+3600)),("nbf",json!(now().unwrap()+3600)),("azp",json!("wrong"))]{let old=fields[f].clone();fields[f]=v;assert!(check(&key.sign(header(),fields.clone()),&key.jwks).is_err(),"{f}");fields[f]=old;}
 let mut h=header();h["alg"]=json!("none");assert!(check(&key.sign(h,claims(NONCE)),&key.jwks).is_err());let mut h=header();h["jku"]=json!("https://example.invalid");assert!(check(&key.sign(h,claims(NONCE)),&key.jwks).is_err());let other=Key::create();assert!(check(&good,&other.jwks).is_err());let mut dup=key.jwks.clone();dup["keys"].as_array_mut().unwrap().push(key.jwks["keys"][0].clone());assert!(check(&good,&dup).is_err());}
 struct Mock{response:Vec<u8>,jwks:Vec<u8>,revocation:String,posts:std::cell::RefCell<Vec<String>>}
 impl Transport for Mock{fn get(&self,url:&str)->Result<Vec<u8>>{match url{JWKS=>Ok(self.jwks.clone()),protocol::DISCOVERY_ENDPOINT=>Ok(json!({"issuer":protocol::ISSUER,"revocation_endpoint":self.revocation}).to_string().into_bytes()),_=>Err("unexpected")}}fn post(&self,url:&str,body:&str)->Result<Vec<u8>>{self.posts.borrow_mut().push(format!("{url} {body}"));if url==protocol::TOKEN_ENDPOINT{Ok(self.response.clone())}else if url==REVOKE{Ok(vec![])}else{Err("unexpected")}}}
 fn pending()->protocol::PendingExchange{let a=protocol::Attempt::begin(&protocol::new_host_id().unwrap(),None,1455,true).unwrap();let u=a.authorization_url();let state=u.split('&').find_map(|s|s.strip_prefix("state=")).unwrap().to_owned();a.callback("GET",&format!("/auth/callback?code=fictitious-code&state={state}&client_id={CLIENT}")).unwrap()}
 #[test]fn exchange_scope_revoke_and_failure(){let key=Key::create();let p=pending();let token=key.sign(header(),claims(p.expected_nonce()));let mut m=Mock{response:json!({"id_token":token,"access_token":"fictional-access","refresh_token":"fictional-refresh","token_type":"Bearer","expires_in":3600,"scope":"openid profile email offline_access resource.invoke chatgpt.tokens.use.direct"}).to_string().into_bytes(),jwks:key.jwks.to_string().into_bytes(),revocation:REVOKE.into(),posts:Default::default()};let session=exchange(p,&m,None).unwrap();assert_eq!(session.summary()["plan"],true);assert!(!session.summary().to_string().contains("fictional-access"));assert!(m.posts.borrow()[0].contains("code_verifier="));assert!(m.posts.borrow()[0].contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A1455%2Fauth%2Fcallback"));revoke(session,&m).unwrap();assert!(m.posts.borrow()[1].contains("token=fictional-refresh"));let p=pending();let token=key.sign(header(),claims(p.expected_nonce()));m.response=json!({"id_token":token,"access_token":"fictional-access","refresh_token":"fictional-refresh","token_type":"Bearer","expires_in":3600,"scope":"openid profile email"}).to_string().into_bytes();let s=exchange(p,&m,None).unwrap();assert_eq!(s.summary()["plan"],false);m.revocation="https://example.invalid/revoke".into();let count=m.posts.borrow().len();assert!(revoke(s,&m).is_err());assert_eq!(m.posts.borrow().len(),count);assert!(exchange(pending(),&m,None).is_err());assert!(Https.get("https://example.invalid").is_err());}
 #[test]fn private_profiles_and_lock(){let root=tmp();let dir=root.join("siwc");let mut s=Store::at(dir.clone()).unwrap();let host=s.profiles.host.clone();assert!(Store::at(dir.clone()).is_err());s.register(Registration{client_id:CLIENT.into(),subject:"synthetic".into(),email:"fictional@example.invalid".into()}).unwrap();assert!(s.register(Registration{client_id:CLIENT.into(),subject:"different".into(),email:"fictional@example.invalid".into()}).is_err());drop(s);let s=Store::at(dir.clone()).unwrap();assert_eq!(host,s.profiles.host);assert_eq!(s.profiles.registrations.len(),1);let b=read_private(&dir.join("profiles.json")).unwrap();assert!(!String::from_utf8(b).unwrap().contains("token"));drop(s);fs::set_permissions(dir.join("profiles.json"),fs::Permissions::from_mode(0o644)).unwrap();assert!(Store::at(dir.clone()).is_err());fs::remove_file(dir.join("profiles.json")).unwrap();fs::remove_file(dir.join("lock")).unwrap();fs::remove_dir(dir).unwrap();fs::remove_dir(root).unwrap();}
 #[test]
 fn actual_callback_html_responses(){
    // Execute the real HTTP parser, state/client validation and response
    // writer on loopback. Stop before any token exchange/network request.
    for locale in ["fr_CA","en_US"]{
        let language=Language::from_locale(locale);
        for case in ["valid","declined","wrong-state","duplicate-state","bad-host","bad-method"]{
            let listener=TcpListener::bind((Ipv4Addr::LOCALHOST,0)).unwrap();
            let port=listener.local_addr().unwrap().port();
            let attempt=protocol::Attempt::begin(&protocol::new_host_id().unwrap(),None,port,true).unwrap();
            let url=attempt.authorization_url();
            let state=url.split('&').find_map(|v|v.strip_prefix("state=")).unwrap().to_owned();
            let query=match case{
                "declined"=>format!("state={state}&error=access_denied&error_description=private-synthetic-diagnostic"),
                "wrong-state"=>format!("state=invalid-synthetic-state&code=synthetic-secret-code&client_id={CLIENT}"),
                "duplicate-state"=>format!("state={state}&state=invalid-synthetic-state&code=synthetic-secret-code&client_id={CLIENT}"),
                _=>format!("state={state}&code=synthetic-secret-code&client_id={CLIENT}"),
            };
            let host=if case=="bad-host"{format!("localhost:{port}")}else{format!("127.0.0.1:{port}")};
            let method=if case=="bad-method"{"POST"}else{"GET"};
            let request=format!("{method} /auth/callback?{query} HTTP/1.1\r\nHost: {host}\r\n\r\n");
            let client=thread::spawn(move||{
                let mut c=TcpStream::connect((Ipv4Addr::LOCALHOST,port)).unwrap();
                c.write_all(request.as_bytes()).unwrap();
                let mut response=String::new();c.read_to_string(&mut response).unwrap();response
            });
            let(mut stream,peer)=listener.accept().unwrap();
            assert!(peer.ip().is_loopback());
            let validated=callback_request(&mut stream,port).and_then(|target|attempt.callback("GET",&target)).is_ok();
            assert_eq!(validated,case=="valid");
            reply(&mut stream,validated,language);drop(stream);
            let response=client.join().unwrap();let (header,body)=response.split_once("\r\n\r\n").unwrap();
            assert!(header.starts_with(if validated{"HTTP/1.1 200 OK"}else{"HTTP/1.1 400 Bad Request"}));
            assert!(header.contains("Content-Type: text/html; charset=utf-8"));
            assert!(header.contains(&format!("Content-Language: {}",language.code())));
            assert!(header.contains("Cache-Control: no-store"));
            assert!(header.contains("Referrer-Policy: no-referrer"));
            assert!(header.contains("X-Content-Type-Options: nosniff"));
            assert!(header.contains("X-Frame-Options: DENY"));
            assert!(header.contains("Content-Security-Policy: default-src 'none';"));
            assert!(header.contains(&format!("Content-Length: {}",body.len())));
            assert!(body.contains(&format!("<html lang=\"{}\">",language.code())));
            assert!(body.contains("<svg xmlns=")&&body.contains("Wapititune"));
            assert!(body.contains(if validated{"class=\"received\""}else{"class=\"incomplete\""}));
            match (language,validated){
                (Language::French,true)=>assert!(body.contains("La connexion au compte n’est pas encore confirmée.")),
                (Language::English,true)=>assert!(body.contains("Your account connection has not yet been confirmed.")),
                (Language::French,false)=>assert!(body.contains("L’autorisation n’a pas abouti")),
                (Language::English,false)=>assert!(body.contains("Authorization not completed")),
            }
            for forbidden in [&state[..],"synthetic-secret-code","private-synthetic-diagnostic","invalid-synthetic-state",CLIENT,"<script","{{","access_denied"]{
                assert!(!response.contains(forbidden),"unexpected value in callback response");
            }
            // Opt-in, test-only export of actual synthetic HTTP bodies for
            // visual verification. Never accepts real login responses.
            if (case=="valid"||case=="declined")&&let Some(directory)=std::env::var_os("WAPITITUNE_CALLBACK_TEST_DIR"){
                let path=PathBuf::from(directory).join(format!("callback-{}-{case}.html",language.code()));
                OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).unwrap().write_all(body.as_bytes()).unwrap();
            }
        }
    }
 }
 #[test]fn actual_loopback_header_gate(){let run=|req:&str,ok:bool|{let listener=TcpListener::bind((Ipv4Addr::LOCALHOST,0)).unwrap();let port=listener.local_addr().unwrap().port();let req=req.replace("PORT",&port.to_string());let t=thread::spawn(move||{let mut c=TcpStream::connect((Ipv4Addr::LOCALHOST,port)).unwrap();c.write_all(req.as_bytes()).unwrap();let mut text=String::new();c.read_to_string(&mut text).unwrap();assert!(text.contains(if ok{"200 OK"}else{"400 Bad Request"}));assert!(!text.contains("secret-test"));});let(mut c,peer)=listener.accept().unwrap();assert!(peer.ip().is_loopback());let r=callback_request(&mut c,port);assert_eq!(r.is_ok(),ok);reply(&mut c,ok,Language::English);drop(c);t.join().unwrap();};run("GET /auth/callback?code=secret-test HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n\r\n",true);run("GET /auth/callback?code=secret-test HTTP/1.1\r\nHost: localhost:PORT\r\n\r\n",false);run("GET /auth/callback?code=secret-test HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\nHost: 127.0.0.1:PORT\r\n\r\n",false);run("POST /auth/callback?code=secret-test HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n\r\n",false);}
}

// Separate explicit ChatGPT-plan requests. No other endpoint, tool or fallback.
fn bearer_token(token:&str)->bool{!token.is_empty()&&token.len()<=65536&&token.bytes().all(|b|b.is_ascii_alphanumeric()||b"-._~+/=".contains(&b))}
fn model_slug(s:&str)->bool{!s.is_empty()&&s.len()<=128&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"-._".contains(&b))}
trait BearerTransport{fn request(&self,url:&str,token:&str,body:Option<&str>)->Result<Vec<u8>>;}
impl BearerTransport for Https{
 fn request(&self,url:&str,token:&str,body:Option<&str>)->Result<Vec<u8>>{
    if !bearer_token(token)||!matches!(url,protocol::MODELS_ENDPOINT|protocol::RESPONSES_ENDPOINT)||body.is_some()!=(url==protocol::RESPONSES_ENDPOINT)||body.is_some_and(|b|b.len()>256*1024){return Err("Requête autorisée invalide")}
    // Bearer header is passed on stdin; body is an anonymous descriptor, never argv, environment or disk.
    let data=body.map(|s|sealed_input(s.as_bytes())).transpose()?;
    let mut c=Command::new("/usr/bin/curl");c.arg("--disable").args(["--silent","--proto","=https","--tlsv1.2","--max-redirs","0","--noproxy","*","--connect-timeout","5","--max-time","90","--max-filesize","1048576","--write-out","\n%{http_code}","--header","@-"]).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    if let Some(data)=data.as_ref(){let fd=data.as_raw_fd();c.args(["--header","Content-Type: application/json","--header","Accept: text/event-stream","--data-binary","@/proc/self/fd/100"]);unsafe{c.pre_exec(move||{if fd==100||libc::dup2(fd,100)<0{return Err(std::io::Error::from_raw_os_error(libc::EBUSY))}Ok(())});}}c.arg(url);
    let mut child=c.spawn().map_err(|_|"Transport HTTPS indisponible")?;
    let write=child.stdin.take().ok_or("Transport indisponible")?.write_all(format!("Authorization: Bearer {token}\n").as_bytes());if write.is_err(){let _=child.kill();let _=child.wait();return Err("Requête interrompue")}
    let mut out=vec![];let read=child.stdout.take().ok_or("Transport indisponible")?.take(MAX_BODY as u64+5).read_to_end(&mut out);if read.is_err()||out.len()>MAX_BODY+4{let _=child.kill();}let status=child.wait().map_err(|_|"Transport indisponible")?;
    if read.is_err()||!status.success()||out.len()<4||out.len()>MAX_BODY+4||!out.ends_with(b"\n200"){return Err("Requête ChatGPT refusée ou indisponible; consultez les limites du compte")};out.truncate(out.len()-4);Ok(out)
 }
}
fn model_catalog(body:&[u8])->Result<Vec<Value>>{let v:Value=serde_json::from_slice(body).map_err(|_|"Catalogue de modèles invalide")?;let rows=v["models"].as_array().ok_or("Catalogue de modèles absent")?;if rows.len()>500{return Err("Catalogue de modèles trop grand")};let mut result=Vec::new();let mut seen=std::collections::BTreeSet::new();for row in rows{if row["visibility"]!="list"{continue}let slug=row["slug"].as_str().filter(|v|model_slug(v)).ok_or("Modèle invalide")?;let name=row["display_name"].as_str().filter(|v|safe_string(v,256)).ok_or("Nom de modèle invalide")?;if !seen.insert(slug){return Err("Modèle ambigu")}result.push(json!({"slug":slug,"name":name}));}if result.is_empty(){return Err("Aucun modèle disponible pour ce compte")}Ok(result)}
fn completed_sse(bytes:&[u8])->Result<protocol::CompletedReply>{
 if bytes.len()>MAX_BODY{return Err("Réponse trop grande")};let text=std::str::from_utf8(bytes).map_err(|_|"Flux ChatGPT invalide")?;let mut stream=protocol::ReplyStream::default();let mut data=String::new();let mut terminal=false;
 for line in text.lines(){let line=line.strip_suffix('\r').unwrap_or(line);if let Some(s)=line.strip_prefix("data:"){if !data.is_empty(){data.push('\n')}data.push_str(s.strip_prefix(' ').unwrap_or(s));if data.len()>MAX_BODY{return Err("Événement trop grand")}}
 else if line.is_empty()&&!data.is_empty(){if data=="[DONE]"{if !terminal{return Err("Flux interrompu")}}else{let v:Value=serde_json::from_str(&data).map_err(|_|"Événement invalide")?;if v["type"]=="response.completed"{if v["response"]["status"]!="completed"{return Err("Réponse non terminée")}terminal=true;}stream.event(&v)?;}data.clear();}}
 if !data.is_empty()||!terminal{return Err("Flux incomplet")};stream.finish()
}
fn plan_token(s:&Session)->Result<String>{if Instant::now()>=s.expires||!protocol::plan_scope_granted(&s.scope)||!bearer_token(&s.access_token){return Err("Forfait ChatGPT non autorisé ou session expirée")};Ok(s.access_token.clone())}
fn available_models(s:&Session,transport:&dyn BearerTransport)->Result<Vec<Value>>{model_catalog(&transport.request(protocol::MODELS_ENDPOINT,&plan_token(s)?,None)?)}
fn inference_model(token:&str,request:protocol::ScopedRequest,transport:&dyn BearerTransport)->Result<protocol::ModelReply>{let body=serde_json::to_string(request.body()).map_err(|_|"Requête invalide")?;request.bind_model_reply(completed_sse(&transport.request(protocol::RESPONSES_ENDPOINT,token,Some(&body))?)?)}
#[cfg(test)]
fn inference(token:&str,request:protocol::ScopedRequest,transport:&dyn BearerTransport)->Result<String>{inference_model(token,request,transport)?.proposal.ok_or("Aucune liste proposée")}

impl Session {
 pub fn models(&self)->Result<mpsc::Receiver<Result<Vec<Value>>>>{let token=plan_token(self)?;let(tx,rx)=mpsc::channel();thread::spawn(move||{let r=BearerTransport::request(&Https,protocol::MODELS_ENDPOINT,&token,None).and_then(|b|model_catalog(&b));let _=tx.send(r);});Ok(rx)}
 pub fn propose(&self,request:protocol::ScopedRequest)->Result<mpsc::Receiver<Result<protocol::ModelReply>>>{let token=plan_token(self)?;let(tx,rx)=mpsc::channel();thread::spawn(move||{let _=tx.send(inference_model(&token,request,&Https));});Ok(rx)}
}
#[cfg(test)]
mod plan_tests{
 use super::*;
 const GRANT:&str="openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
 struct Mock{models:Vec<u8>,reply:Vec<u8>,called:std::cell::RefCell<Vec<(String,Option<String>)>>}
 impl BearerTransport for Mock{fn request(&self,url:&str,token:&str,body:Option<&str>)->Result<Vec<u8>>{assert_eq!(token,"fictional-access");self.called.borrow_mut().push((url.to_owned(),body.map(str::to_owned)));if url==protocol::MODELS_ENDPOINT{Ok(self.models.clone())}else if url==protocol::RESPONSES_ENDPOINT{Ok(self.reply.clone())}else{Err("wrong endpoint")}}}
 fn session(scope:&str)->Session{Session{registration:Registration{client_id:"oaiapp_synthetic".into(),subject:"synthetic".into(),email:"fictional@example.invalid".into()},access_token:"fictional-access".into(),refresh_token:None,scope:scope.into(),expires:Instant::now()+Duration::from_secs(30)}}
 fn request()->protocol::ScopedRequest{let e=json!({"version":1,"session":"a".repeat(48),"instruction":"fictional","tracks":[{"id":"t1","title":"A","artist":"Fictional","album":"Synthetic","genre":"Rock","duration_ms":180000},{"id":"t2","title":"B","artist":"Fictional","album":"Synthetic","genre":"Jazz","duration_ms":180000}]});protocol::ScopedRequest::build_prompt(&e.to_string(),"model-fictional","Fais une liste de rock fictive").unwrap()}
 fn sse(ids:Value)->Vec<u8>{let d=json!({"type":"response.output_text.delta","delta":json!({"name":"Fictional","tracks":ids}).to_string()});format!("data: {d}\n\ndata: {{\"type\":\"response.completed\",\"response\":{{\"status\":\"completed\"}}}}\n\n").into_bytes()}
 #[test]fn selected_plan_mock_models_and_response(){let mut m=Mock{models:json!({"models":[{"slug":"model-fictional","display_name":"Fictional","visibility":"list"},{"slug":"hidden","display_name":"Hidden","visibility":"hidden"}]}).to_string().into_bytes(),reply:sse(json!(["t2","t1","t2"])),called:Default::default()};assert!(available_models(&session("openid profile email"),&m).is_err());assert!(m.called.borrow().is_empty());let s=session(GRANT);let models=available_models(&s,&m).unwrap();assert_eq!(models,json!([{"slug":"model-fictional","name":"Fictional"}]).as_array().unwrap().clone());let proposal=inference(&plan_token(&s).unwrap(),request(),&m).unwrap();let p:Value=serde_json::from_str(&proposal).unwrap();assert_eq!(p["tracks"],json!(["t2","t1","t2"]));let calls=m.called.borrow();let body:Value=serde_json::from_str(calls[1].1.as_ref().unwrap()).unwrap();assert_eq!(body["store"],false);assert_eq!(body["stream"],true);assert!(body.get("tools").is_none());assert!(body.to_string().contains("Fais une liste"));assert!(!body.to_string().contains(&"a".repeat(48)));assert!(!body.to_string().contains("fictional-access"));drop(calls);m.reply=sse(json!(["outside"]));assert!(inference(&plan_token(&s).unwrap(),request(),&m).is_err());m.reply=b"data: {\"type\":\"response.failed\"}\n\n".to_vec();assert!(inference(&plan_token(&s).unwrap(),request(),&m).is_err());m.reply=b"data: {\"type\":\"response.output_text.delta\",\"delta\":\"{}\"}\n\n".to_vec();assert!(inference(&plan_token(&s).unwrap(),request(),&m).is_err());let mut expired=session(GRANT);expired.expires=Instant::now();assert!(plan_token(&expired).is_err());}
}

/// A local preview with bounded, exact metadata. It can be consumed once;
/// the second network request is impossible until the caller explicitly approves it.
pub struct CatalogPreview{
    path:PathBuf,session:Option<crate::ai_help::Session>,export:Value,plan:protocol::SearchPlan,matched_count:usize,prompt:String,model:String,history:Vec<protocol::ChatTurn>,created:Instant,
}
impl CatalogPreview{
    fn evidence(&self)->Vec<Value>{
        let mut out=vec![];
        if let Some(tracks)=self.export["tracks"].as_array(){for t in tracks{
            let title=t["title"].as_str().unwrap_or("").to_lowercase();let artist=t["artist"].as_str().unwrap_or("").to_lowercase();
            if let Some(q)=self.plan.queries.iter().find(|q|q.source_url.is_some()&&q.value.to_lowercase()==title&&q.artist.as_ref().is_some_and(|a|a.to_lowercase()==artist)){
                out.push(json!({"id":t["id"],"url":q.source_url,"evidence":q.evidence}));
            }
        }}
        out
    }
    pub fn summary(&self)->Value{json!({"criteria":self.plan.queries,"matched_count":self.matched_count,"tracks":self.export["tracks"],"answer":self.plan.answer,"sources":self.plan.citations,"web_completed":self.plan.web_completed,"evidence":self.evidence()})}
    pub fn matches(&self,path:&Path)->bool{self.path==path&&self.created.elapsed()<Duration::from_secs(300)}
    pub fn has_candidates(&self)->bool{self.session.is_some()}
    pub fn discussed_review(&mut self)->std::result::Result<Option<(crate::ai_help::Session,Value)>,String>{
        if !self.plan.reuse_discussion||self.session.is_none(){return Ok(None)}
        let mut session=self.session.take().ok_or("Aucune correspondance.")?;
        let name=if self.plan.name.trim().is_empty(){"Sélection ChatGPT"}else{self.plan.name.trim()};
        let tracks=self.export["tracks"].as_array().ok_or("Sélection invalide")?.iter().map(|t|t["id"].clone()).collect::<Vec<_>>();
        let review=session.review(&self.path,&json!({"session":self.export["session"],"name":name,"tracks":tracks}).to_string())?;
        Ok(Some((session,review)))
    }
}
fn local_preview(path:&Path,prompt:String,model:String,mut plan:protocol::SearchPlan,history:Vec<protocol::ChatTurn>)->std::result::Result<CatalogPreview,String>{
    // Discussion and clarification never open a catalogue, even if the
    // model tries injecting search criteria before the user's /playlist.
    let (ids,matched_count)=if plan.queries.is_empty(){(vec![],0)}else if plan.reuse_discussion{crate::catalog::siwc_discussed_candidates(path,&plan.queries)?}else{crate::catalog::siwc_catalogue_candidates(path,&plan.queries)?};
    let (session,export)=if ids.is_empty(){
        if !plan.queries.is_empty(){if plan.answer.is_empty(){return Err("Aucun morceau trouvé pour les critères proposés. Aucun résultat envoyé.".into())}plan.answer.push_str("\nAucun de ces titres n’a été retrouvé dans la bibliothèque.");}
        (None,json!({"tracks":[]}))
    }else{let(s,e)=crate::ai_help::Session::create(path,&ids)?;(Some(s),e)};
    if plan.reuse_discussion&&!ids.is_empty(){plan.answer.push_str(&format!("\n{} sur {} titres proposés retrouvés. Les titres absents ne sont pas ajoutés.",ids.len(),plan.queries.len()));}
    Ok(CatalogPreview{path:path.to_owned(),session,export,plan,matched_count,prompt,model,history,created:Instant::now()})
}
fn discover_with_request(token:&str,path:&Path,prompt:String,model:String,request:protocol::SearchRequest,history:Vec<protocol::ChatTurn>,web:bool,transport:&dyn BearerTransport)->std::result::Result<CatalogPreview,String>{
    let body=serde_json::to_string(request.body()).map_err(|_|"Requête invalide")?;
    let raw=transport.request(protocol::RESPONSES_ENDPOINT,token,Some(&body)).map_err(|e|if web{"Recherche Web refusée ou indisponible pour ce modèle/compte; aucun repli automatique."}else{e})?;
    let plan=request.criteria(completed_sse(&raw)?)?;
    local_preview(path,prompt,model,plan,history)
}
#[cfg(test)]
fn discover_catalogue(token:&str,path:&Path,prompt:String,model:String,transport:&dyn BearerTransport)->std::result::Result<CatalogPreview,String>{
    let request=protocol::SearchRequest::build(&prompt,&model)?;
    discover_with_request(token,path,prompt,model,request,vec![],false,transport)
}
fn discover_dialogue(token:&str,path:&Path,prompt:String,model:String,history:Vec<protocol::ChatTurn>,web:bool,transport:&dyn BearerTransport)->std::result::Result<CatalogPreview,String>{
    if let Some(plan)=protocol::discussed_list(&prompt,&history){
        return local_preview(path,prompt,model,plan,history);
    }
    let request=protocol::SearchRequest::dialogue(&prompt,&model,&history,web)?;
    discover_with_request(token,path,prompt,model,request,history,web,transport)
}
impl Session{
    pub fn discover(&self,path:PathBuf,prompt:String,model:String,history:Vec<protocol::ChatTurn>,web:bool)->Result<mpsc::Receiver<std::result::Result<CatalogPreview,String>>>{
        let token=plan_token(self)?;let(tx,rx)=mpsc::channel();thread::spawn(move||{let _=tx.send(discover_dialogue(&token,&path,prompt,model,history,web,&Https));});Ok(rx)
    }
    pub fn propose_catalogue(&self,mut preview:CatalogPreview,current:&Path,confirmed:bool)->std::result::Result<(crate::ai_help::Session,mpsc::Receiver<Result<protocol::ModelReply>>),String>{
        if !confirmed||!preview.matches(current){return Err("Confirmez les métadonnées de la recherche courante.".into())}
        let session=preview.session.take().ok_or("Aucun candidat à proposer.")?;session.validate_export(current)?;
        let request=protocol::ScopedRequest::build_prompt(&preview.export.to_string(),&preview.model,&preview.prompt)?.with_dialogue(&preview.history,&json!(preview.evidence()));
        let rx=self.propose(request)?;Ok((session,rx))
    }
}

#[cfg(test)]
mod catalogue_plan_tests{
 use super::*;
 struct Mock{reply:Vec<u8>,calls:std::cell::RefCell<Vec<String>>}
 impl BearerTransport for Mock{fn request(&self,url:&str,token:&str,body:Option<&str>)->Result<Vec<u8>>{assert_eq!(url,protocol::RESPONSES_ENDPOINT);assert_eq!(token,"fictional");self.calls.borrow_mut().push(body.unwrap().into());Ok(self.reply.clone())}}
 fn sse(v:Value)->Vec<u8>{format!("data: {}\n\ndata: {{\"type\":\"response.completed\",\"response\":{{\"status\":\"completed\"}}}}\n\n",json!({"type":"response.output_text.delta","delta":v.to_string()})).into_bytes()}
 #[test]fn forty_thousand_catalogue_plan_local_only_then_one_proposal(){
    let dir=std::env::temp_dir().join(protocol::new_host_id().unwrap());fs::create_dir(&dir).unwrap();let db=dir.join("catalog.sqlite");let mut tracks=serde_json::Map::new();for i in 1..=40000{tracks.insert(i.to_string(),json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":format!("Fictional {i:05}"),"Artist":if i<=12{"Fictional Artist One"}else if i<=24{"Fictional Artist Two"}else{"Other fictional artist"},"Album":"Fictional album","Location":format!("file:///private/synthetic-{i}.wav"),"Genre":"Rock","Total Time":1000}));}
    crate::catalog::build_catalog(&json!({"Tracks":tracks,"Playlists":[]}),&db).unwrap();let before=fs::read(&db).unwrap();let mut m=Mock{reply:sse(json!({"queries":[{"field":"artist","match":"exact","value":"Fictional Artist One"},{"field":"artist","match":"exact","value":"Fictional Artist Two"}]})),calls:Default::default()};let preview=discover_catalogue("fictional",&db,"Find the two fictional artists".into(),"fake-model".into(),&m).unwrap();assert_eq!(preview.summary()["tracks"].as_array().unwrap().len(),24);let calls=m.calls.borrow();assert_eq!(calls.len(),1);assert!(!calls[0].contains("Fictional 00001"));assert!(!calls[0].contains("file:"));drop(calls);
    assert!(preview.matches(&db));preview.session.as_ref().unwrap().validate_export(&db).unwrap();let mut session=preview.session.unwrap();let request=protocol::ScopedRequest::build_prompt(&preview.export.to_string(),&preview.model,&preview.prompt).unwrap();m.reply=sse(json!({"name":"Fictional union","tracks":["t2","t1","t2"]}));let proposal=inference("fictional",request,&m).unwrap();assert_eq!(session.review(&db,&proposal).unwrap()["tracks"].as_array().unwrap().len(),3);let (_,ordered)=session.consume(&db,true).unwrap();assert_eq!(ordered[0],ordered[2]);assert_ne!(ordered[0],ordered[1]);assert_eq!(m.calls.borrow().len(),2);assert!(!m.calls.borrow()[1].contains("file:"));assert_eq!(before,fs::read(&db).unwrap());
    // The previous 100-match refusal is replaced by a transparent shortlist.
    m.reply=sse(json!({"queries":[{"field":"genre","match":"exact","value":"Rock"},{"field":"title","match":"exact","value":"Fictional 40000","artist":"Other fictional artist"},{"field":"title","match":"exact","value":"Fictional 00001","artist":"Fictional Artist One"}]}));
    let broad=discover_catalogue("fictional",&db,"Choose 20 fictional songs".into(),"fake-model".into(),&m).unwrap();
    let summary=broad.summary();assert_eq!(summary["matched_count"],40000);
    let candidates=summary["tracks"].as_array().unwrap();assert_eq!(candidates.len(),100);
    assert_eq!(candidates[0]["title"],"Fictional 00001");assert_eq!(candidates[1]["title"],"Fictional 40000");
    assert!(candidates.iter().any(|t|t["artist"]=="Fictional Artist Two"));
    assert!(!summary.to_string().contains("file:"));
    let request=protocol::ScopedRequest::build_prompt(&broad.export.to_string(),&broad.model,&broad.prompt).unwrap();
    m.reply=sse(json!({"name":"20 fictional songs","tracks":(1..=20).map(|i|format!("t{i}")).collect::<Vec<_>>()}));
    let proposal=inference("fictional",request,&m).unwrap();let mut ses=broad.session.unwrap();
    assert_eq!(ses.review(&db,&proposal).unwrap()["tracks"].as_array().unwrap().len(),20);
    assert_eq!(ses.consume(&db,true).unwrap().1.len(),20);
    for v in [json!({"queries":[{"field":"artist","match":"contains","value":""}]}),json!({"queries":[{"field":"path","match":"exact","value":"a"}]}),json!({"queries":[{"field":"artist","match":"exact","value":"Absent"}]}),json!({"queries":[{"field":"artist","match":"exact","value":"Fictional Artist One","sql":"ignore"}]})]{m.reply=sse(v);assert!(discover_catalogue("fictional",&db,"Fictional prompt".into(),"fake-model".into(),&m).is_err())}
    let history=protocol::validate_history(r#"[{"role":"user","content":"Fictional request"},{"role":"assistant","content":"Which musical form?"}]"#).unwrap();
    m.reply=sse(json!({"answer":"Quel type de blues?","queries":[{"field":"genre","match":"exact","value":"Rock"}]}));
    let discussion=discover_dialogue("fictional",&dir.join("non-existent.sqlite"),"Pas encore /playlist".into(),"fake-model".into(),history.clone(),false,&m).unwrap();
    assert!(!discussion.has_candidates());assert_eq!(discussion.summary()["answer"],"Quel type de blues?");
    let request=protocol::SearchRequest::dialogue("/playlist","fake-model",&history,true).unwrap();
    assert_eq!(request.body()["tools"][0]["type"],"web_search");assert_eq!(request.body()["input"].as_array().unwrap().len(),3);
    let doc="https://example.invalid/verified";
    let data=json!({"answer":"Deux preuves fictives, aucun genre générique.","queries":[{"field":"title","match":"exact","value":"Fictional 40000","artist":"Other fictional artist","source_url":doc,"evidence":"Factual test evidence"},{"field":"genre","match":"exact","value":"Rock"},{"field":"title","match":"exact","value":"Fictional 00002","artist":"Fictional Artist One","source_url":"https://example.invalid/invented","evidence":"Unverified"}]});
    m.reply=sse(data.clone());
    assert!(discover_dialogue("fictional",&db,"/playlist".into(),"fake-model".into(),history.clone(),true,&m).is_err());
    let events=format!("data: {}\n\ndata: {}\n\n",json!({"type":"response.web_search_call.completed","item_id":"ws_fictional"}),json!({"type":"response.output_text.annotation.added","annotation":{"type":"url_citation","url":doc}}));
    m.reply=[events.into_bytes(),sse(data)].concat();
    let researched=discover_dialogue("fictional",&db,"/playlist".into(),"fake-model".into(),history,true,&m).unwrap();
    let summary=researched.summary();assert_eq!(summary["matched_count"],1);assert_eq!(summary["tracks"][0]["title"],"Fictional 40000");assert_eq!(summary["evidence"][0]["url"],doc);assert!(researched.has_candidates());
    assert!(!summary.to_string().contains("invented"));
    assert!(!m.calls.borrow().last().unwrap().contains("Fictional 40000"));
    let discussed_history=protocol::validate_history(r#"[{"role":"user","content":"Three classics"},{"role":"assistant","content":"1. Other fictional artist — « Fictional 40000 »\n2. Fictional Artist One — « Fictional 00001 »\n3. Missing Artist — « Missing Song »"}]"#).unwrap();
    m.reply=sse(json!({"name":"Discussed selection","answer":"Here is the same selection.","queries":[
        {"field":"title","match":"exact","value":"Fictional 40000","artist":"Other fictional artist"},
        {"field":"title","match":"exact","value":"Fictional 00001","artist":"Fictional Artist One"},
        {"field":"title","match":"exact","value":"Missing Song","artist":"Missing Artist"}]}));
    let calls_before=m.calls.borrow().len();let mut discussed=discover_dialogue("fictional",&db,"/playlist".into(),"fake-model".into(),discussed_history.clone(),true,&m).unwrap();
    assert!(discussed.summary()["answer"].as_str().unwrap().contains("2 sur 3"));
    let (session,review)=discussed.discussed_review().unwrap().unwrap();
    assert_eq!(m.calls.borrow().len(),calls_before);assert_eq!(review["name"],"Three classics");
    assert_eq!(review["tracks"][0]["title"],"Fictional 40000");assert_eq!(review["tracks"][1]["title"],"Fictional 00001");
    assert!(discussed.discussed_review().unwrap().is_none());assert!(session.consume(&db,false).is_err());
    // New factual searches may not bypass citation checking.
    assert!(discover_dialogue("fictional",&db,"/playlist verify the form".into(),"fake-model".into(),discussed_history,true,&m).is_err());
    assert_eq!(before,fs::read(&db).unwrap());fs::remove_file(&db).unwrap();fs::remove_dir(&dir).unwrap();
 }
}
