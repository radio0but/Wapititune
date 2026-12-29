// SPDX-License-Identifier: AGPL-3.0-only
//! Library-local artwork overrides for explicitly owned native ITL copies.
//! The ITL and media are never written. Images are stored once by SHA-256;
//! tiny links are scoped to canonical ITL path, library PID and track identity.
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{Read,Write},os::unix::{fs::{DirBuilderExt,MetadataExt,OpenOptionsExt},io::AsRawFd},path::{Path,PathBuf}};
const MAX:usize=8*1024*1024;
fn sha(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
fn pid(value:&str)->bool{value.len()==16&&value.bytes().all(|b|b.is_ascii_hexdigit())}
fn hash_ok(value:&str)->bool{value.len()==64&&value.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase())}
fn root()->Result<PathBuf,String>{Ok(crate::settings::settings_path()?.parent().ok_or("No private configuration directory")?.join("native-artwork"))}
pub(crate) fn registry_exists()->bool{root().is_ok_and(|r|r.is_dir())}
fn scope(meta:&Value,raw:&Value)->Result<Option<(PathBuf,String)>,String>{
    let Some(source)=meta["Wapititune Direct ITL Source"].as_str()else{return Ok(None)};
    let library=meta["Library Persistent ID"].as_str().filter(|p|pid(p)).ok_or("Invalid library identity")?;
    let track=raw["Persistent ID"].as_str().filter(|p|pid(p)).ok_or("Invalid track identity")?;
    let location=raw["Location"].as_str().ok_or("Missing track location")?;
    crate::catalog::decode_local_file_uri(location)?;
    let key=sha(&serde_json::to_vec(&(source,library)).map_err(|e|e.to_string())?);
    let link=sha(&serde_json::to_vec(&(track,location)).map_err(|e|e.to_string())?);
    Ok(Some((root()?.join(key),link)))
}
fn private_dir(p:&Path,create:bool)->Result<Option<File>,String>{
    if create{fs::DirBuilder::new().recursive(true).mode(0o700).create(p).map_err(|e|e.to_string())?;}
    let dir=match OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW).open(p){Ok(f)=>f,Err(e)if e.kind()==std::io::ErrorKind::NotFound&&!create=>return Ok(None),Err(e)=>return Err(e.to_string())};
    let m=dir.metadata().map_err(|e|e.to_string())?;
    if !m.is_dir()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o077!=0{return Err("Private artwork directory required".into())}
    Ok(Some(dir))
}
fn read_private(path:&Path,limit:usize)->Result<Option<Vec<u8>>,String>{
    let f=match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path){Ok(f)=>f,Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e.to_string())};
    let m=f.metadata().map_err(|e|e.to_string())?;
    if !m.is_file()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o077!=0||m.len()>limit as u64{return Err("Unsafe or oversized artwork registry file".into())}
    let mut bytes=Vec::new();f.take((limit+1) as u64).read_to_end(&mut bytes).map_err(|e|e.to_string())?;if bytes.len()>limit{return Err("Artwork registry limit exceeded".into())}Ok(Some(bytes))
}
fn atomic(dir:&File,p:&Path,bytes:&[u8])->Result<(),String>{
    let tmp=p.with_extension(format!("{}.{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp).map_err(|e|e.to_string())?;
    let result=(||{f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);fs::rename(&tmp,p).map_err(|e|e.to_string())?;dir.sync_all().map_err(|e|e.to_string())})();let _=fs::remove_file(tmp);result
}
/// None = no customization; Some(None) = explicit hide; Some(Some) = image.
pub(crate) fn read(meta:&Value,raw:&Value)->Result<Option<Option<Vec<u8>>>,String>{
    let Ok(Some((p,link)))=scope(meta,raw)else{return Ok(None)};
    let Some(_root)=private_dir(&root()?,false)?else{return Ok(None)};
    let Some(_dir)=private_dir(&p,false)?else{return Ok(None)};
    let Some(link)=read_private(&p.join(format!("{link}.link")),64)?else{return Ok(None)};
    if link==b"hide"{return Ok(Some(None))}
    let id=std::str::from_utf8(&link).map_err(|_|"Invalid cover link")?;if !hash_ok(id){return Err("Invalid cover link".into())}
    let bytes=read_private(&p.join(format!("{id}.cover")),MAX)?.ok_or("Missing cover blob")?;
    if sha(&bytes)!=id{return Err("Cover blob integrity check failed".into())}crate::catalog::art_dimensions(&bytes)?;Ok(Some(Some(bytes)))
}
fn verify_current(catalog:&Path,id:&str)->Result<(Value,Value),String>{
    let meta=crate::catalog::library_metadata(catalog)?;let raw=crate::catalog::track_metadata(catalog,id)?;
    let source=meta["Wapititune Direct ITL Source"].as_str().ok_or("ITL source missing")?;
    let mut actual=crate::itl_constructor::owned_native_revision(Path::new(source))?;
    if actual.sha256!=meta["Wapititune Direct Source SHA256"].as_str().unwrap_or("")||actual.projection["Library Persistent ID"]!=meta["Library Persistent ID"]||actual.source!=Path::new(source){return Err("ITL copy not editable or stale; reopen".into())}
    let rules:Vec<crate::media_map::Rule>=serde_json::from_value(meta["Wapititune Direct Rules"].clone()).map_err(|_|"Explicit path mapping unavailable")?;
    crate::media_map::apply(&mut actual.projection,&crate::media_map::parse_rules(&rules)?)?;
    let projected=actual.projection["Tracks"].get(id).ok_or("Selected track missing")?;
    for field in ["Persistent ID","Location","Name","Artist","Album","Total Time"]{if projected.get(field)!=raw.get(field){return Err("Selected track differs from ITL; reopen".into())}}
    let pid=raw["Persistent ID"].as_str().ok_or("Missing track identity")?;
    if actual.projection["Tracks"].as_object().ok_or("Native tracks missing")?.values().filter(|x|x["Persistent ID"]==pid).count()!=1{return Err("Ambiguous track identity".into())}
    Ok((meta,raw))
}
pub(crate) enum Edit<'a>{Set(&'a [u8]),Hide,Restore}
pub(crate) fn edit(catalog:&Path,id:&str,edit:Edit<'_>)->Result<(),String>{
    let (meta,raw)=verify_current(catalog,id)?;let (p,link)=scope(&meta,&raw)?.ok_or("Native artwork registry unavailable")?;
    let _root=private_dir(&root()?,true)?.ok_or("Private artwork root unavailable")?;
    let dir=private_dir(&p,true)?.ok_or("Private artwork directory unavailable")?;
    if unsafe{libc::flock(dir.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}!=0{return Err("Artwork registry busy; retry".into())}
    let link=p.join(format!("{link}.link"));
    match edit{
        Edit::Set(bytes)=>{crate::catalog::art_dimensions(bytes)?;let sha=sha(bytes);let blob=p.join(format!("{sha}.cover"));if let Some(old)=read_private(&blob,MAX)?{if old!=bytes{return Err("Cover blob integrity check failed".into())}}else{atomic(&dir,&blob,bytes)?;}atomic(&dir,&link,sha.as_bytes())},
        Edit::Hide=>atomic(&dir,&link,b"hide"),
        Edit::Restore=>{match fs::remove_file(&link){Ok(())=>(),Err(e)if e.kind()==std::io::ErrorKind::NotFound=>(),Err(e)=>return Err(e.to_string())}dir.sync_all().map_err(|e|e.to_string())}
    }
}
