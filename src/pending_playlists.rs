// SPDX-License-Identifier: AGPL-3.0-only
//! Local approval inbox. No network, media writes, or remote approval.
//! The user can leave proposals here across requests/restarts.
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::{fs::{self,File,OpenOptions,DirBuilder},io::{Read,Write},os::{fd::AsRawFd,unix::fs::{DirBuilderExt,MetadataExt,OpenOptionsExt}},path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};
const MAX_DRAFTS:usize=100;
const MAX_BYTES:usize=4*1024*1024;
type Result<T>=std::result::Result<T,String>;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Track {id:String,pid:String,title:String,artist:String,album:String,genre:String,duration_ms:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft{id:String,source:PathBuf,library_pid:String,name:String,tracks:Vec<Track>,created:u64,status:String}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct FileData{version:u8,drafts:Vec<Draft>}
struct Store{dir:PathBuf,_lock:File,data:FileData}
fn euid()->u32{unsafe{libc::geteuid()}}
fn valid_id(s:&str)->bool{s.len()==48&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn safe_file(m:&fs::Metadata)->bool{m.is_file()&&m.uid()==euid()&&m.mode()&0o777==0o600&&m.nlink()==1&&m.len()<=MAX_BYTES as u64}
fn track(path:&Path,id:&str)->Result<Track>{
    let r=crate::catalog::track_metadata(path,id)?;
    if crate::media_categories::category(&r).0!="music"{return Err("Morceau non musical.".into())}
    let pid=r["Persistent ID"].as_str().filter(|s|!s.is_empty()&&s.len()<=128).ok_or("Identité musicale absente.")?;
    let field=|k:&str|r[k].as_str().unwrap_or("").to_owned();
    let t=Track{id:id.into(),pid:pid.into(),title:field("Name"),artist:field("Artist"),album:field("Album"),genre:field("Genre"),duration_ms:r["Total Time"].as_u64().unwrap_or(0)};
    if [&t.title,&t.artist,&t.album,&t.genre].iter().any(|s|s.len()>2048||s.chars().any(char::is_control)){return Err("Métadonnées trop longues ou invalides.".into())}
    Ok(t)
}
impl Store{
    fn open_at(dir:&Path)->Result<Self>{
        let parent=dir.parent().ok_or("Dossier invalide")?;
        let pm=fs::symlink_metadata(parent).map_err(|_|"Dossier des préférences absent")?;
        if !pm.is_dir()||pm.uid()!=euid()||pm.mode()&0o022!=0||fs::canonicalize(parent).ok().as_deref()!=Some(parent){return Err("Dossier des préférences non privé".into())}
        match DirBuilder::new().mode(0o700).create(dir){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},_=>return Err("Boîte inaccessible".into())}
        let dm=fs::symlink_metadata(dir).map_err(|_|"Boîte inaccessible")?;
        if !dm.is_dir()||dm.uid()!=euid()||dm.mode()&0o777!=0o700{return Err("Boîte non privée".into())}
        let lock=OpenOptions::new().read(true).write(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(dir.join("lock")).map_err(|_|"Verrou inaccessible")?;
        if !safe_file(&lock.metadata().map_err(|_|"Verrou invalide")?)||unsafe{libc::flock(lock.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}!=0{return Err("Boîte utilisée par une autre instance".into())}
        let f=dir.join("queue.json");
        let data=match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(&f){
            Ok(file)=>{if !safe_file(&file.metadata().map_err(|_|"Boîte invalide")?){return Err("Fichier de boîte non privé".into())}let mut bytes=vec![];file.take((MAX_BYTES+1) as u64).read_to_end(&mut bytes).map_err(|_|"Lecture impossible")?;if bytes.len()>MAX_BYTES{return Err("Boîte trop volumineuse".into())}serde_json::from_slice::<FileData>(&bytes).map_err(|_|"Boîte invalide")?},
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>FileData{version:1,drafts:vec![]},_=>return Err("Boîte inaccessible".into())
        };
        if data.version!=1||data.drafts.len()>MAX_DRAFTS||data.drafts.iter().any(|d|!valid_id(&d.id)||d.tracks.is_empty()||d.tracks.len()>100||!matches!(d.status.as_str(),"pending"|"applying"|"verification_required")){return Err("Boîte invalide".into())}
        Ok(Self{dir:dir.to_owned(),_lock:lock,data})
    }
    fn open()->Result<Self>{let settings=crate::settings::settings_path()?;let root=fs::canonicalize(settings.parent().ok_or("Préférences absentes")?).map_err(|_|"Préférences absentes")?;Self::open_at(&root.join("pending-playlists"))}
    fn save(&self)->Result<()>{
        let target=self.dir.join("queue.json");
        if let Ok(m)=fs::symlink_metadata(&target){if !safe_file(&m){return Err("Boîte non privée".into())}}
        let bytes=serde_json::to_vec(&self.data).map_err(|_|"Boîte invalide")?;if bytes.len()>MAX_BYTES{return Err("Boîte trop volumineuse".into())}
        let tmp=self.dir.join(format!(".queue-{}",crate::siwc_protocol::new_host_id().map_err(|_|"Aléa indisponible")?.replace(':',"-")));
        let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&tmp).map_err(|_|"Écriture impossible")?;
        let outcome=(||{f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|_|"Écriture impossible")?;fs::rename(&tmp,&target).map_err(|_|"Écriture impossible")?;File::open(&self.dir).and_then(|f|f.sync_all()).map_err(|_|"Écriture incertaine")?;Ok(())})();
        if outcome.is_err(){let _=fs::remove_file(&tmp);}outcome
    }
    fn enqueue(&mut self,source:&Path,pid:&str,index:&Path,id:&str,name:String,ids:Vec<String>)->Result<Value>{
        if !valid_id(id)||pid.is_empty()||name.trim().is_empty()||name.len()>512||name.chars().any(char::is_control)||ids.is_empty()||ids.len()>100{return Err("Proposition invalide".into())}
        if self.data.drafts.iter().any(|d|d.id==id){return Err("Proposition déjà déposée".into())}
        if self.data.drafts.len()>=MAX_DRAFTS{return Err("Boîte pleine (100 propositions).".into())}
        let tracks=ids.iter().map(|id|track(index,id)).collect::<Result<Vec<_>>>()?;
        let created=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let count=tracks.len();self.data.drafts.push(Draft{id:id.into(),source:source.to_owned(),library_pid:pid.into(),name:name.clone(),tracks,created,status:"pending".into()});self.save()?;
        Ok(json!({"name":name,"track_count":count,"status":"queued"}))
    }
    fn list(&self,source:&Path,pid:&str)->Value{
        json!(self.data.drafts.iter().filter(|d|d.source==source&&d.library_pid==pid).map(|d|json!({"id":d.id,"name":d.name,"tracks":d.tracks.iter().map(|t|json!({"title":t.title,"artist":t.artist,"album":t.album})).collect::<Vec<_>>(),"created":d.created,"status":d.status})).collect::<Vec<_>>())
    }
    fn claim(&mut self,source:&Path,pid:&str,index:&Path,id:&str,confirmed:bool)->Result<(String,Vec<String>)>{
        if !confirmed{return Err("Confirmation locale requise".into())}
        let d=self.data.drafts.iter_mut().find(|d|d.source==source&&d.library_pid==pid&&d.id==id&&d.status=="pending").ok_or("Proposition indisponible ou déjà traitée")?;
        // A playlist-only revision or play count change is harmless. Track
        // identity and the reviewed text/duration must still be identical.
        for old in &d.tracks{if track(index,&old.id)?!=*old{return Err("Un morceau a changé depuis la proposition; rejetez-la et demandez une nouvelle revue.".into())}}
        let result=(d.name.clone(),d.tracks.iter().map(|t|t.id.clone()).collect());
        d.status="applying".into();self.save()?;Ok(result)
    }
    fn finish(&mut self,source:&Path,pid:&str,id:&str,success:bool)->Result<()>{
        let i=self.data.drafts.iter().position(|d|d.source==source&&d.library_pid==pid&&d.id==id&&d.status=="applying").ok_or("Proposition en cours absente")?;
        if success{self.data.drafts.remove(i);}else{self.data.drafts[i].status="verification_required".into();}self.save()
    }
    fn discard(&mut self,source:&Path,pid:&str,id:&str)->Result<()>{
        let i=self.data.drafts.iter().position(|d|d.source==source&&d.library_pid==pid&&d.id==id).ok_or("Proposition absente")?;self.data.drafts.remove(i);self.save()
    }
}
pub fn enqueue(source:&Path,pid:&str,index:&Path,id:&str,name:String,ids:Vec<String>)->Result<Value>{Store::open()?.enqueue(source,pid,index,id,name,ids)}
pub fn list(source:&Path,pid:&str)->Result<Value>{Ok(Store::open()?.list(source,pid))}
pub fn claim(source:&Path,pid:&str,index:&Path,id:&str,confirmed:bool)->Result<(String,Vec<String>)>{Store::open()?.claim(source,pid,index,id,confirmed)}
pub fn finish(source:&Path,pid:&str,id:&str,success:bool)->Result<()>{Store::open()?.finish(source,pid,id,success)}
pub fn discard(source:&Path,pid:&str,id:&str)->Result<()>{Store::open()?.discard(source,pid,id)}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn persists_multiple_and_refuses_replay(){
        let root=std::env::temp_dir().join(crate::siwc_protocol::new_host_id().unwrap());DirBuilder::new().mode(0o700).create(&root).unwrap();let index=root.join("fixture.sqlite");
        crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Persistent ID":"1111111111111111","Name":"Fictional A","Artist":"Synthetic","Genre":"Blues"},"2":{"Track ID":2,"Persistent ID":"2222222222222222","Name":"Fictional B","Artist":"Synthetic"}},"Playlists":[]}),&index).unwrap();
        let source=root.join("owned.itl");let before=fs::read(&index).unwrap();let a="a".repeat(48);let b="b".repeat(48);let dir=root.join("pending");
        let mut store=Store::open_at(&dir).unwrap();store.enqueue(&source,"library",&index,&a,"First".into(),vec!["2".into(),"1".into(),"2".into()]).unwrap();store.enqueue(&source,"library",&index,&b,"Second".into(),vec!["1".into()]).unwrap();assert!(store.enqueue(&source,"library",&index,&a,"Duplicate".into(),vec!["1".into()]).is_err());assert_eq!(before,fs::read(&index).unwrap());drop(store);
        let mut store=Store::open_at(&dir).unwrap();assert_eq!(store.list(&source,"library").as_array().unwrap().len(),2);assert_eq!(store.list(&source,"other").as_array().unwrap().len(),0);assert!(store.claim(&source,"library",&index,&a,false).is_err());
        assert_eq!(store.claim(&source,"library",&index,&a,true).unwrap().1,vec!["2","1","2"]);drop(store);
        let mut store=Store::open_at(&dir).unwrap();assert!(store.claim(&source,"library",&index,&a,true).is_err());store.finish(&source,"library",&a,true).unwrap();assert_eq!(store.list(&source,"library").as_array().unwrap().len(),1);store.claim(&source,"library",&index,&b,true).unwrap();store.finish(&source,"library",&b,false).unwrap();assert!(store.claim(&source,"library",&index,&b,true).is_err());assert_eq!(before,fs::read(&index).unwrap());drop(store);fs::remove_dir_all(root).unwrap();
    }
}
