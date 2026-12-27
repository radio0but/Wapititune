// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit source path mapping for legacy iTunes imports. This rewrites
//! metadata only, never scans/copies/opens the target audio files.
use serde_json::{Value, json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
use std::os::unix::fs::MetadataExt;
use std::{
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Windows,
    Unc,
    Posix,
    Relative,
}
fn decode_percent(value: &str) -> Result<String, String> {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).ok_or("Invalid URI escape")?;
            out.push(
                u8::from_str_radix(
                    std::str::from_utf8(hex).map_err(|_| "Invalid URI escape")?,
                    16,
                )
                .map_err(|_| "Invalid URI escape")?,
            );
            i += 3
        } else {
            out.push(bytes[i]);
            i += 1
        }
    }
    String::from_utf8(out).map_err(|_| "Non-UTF-8 legacy path".to_owned())
}
fn logical(raw: &str) -> Result<(Kind, Vec<String>), String> {
    let mut s=if let Some(rest)=raw.strip_prefix("file://"){
        if rest.contains(['?','#']){return Err("Invalid unescaped URI query/fragment".into())}
        if rest.starts_with('/'){decode_percent(rest)?}
        else{
            let (authority,path)=rest.split_once('/').ok_or("File URI has no path")?;
            if authority.eq_ignore_ascii_case("localhost"){format!("/{}",decode_percent(path)?)}
            else{
                if authority.is_empty()||authority.contains(['@',':','?','#','\\','%']){return Err("Invalid file URI authority".into())}
                format!("//{authority}/{}",decode_percent(path)?)
            }
        }
    }else{raw.to_owned()};
    // A literal backslash is legal in a POSIX filename. Only normalize
    // separators for recognized drive and UNC paths.
    let b=s.as_bytes();
    let drive=(b.len()>=2&&b[0].is_ascii_alphabetic()&&b[1]==b':')||
        (b.len()>=3&&b[0]==b'/'&&b[1].is_ascii_alphabetic()&&b[2]==b':');
    if drive||s.starts_with("\\\\")||s.starts_with("//"){s=s.replace('\\',"/");}
    // Drive-letter file URI /C:/... -> C:/...
    let b = s.as_bytes();
    if b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && b[3] == b'/' {
        s.remove(0);
    }
    let b = s.as_bytes();
    let kind = if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        if b.len()>2&&b[2]!=b'/'{return Err("Drive-relative paths are not absolute".into())}
        Kind::Windows
    } else if s.starts_with("//") {
        Kind::Unc
    } else if s.starts_with('/') {
        Kind::Posix
    } else {
        // A raw relative ITL reference has no prevailing Linux path. Only
        // an explicitly supplied "." origin-root rule may associate it.
        // Drive-relative, root-relative Windows and URI-like strings are
        // deliberately not guessed. Literal percent bytes in raw paths
        // remain literal (only file URIs are percent-decoded above).
        if raw.starts_with("file:")||s.is_empty()||s.starts_with('\\')||s.contains(':'){return Err("Unresolved legacy source path".into())}
        s=s.replace('\\',"/");
        if let Some(rest)=s.strip_prefix("./"){s=rest.to_owned();}
        Kind::Relative
    };
    let parts = s
        .split('/')
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if parts
        .iter()
        .any(|p| p == "." || p == ".." || p.contains('\0'))
    {
        return Err("Unsafe path component".into());
    }
    if kind==Kind::Relative&&parts.is_empty(){return Err("Empty relative source path".into())}
    if kind==Kind::Unc&&parts.len()<2{return Err("Incomplete UNC path".into())}
    Ok((kind, parts))
}
/// Compare legacy encoded paths without opening any media.
pub fn equivalent_source_paths(a:&str,b:&str)->bool{
    if a==b{return true}
    let (Ok((ak,av)),Ok((bk,bv)))=(logical(a),logical(b))else{return false};
    ak==bk&&av.len()==bv.len()&&av.iter().zip(&bv).all(|(x,y)|if matches!(ak,Kind::Posix|Kind::Relative){x==y}else{x.to_lowercase()==y.to_lowercase()})
}
#[derive(Clone,Debug)]
pub struct PathMap {
    kind: Kind,
    source: Vec<String>,
    destination: PathBuf,
}
impl PathMap {
    pub fn new(source: &str, destination: &Path) -> Result<Self, String> {
        if !destination.is_absolute()
            || destination
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err("Destination must be an absolute Linux path without '..'".into());
        }
        let (kind, source) = if source=="."{(Kind::Relative,vec![])}else{let (kind,parts)=logical(source)?;if kind==Kind::Relative{return Err("Use \".\" for an explicit original relative-library root".into())} (kind,parts)};
        Ok(Self {
            kind,
            source,
            destination: destination.to_owned(),
        })
    }
    fn apply(&self, kind: Kind, parts: &[String]) -> Option<PathBuf> {
        if kind != self.kind || parts.len() < self.source.len() {
            return None;
        }
        let equal = self.source.iter().zip(parts).all(|(a, b)| {
            if matches!(kind,Kind::Posix|Kind::Relative) {
                a == b
            } else {
                a.to_lowercase() == b.to_lowercase()
            }
        });
        if !equal {
            return None;
        }
        let mut dest = self.destination.clone();
        for part in &parts[self.source.len()..] {
            dest.push(part)
        }
        Some(dest)
    }
}
pub(crate) fn uri(path: &Path) -> String {
    let mut s = String::from("file:///");
    use std::fmt::Write;
    for &b in path.as_os_str().as_bytes().iter().skip(1) {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            s.push(b as char)
        } else {
            write!(s, "%{b:02X}").unwrap()
        }
    }
    s
}
enum Match{
    None,Unique(PathBuf),Ambiguous(Vec<PathBuf>),
}
fn best_match(maps:&[PathMap],kind:Kind,parts:&[String])->Match{
    let mut longest=None;let mut candidates=BTreeSet::new();
    for m in maps{
        if let Some(path)=m.apply(kind,parts){
            if longest.is_none_or(|n|m.source.len()>n){longest=Some(m.source.len());candidates.clear()}
            if longest==Some(m.source.len()){candidates.insert(path);}
        }
    }
    match candidates.len(){0=>Match::None,1=>Match::Unique(candidates.into_iter().next().unwrap()),_=>Match::Ambiguous(candidates.into_iter().collect())}
}
pub fn apply(library: &mut Value, maps: &[PathMap]) -> Result<usize, String> {
    let legacy_managed=library["RockDock File Mode"]=="copy-organized";
    let tracks=library.get_mut("Tracks").and_then(Value::as_object_mut).ok_or("Missing tracks")?;
    let mut changes=Vec::new();
    for (id,record) in tracks.iter(){
        if record["RockDock Managed Copy"]==true||(legacy_managed&&record.get("RockDock Managed Copy").is_none()&&record["RockDock Original Location"].is_string()){continue}
        let Some(raw)=record.get("RockDock Original Location").or_else(||record.get("Location")).and_then(Value::as_str)else{continue};
        let Ok((kind,parts))=logical(raw)else{continue};
        match best_match(maps,kind,&parts){
            Match::Unique(path)=>{
                let target=uri(&path);
                if kind==Kind::Relative{
                    let size=record["Size"].as_u64().filter(|v|*v>0);
                    if reference_status(&target,size)!="exists"{return Err(format!("Relative origin association is missing, nonregular, symlinked or size-mismatched for track {id}; no locations changed"))}
                }
                changes.push((id.clone(),raw.to_owned(),target))
            },
            Match::Ambiguous(_)=>return Err(format!("Ambiguous equal-length source rules for track {id}; no locations changed")),
            Match::None=>{},
        }
    }
    let count=changes.len();
    for (id,old,new) in changes{
        let record=tracks.get_mut(&id).ok_or("Mapping track disappeared")?;
        record["RockDock Original Location"]=json!(old);record["Location"]=json!(new);record["RockDock Managed Copy"]=json!(false);
        if let Some(m)=record.as_object_mut(){m.remove("RockDock Source Fingerprint");}
    }
    Ok(count)
}

