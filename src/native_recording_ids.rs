// SPDX-License-Identifier: AGPL-3.0-only
//! Explicitly reviewed recording associations for owned native ITL copies.
//! The proven ITL writer has no MusicBrainz field. This bounded app-private
//! registry retains only the independently verified public recording UUID,
//! a local identity hash, and public similarity responses, never audio/history.
use crate::recommendations::{mbid,Similar,Track};
use serde::{Serialize,Deserialize};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,fs::{self,File,OpenOptions},io::{Read,Write},os::unix::{fs::{DirBuilderExt,MetadataExt,OpenOptionsExt},io::AsRawFd},path::{Path,PathBuf},sync::atomic::{AtomicBool,Ordering}};
const MAX_BYTES:u64=4*1024*1024;
const MAX_ASSOCIATIONS:usize=20_000;
const MAX_RESULTS:usize=100;
const MAX_SEEDS:usize=200;
#[derive(Clone,Serialize,Deserialize)]
struct Association{identity:String,mbid:String}
#[derive(Clone,Serialize,Deserialize)]
struct PublicRanking{fetched_at:u64,values:Vec<Similar>}
#[derive(Default,Serialize,Deserialize)]
#[serde(default)]
pub(crate) struct Data{associations:BTreeMap<String,Association>,public_rankings:BTreeMap<String,PublicRanking>,cooldown:u64}
pub(crate) struct Registry{root:PathBuf,key:String}
fn sha(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn pid(value:&str)->bool{value.len()==16&&value.bytes().all(|b|b.is_ascii_hexdigit())}
fn owned_private_file(file:&File)->Result<(),String>{
    let m=file.metadata().map_err(|e|e.to_string())?;
    if !m.is_file()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o077!=0{return Err("Unsafe recording registry file".into())}
    Ok(())
}
pub(crate) fn identity(t:&Track)->Result<String,String>{
    let path=crate::catalog::decode_local_file_uri(&t.uri)?;
    let m=fs::symlink_metadata(&path).map_err(|e|e.to_string())?;
    if !m.is_file()||m.file_type().is_symlink(){return Err("Recording must be a regular local file".into())}
    // No media is opened or hashed. A changed path, metadata identity,
    // inode, size or timestamp invalidates the association conservatively.
    Ok(sha(&serde_json::to_vec(&serde_json::json!([t.pid,t.title,t.artist,t.album,t.duration_ms,t.uri,m.dev(),m.ino(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec()])).map_err(|e|e.to_string())?))
}
impl Registry{
    pub(crate) fn for_catalog(catalog:&Path,root:Option<&Path>)->Result<Option<Self>,String>{
        let meta=crate::catalog::library_metadata(catalog)?;
        let Some(source)=meta["Wapititune Direct ITL Source"].as_str()else{return Ok(None)};
        let library=meta["Library Persistent ID"].as_str().filter(|p|pid(p)).ok_or("Invalid library identity")?;
        // Canonical source identity comes from direct_index. An unrelated
        // copied ITL with the same library PID cannot inherit associations.
        let key=sha(&serde_json::to_vec(&(source,library)).map_err(|e|e.to_string())?);
        let root=match root{Some(r)=>r.to_owned(),None=>crate::settings::settings_path()?.parent().ok_or("No private configuration directory")?.join("native-recording-ids")};
        Ok(Some(Self{root,key}))
    }
    fn path(&self)->PathBuf{self.root.join(format!("{}.json",self.key))}
    fn directory(&self,create:bool)->Result<Option<File>,String>{
        if create {fs::DirBuilder::new().recursive(true).mode(0o700).create(&self.root).map_err(|e|e.to_string())?}
        let f=match OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW).open(&self.root){
            Ok(f)=>f,Err(e)if e.kind()==std::io::ErrorKind::NotFound&&!create=>return Ok(None),Err(e)=>return Err(e.to_string())
        };
        let m=f.metadata().map_err(|e|e.to_string())?;
        if !m.is_dir()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o077!=0{return Err("Recording registry must be a private directory".into())}
        Ok(Some(f))
    }
    fn read_data(&self)->Result<Data,String>{
        let f=match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(self.path()){
            Ok(f)=>f,Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return Ok(Data::default()),Err(e)=>return Err(e.to_string())
        };
        owned_private_file(&f)?;
        let mut bytes=Vec::new();f.take(MAX_BYTES+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        if bytes.len() as u64>MAX_BYTES{return Err("Recording registry too large".into())}
        let v:Data=serde_json::from_slice(&bytes).map_err(|_|"Invalid recording registry")?;
        if v.associations.len()>MAX_ASSOCIATIONS||v.public_rankings.len()>MAX_SEEDS{return Err("Recording registry limit exceeded".into())}
        Ok(v)
    }
    pub(crate) fn load(&self)->Result<Data,String>{
        let Some(_dir)=self.directory(false)?else{return Ok(Data::default())};
        self.read_data()
    }
    fn modify(&self,edit:impl FnOnce(&mut Data)->Result<(),String>)->Result<(),String>{
        let dir=self.directory(true)?.ok_or("No registry directory")?;
        // Directory-wide lock serializes explicit association or public cache
        // updates by different app processes. Readers see old or new JSON.
        if unsafe{libc::flock(dir.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}!=0{return Err("Recording registry busy; retry".into())}
        let mut data=self.read_data()?;edit(&mut data)?;
        let bytes=serde_json::to_vec(&data).map_err(|e|e.to_string())?;
        if bytes.len() as u64>MAX_BYTES||data.associations.len()>MAX_ASSOCIATIONS{return Err("Recording registry limit exceeded".into())}
        let tmp=self.root.join(format!(".{}-{}-{}.tmp",self.key,std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
        let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp).map_err(|e|e.to_string())?;
        let result=(||{f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);fs::rename(&tmp,self.path()).map_err(|e|e.to_string())?;dir.sync_all().map_err(|e|e.to_string())})();
        let _=fs::remove_file(tmp);result
    }
    pub(crate) fn apply(&self,data:&Data,tracks:&mut [Track],cancel:&AtomicBool)->Result<(),String>{
        let mut counts=std::collections::HashMap::<String,usize>::new();
        for t in tracks.iter(){if data.associations.contains_key(&t.pid){*counts.entry(t.pid.clone()).or_default()+=1;}}
        for t in tracks {
            if cancel.load(Ordering::Relaxed){return Err("Recommandations annulées".into())}
            // Existing tags already in the projection take precedence.
            if t.recording_mbid.is_some()||counts.get(&t.pid)!=Some(&1){continue}
            if let Some(a)=data.associations.get(&t.pid){
                if identity(t).ok().as_deref()==Some(&a.identity) {t.recording_mbid=mbid(&a.mbid)}
            }
        }
        Ok(())
    }
    pub(crate) fn cached(&self,seed:&str)->Result<Option<(u64,Vec<Similar>)>,String>{
        Ok(self.load()?.public_rankings.remove(seed).filter(|v|v.values.len()<=MAX_RESULTS&&v.values.iter().all(|v|mbid(&v.recording_mbid).as_deref()==Some(&v.recording_mbid)&&v.score>0)).map(|v|(v.fetched_at,v.values)))
    }
    pub(crate) fn store_public(&self,seed:&str,when:u64,values:&[Similar])->Result<(),String>{
        if mbid(seed).as_deref()!=Some(seed)||values.len()>MAX_RESULTS||values.iter().any(|v|mbid(&v.recording_mbid).as_deref()!=Some(&v.recording_mbid)||v.score==0){return Err("Invalid public ranking".into())}
        self.modify(|d|{d.public_rankings.insert(seed.into(),PublicRanking{fetched_at:when,values:values.to_vec()});
            while d.public_rankings.len()>MAX_SEEDS{let oldest=d.public_rankings.iter().min_by_key(|(_,v)|v.fetched_at).map(|(k,_)|k.clone()).unwrap();d.public_rankings.remove(&oldest);}
            Ok(())})
    }
    pub(crate) fn cooldown(&self)->Result<u64,String>{Ok(self.load()?.cooldown)}
    pub(crate) fn store_cooldown(&self,until:u64)->Result<(),String>{self.modify(|d|{d.cooldown=d.cooldown.max(until);Ok(())})}
}
/// Caller must explicitly confirm the selected recording UUID. This does not
/// edit ITL or embedded media tags, and refuses a stale/unowned ITL revision.
pub fn associate(catalog:&Path,id:&str,recording:&str)->Result<(),String>{associate_in(catalog,id,recording,None)}
pub(crate) fn associate_in(catalog:&Path,id:&str,recording:&str,root:Option<&Path>)->Result<(),String>{
    let recording=mbid(recording).ok_or("Invalid recording MBID")?;
    let m=crate::catalog::library_metadata(catalog)?;
    let (source,revision,library)=(m["Wapititune Direct ITL Source"].as_str().ok_or("ITL source missing")?,m["Wapititune Direct Source SHA256"].as_str().ok_or("ITL revision missing")?,m["Library Persistent ID"].as_str().ok_or("Library PID missing")?);
    // The fast marker check used by the UI is only a capability hint.
    // Explicit association must bind the actual current owned ITL bytes,
    // including the selected track and its local mapping.
    let mut actual=crate::itl_constructor::owned_native_revision(Path::new(source))?;
    if actual.sha256!=revision||actual.projection["Library Persistent ID"]!=library||actual.source!=Path::new(source){return Err("ITL copy not editable or stale; reopen".into())}
    let rules:Vec<crate::media_map::Rule>=serde_json::from_value(m["Wapititune Direct Rules"].clone()).map_err(|_|"Explicit path mapping unavailable")?;
    crate::media_map::apply(&mut actual.projection,&crate::media_map::parse_rules(&rules)?)?;
    let projected=actual.projection["Tracks"].get(id).ok_or("Selected track missing in actual ITL")?;
    let cached=crate::catalog::track_metadata(catalog,id)?;
    for field in ["Persistent ID","Name","Artist","Album","Total Time","Location"]{
        if projected.get(field)!=cached.get(field){return Err("Selected track differs from actual ITL; reopen".into())}
    }
    let r=Registry::for_catalog(catalog,root)?.ok_or("Native registry unavailable")?;
    let tracks=crate::catalog::recommendation_tracks(catalog)?;
    let t=tracks.iter().find(|t|t.id==id).ok_or("Selected track missing")?;
    if !pid(&t.pid)||tracks.iter().filter(|p|p.pid==t.pid).count()!=1||actual.projection["Tracks"].as_object().ok_or("Native tracks missing")?.values().filter(|p|p["Persistent ID"]==t.pid).count()!=1{return Err("Ambiguous persistent track identity".into())}
    let association=Association{identity:identity(t)?,mbid:recording};
    r.modify(|d|{d.associations.insert(t.pid.clone(),association);Ok(())})
}