pub const MAX_MAPPING_TRACKS:usize=200_000;
#[derive(Clone,Debug,serde::Deserialize,serde::Serialize)]
pub struct Rule{pub source:String,pub destination:PathBuf}
pub fn parse_rules(rules:&[Rule])->Result<Vec<PathMap>,String>{
    if rules.len()>32{return Err("At most 32 explicit prefix rules".into())}
    rules.iter().map(|r|{
        if r.source.len()>8192||r.destination.as_os_str().len()>8192{return Err("Prefix rule too long".into())}
        PathMap::new(&r.source,&r.destination)
    }).collect()
}
#[derive(Clone,Debug)]
pub(crate) struct LocationInput{pub id:String,pub source:String,pub current:String,pub protected:bool,pub removed:bool,pub expected_size:Option<u64>}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
struct StatFingerprint{dev:u64,ino:u64,size:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64}
fn probe(path:&Path)->(&'static str,Option<StatFingerprint>){
    let md=match std::fs::symlink_metadata(path){Ok(m)=>m,Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return("missing",None),Err(_)=>return("inaccessible",None)};
    if !md.file_type().is_file()||md.file_type().is_symlink(){return("not_regular",None)}
    // No following a relinked ancestor outside the explicit path. Ask the
    // user to select the real local root rather than guessing through links.
    if path.canonicalize().ok().as_deref()!=Some(path){return("symlink_or_noncanonical",None)}
    ("exists",Some(StatFingerprint{dev:md.dev(),ino:md.ino(),size:md.size(),mtime:md.mtime(),mtime_ns:md.mtime_nsec(),ctime:md.ctime(),ctime_ns:md.ctime_nsec()}))
}
fn logical_key(kind:Kind,parts:&[String])->String{
    format!("{kind:?}:{}",if matches!(kind,Kind::Posix|Kind::Relative){parts.join("/")}else{parts.iter().map(|v|v.to_lowercase()).collect::<Vec<_>>().join("/")})
}
/// Compare exact decoded reference paths, never bytes or physical identity.
pub(crate) fn reference_key(raw:&str)->Option<String>{let(kind,parts)=logical(raw).ok()?;Some(logical_key(kind,&parts))}
/// Explicit path audit of an existing metadata reference. No open/read of audio,
/// no recursive search; never probe nonlocal/Windows/UNC paths.
pub(crate) fn reference_status(raw:&str,expected:Option<u64>)->&'static str{
    if raw.is_empty(){return "no_location"}
    let Ok((kind,parts))=logical(raw)else{return "unsupported_or_remote"};
    if kind!=Kind::Posix{return "legacy_path"}
    // Pin each parent directory with O_PATH (no directory enumeration and
    // no file data access). fstatat examines only the final named entry and
    // does not follow symlinks, including an adversarial ancestor replacement.
    use std::{ffi::CString,os::fd::{AsRawFd,FromRawFd,OwnedFd}};
    let Some((name,parents))=parts.split_last()else{return "not_regular"};
    if parents.len()>128{return "unsupported_or_remote"}
    let flags=libc::O_PATH|libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC;
    let root=unsafe{libc::open(c"/".as_ptr(),flags)};if root<0{return "inaccessible"}
    let mut dir=unsafe{OwnedFd::from_raw_fd(root)};
    let failure=||match std::io::Error::last_os_error().raw_os_error(){Some(libc::ENOENT)=>"missing",Some(libc::ENOTDIR|libc::ELOOP)=>"symlink_or_noncanonical",_=>"inaccessible"};
    for part in parents{
        let Ok(part)=CString::new(part.as_bytes())else{return "unsupported_or_remote"};
        let fd=unsafe{libc::openat(dir.as_raw_fd(),part.as_ptr(),flags)};if fd<0{return failure()}dir=unsafe{OwnedFd::from_raw_fd(fd)};
    }
    let Ok(name)=CString::new(name.as_bytes())else{return "unsupported_or_remote"};
    let mut stat=std::mem::MaybeUninit::<libc::stat>::uninit();
    if unsafe{libc::fstatat(dir.as_raw_fd(),name.as_ptr(),stat.as_mut_ptr(),libc::AT_SYMLINK_NOFOLLOW)}!=0{return failure()}
    let stat=unsafe{stat.assume_init()};if stat.st_mode&libc::S_IFMT!=libc::S_IFREG{return "not_regular"}
    if expected.is_some_and(|size|u64::try_from(stat.st_size).ok()!=Some(size)){"size_mismatch"}else{"exists"}
}
fn display_source(kind:Kind,parts:&[String])->String{
    match kind{Kind::Windows=>parts.join("/"),Kind::Unc=>format!("//{}",parts.join("/")),Kind::Posix=>format!("/{}",parts.join("/")),Kind::Relative=>parts.join("/")}
}
fn group_prefix(kind:Kind,parts:&[String])->String{
    match kind{
        Kind::Windows=>format!("{}/",parts.first().map(|s|s.to_ascii_uppercase()).unwrap_or_default()),
        Kind::Unc=>format!("//{}/{}",parts[0].to_lowercase(),parts[1].to_lowercase()),
        Kind::Posix=>"/".into(),
        Kind::Relative=>".".into(),
    }
}
fn local_path(raw:&str)->Option<PathBuf>{
    let (kind,parts)=logical(raw).ok()?;if kind!=Kind::Posix{return None}
    let mut path=PathBuf::from("/");for part in parts{path.push(part)}Some(path)
}
#[derive(Clone,Debug,serde::Serialize)]
pub(crate) struct LocationRow{
    pub id:String,pub source:String,pub current:String,pub proposed:Option<String>,
    pub status:String,pub candidates:Vec<String>,pub current_exists:bool,pub expected_size:Option<u64>,pub candidate_size:Option<u64>,pub source_display:String,pub target_display:Option<String>,
    #[serde(skip)]source_key:String,#[serde(skip)]target:Option<PathBuf>,
    #[serde(skip)]fingerprint:Option<StatFingerprint>,
}
pub(crate) struct MappingPlan{pub rows:Vec<LocationRow>,pub report:Value,pub token:String}
pub(crate) fn analyze(inputs:Vec<LocationInput>,rules:&[Rule],library_id:&str,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<MappingPlan,String>{
    use std::sync::atomic::Ordering;
    if inputs.len()>MAX_MAPPING_TRACKS{return Err("Too many tracks for one relocation review (limit 200,000)".into())}
    let maps=parse_rules(rules)?;let mut groups=BTreeMap::<String,usize>::new();
    let mut rows=Vec::with_capacity(inputs.len());
    let mut probe_cache=BTreeMap::<PathBuf,(&'static str,Option<StatFingerprint>)>::new();
    let mut stat=|p:&PathBuf|probe_cache.entry(p.clone()).or_insert_with(||probe(p)).clone();
    let total=inputs.len();
    for (index,r) in inputs.into_iter().enumerate(){
        if cancel.load(Ordering::Relaxed){return Err("Location review cancelled; no catalog changes".into())}
        if index%128==0{progress(index,total)}
        let local=local_path(&r.current);
        let current_exists=!r.removed&&local.as_ref().is_some_and(|p|stat(p).0=="exists");
        let parsed=logical(&r.source);
        let source_key=parsed.as_ref().ok().map(|(k,p)|logical_key(*k,p)).unwrap_or_else(||r.source.clone());
        if let Ok((k,p))=&parsed{*groups.entry(group_prefix(*k,p)).or_default()+=1;}
        let source_display=parsed.as_ref().ok().map(|(k,p)|display_source(*k,p)).unwrap_or_else(||r.source.clone());
        let mut row=LocationRow{id:r.id,source:r.source,current:r.current,proposed:None,status:String::new(),source_display,target_display:None,candidates:vec![],current_exists,expected_size:r.expected_size,candidate_size:None,source_key,target:local.clone(),fingerprint:None};
        if r.removed{row.status="protected_removed_track".into();rows.push(row);continue}
        if r.protected{row.status="protected_managed_copy".into();rows.push(row);continue}
        if row.source.is_empty(){row.status="no_location".into();rows.push(row);continue}
        let Ok((kind,parts))=parsed else{row.status="invalid_or_remote".into();rows.push(row);continue};
        match best_match(&maps,kind,&parts){
            Match::None=>{
                row.status=match local{Some(p)=>format!("local_{}",stat(&p).0),None=>"unmapped_legacy".into()};
            }
            Match::Ambiguous(c)=>{
                row.status="ambiguous_rule".into();
                row.candidates=c.iter().take(32).map(|p|p.to_string_lossy().into_owned()).collect();
            }
            Match::Unique(path)=>{
                let (presence,fp)=stat(&path);row.proposed=Some(uri(&path));row.target_display=Some(path.to_string_lossy().into_owned());
                row.candidate_size=fp.as_ref().map(|v|v.size);
                let mismatch=row.expected_size.zip(row.candidate_size).is_some_and(|(a,b)|a!=b);
                row.fingerprint=fp;
                if local.as_ref()==Some(&path)&&presence=="exists"{
                    row.status=if mismatch{"already_associated_size_mismatch"}else{"already_associated"}.into();
                }else if mismatch{
                    row.status="mapped_size_mismatch".into()
                }else{
                    row.status=format!("mapped_{presence}");
                    if presence=="exists"{row.target=Some(path)}
                }
            }
        }
        rows.push(row);
    }
    progress(total,total);
    // Prevent two different original identities collapsing onto the same
    // local path. Identical source paths (intentional library duplicates)
    // remain distinct occurrences but may reference the same file.
    let mut targets=BTreeMap::<PathBuf,BTreeSet<String>>::new();
    for row in &rows{
        if let Some(p)=&row.target{
            targets.entry(p.clone()).or_default().insert(row.source_key.clone());
        }
    }
    for row in &mut rows{
        if row.status=="mapped_exists"&&row.target.as_ref().is_some_and(|p|targets.get(p).is_some_and(|keys|keys.len()>1)){row.status="target_collision".into();}
    }
    let mut counts=BTreeMap::<String,usize>::new();let mut replacing_existing=0usize;
    let mut h=Sha256::new();h.update(b"rockdock-location-review-v1");h.update(library_id.as_bytes());
    h.update(serde_json::to_vec(rules).map_err(|e|e.to_string())?);
    for row in &rows{
        if cancel.load(Ordering::Relaxed){return Err("Location review cancelled; no catalog changes".into())}
        *counts.entry(row.status.clone()).or_default()+=1;
        if row.status=="mapped_exists"&&row.current_exists{replacing_existing+=1;}
        let bytes=serde_json::to_vec(&(row,&row.fingerprint)).map_err(|e|e.to_string())?;
        h.update((bytes.len()as u64).to_le_bytes());h.update(bytes);
    }
    let token=format!("{:x}",h.finalize());
    let eligible=*counts.get("mapped_exists").unwrap_or(&0);
    let blocked=counts.get("ambiguous_rule").copied().unwrap_or(0)+counts.get("target_collision").copied().unwrap_or(0);
    let priority=|r:&LocationRow|match r.status.as_str(){"ambiguous_rule"|"target_collision"=>0,"mapped_exists"=>2,"already_associated"|"local_exists"=>3,_=>1};
    let mut sample=rows.iter().collect::<Vec<_>>();sample.sort_by_key(|r|priority(r));sample.truncate(200);
    let group_count=groups.len();
    let mut top_groups=groups.into_iter().collect::<Vec<_>>();top_groups.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(&b.0)));top_groups.truncate(64);
    let groups=top_groups.into_iter().collect::<BTreeMap<_,_>>();
    let report=json!({"track_count":rows.len(),"counts":counts,"groups":groups,"group_count":group_count,"eligible":eligible,"blocked":blocked,
        "replacing_existing":replacing_existing,"token":token,"samples":sample,"sample_limit":200,
        "content_verified":false,"read_media":false,"can_apply":eligible>0&&blocked==0});
    Ok(MappingPlan{rows,report,token})
}
pub(crate) fn verify_target(row:&LocationRow)->Result<(),String>{
    if row.status!="mapped_exists"{return Err("Location is not eligible".into())}
    let target=row.target.as_ref().ok_or("Missing location target")?;
    if probe(target).1!=row.fingerprint||row.fingerprint.is_none(){return Err("Destination changed after preview; review again".into())}
    Ok(())
}
pub(crate) fn apply_row(raw:&mut Value,row:&LocationRow)->Result<(),String>{
    verify_target(row)?;
    let obj=raw.as_object_mut().ok_or("Invalid track metadata")?;
    if obj.get("RockDock Original Location").and_then(Value::as_str).is_none_or(str::is_empty){obj.insert("RockDock Original Location".into(),json!(row.source));}
    obj.insert("Location".into(),json!(row.proposed.as_ref().ok_or("Missing destination URI")?));
    obj.remove("RockDock Source Fingerprint");
    obj.insert("RockDock Managed Copy".into(),json!(false));
    Ok(())
}
