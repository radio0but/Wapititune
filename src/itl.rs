// SPDX-License-Identifier: AGPL-3.0-only
//! Experimental read-only ITL adapter, using the attributed and bounded MIT
//! parser vendored in vendor/itl-rs. No iTunes write operations are exposed.
use serde_json::{Map, Value, json};
use std::{collections::HashSet, io::Read, path::Path};
const MAX_COMPRESSED: u64 = 128 * 1024 * 1024;
pub const TESTED_HEADER_VERSION: &str = "12.10.11.2";

#[derive(Debug)]
pub struct Header {
    pub version: String,
    pub size: usize,
}
pub fn inspect_header(raw: &[u8]) -> Result<Header, String> {
    if raw.len() < 144 || &raw[..4] != b"hdfm" {
        return Err("Not a supported ITL envelope (hdfm)".into());
    }
    if u32::from_be_bytes(raw[4..8].try_into().unwrap()) != 144 {
        return Err("Unsupported ITL envelope length".into());
    }
    let declared = u32::from_be_bytes(raw[8..12].try_into().unwrap()) as usize;
    if declared != raw.len() {
        return Err("ITL length mismatch; possibly truncated or inconsistent copy".into());
    }
    let n = raw[16] as usize;
    if n == 0 || 17 + n > 144 {
        return Err("Invalid ITL version field".into());
    }
    let version = std::str::from_utf8(&raw[17..17 + n])
        .map_err(|_| "Invalid ITL version encoding")?
        .to_owned();
    Ok(Header {
        version,
        size: raw.len(),
    })
}
fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| e.to_string())?;
    let before = file.metadata().map_err(|e| e.to_string())?;
    if !before.is_file() {
        return Err("ITL input must be a regular copied file".into());
    }
    if before.len() > MAX_COMPRESSED {
        return Err("ITL exceeds 128 MiB compressed input limit".into());
    }
    let mut buf = Vec::new();
    (&mut file)
        .take(MAX_COMPRESSED + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    let after = file.metadata().map_err(|e| e.to_string())?;
    if before.len() != after.len()
        || before.mtime() != after.mtime()
        || before.mtime_nsec() != after.mtime_nsec()
        || before.ctime() != after.ctime()
        || before.ctime_nsec() != after.ctime_nsec()
    {
        return Err("ITL changed while reading; work from a stable copied library".into());
    }
    if buf.len() as u64 > MAX_COMPRESSED {
        return Err("ITL exceeds 128 MiB compressed input limit".into());
    }
    Ok(buf)
}
fn parse(raw: &[u8]) -> Result<itl_rs::ItlFile, String> {
    std::panic::catch_unwind(|| itl_rs::ItlFile::from_bytes(raw))
        .map_err(|_| "ITL parser rejected an unexpected binary structure".to_owned())?
        .map_err(|e| e.to_string())
}
pub fn probe(path: &Path) -> Result<Value, String> {
    let raw = bytes(path)?;
    let header = inspect_header(&raw)?;
    let lib = parse(&raw)?;
    Ok(
        json!({"format":"ITL","version":header.version,"bytes":header.size,
        "header_version_tested":header.version==TESTED_HEADER_VERSION,
        "tracks":lib.tracks().len(),"playlists":lib.playlists().len(),
        "albums":lib.albums().len(),"artists":lib.artists().len(),
        "library_persistent_id":format!("{:016X}",lib.library_persistent_id()),
        "read_only":true,"production_compatibility_verified":false,
        "note":"Experimental parser; metadata/identity fidelity must be compared against the original iTunes export."}),
    )
}
fn date(secs: i64) -> Option<String> {
    let secs = libc::time_t::try_from(secs).ok()?;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
    if unsafe { libc::gmtime_r(&secs, tm.as_mut_ptr()) }.is_null() {
        return None;
    }
    let tm = unsafe { tm.assume_init() };
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    ))
}
fn text_field(map: &mut Map<String, Value>, key: &str, v: Option<&str>) {
    if let Some(v) = v {
        map.insert(key.to_owned(), json!(v));
    }
}
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPH: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = ((c[0] as u32) << 16)
            | ((c.get(1).copied().unwrap_or(0) as u32) << 8)
            | (c.get(2).copied().unwrap_or(0) as u32);
        out.push(ALPH[((n >> 18) & 63) as usize] as char);
        out.push(ALPH[((n >> 12) & 63) as usize] as char);
        out.push(if c.len() > 1 {
            ALPH[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            ALPH[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}
fn file_uri(path: &str) -> String {
    // ITL stores raw OS paths. Preserve raw source text separately. A drive
    // letter / UNC share is not automatically mapped to a Linux location.
    if path.starts_with("file://") {
        return path.to_owned();
    }
    // Do not turn a relative legacy path into a fictitious Linux root
    // reference. Preserve the exact text for explicit origin-root review.
    let bytes=path.as_bytes();
    let drive=bytes.len()>=3&&bytes[0].is_ascii_alphabetic()&&bytes[1]==b':'&&matches!(bytes[2],b'/'|b'\\');
    if !path.starts_with('/')&&!drive&&!path.starts_with("\\\\"){return path.to_owned()}
    let path=if drive||path.starts_with("\\\\"){path.replace('\\',"/")}else{path.to_owned()};
    let mut result = String::from("file://localhost");
    if !path.starts_with('/') {
        result.push('/')
    }
    use std::fmt::Write;
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b':' | b'-' | b'_' | b'.' | b'~') {
            result.push(b as char)
        } else {
            write!(&mut result, "%{b:02X}").unwrap()
        }
    }
    result
}
/// Experimental catalog projection for the checked header version only.
/// Source ID/metadata interpretation requires populated ground-truth testing;
/// preserve the original copy and clearly label the result.
pub fn import_experimental(path: &Path) -> Result<Value, String> {
    let raw=bytes(path)?;
    import_experimental_bytes(&raw)
}
/// Direct read-only ITL input. The derived SQLite file is merely a private,
/// disposable index, keyed by source bytes, path, explicit mappings and
/// index format. Media files are never opened by this operation.
#[derive(Debug,PartialEq,Eq)]
pub enum DirectOpenError {
    UnsupportedVersion(String),
    InvalidHeader(String),
    InvalidStructure(String),
    Other(String),
}
impl From<String> for DirectOpenError {fn from(value:String)->Self{Self::Other(value)}}
impl From<&str> for DirectOpenError {fn from(value:&str)->Self{Self::Other(value.to_owned())}}
impl std::fmt::Display for DirectOpenError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        match self {
            Self::UnsupportedVersion(version)=>write!(f,"Unverified ITL version {}; only {} is available for direct preview",version,TESTED_HEADER_VERSION),
            Self::InvalidHeader(reason)|Self::InvalidStructure(reason)|Self::Other(reason)=>f.write_str(reason),
        }
    }
}
pub fn direct_index(source:&Path,cache:&Path,rules:&[crate::media_map::Rule],cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    direct_index_diagnostic(source,cache,rules,cancel).map_err(|e|e.to_string())
}
pub fn direct_index_diagnostic(source:&Path,cache:&Path,rules:&[crate::media_map::Rule],cancel:&std::sync::atomic::AtomicBool)->Result<Value,DirectOpenError>{
    use std::os::unix::{fs::{DirBuilderExt,MetadataExt,PermissionsExt},ffi::OsStrExt};
    use std::sync::atomic::Ordering;
    use sha2::{Digest,Sha256};
    let source=if source.is_dir(){
        let report=crate::itunes_folder::inspect(source)?;
        let name=report["single_itl_candidate"].as_str().ok_or("Choose exactly one recognized ITL file in this folder")?;
        source.join(name)
    }else{source.to_owned()};
    let md=std::fs::symlink_metadata(&source).map_err(|e|e.to_string())?;
    if !md.is_file()||md.file_type().is_symlink(){return Err("Direct ITL input requires a regular file, not a symlink".into())}
    let raw=bytes(&source)?;
    let source=source.canonicalize().map_err(|e|e.to_string())?;
    let current=std::fs::symlink_metadata(&source).map_err(|e|e.to_string())?;
    if current.dev()!=md.dev()||current.ino()!=md.ino()||current.mtime()!=md.mtime()||current.mtime_nsec()!=md.mtime_nsec()||current.ctime()!=md.ctime()||current.ctime_nsec()!=md.ctime_nsec(){return Err("ITL changed while resolving source; retry from stable library".into())}
    let header=inspect_header(&raw).map_err(DirectOpenError::InvalidHeader)?;
    if header.version!=TESTED_HEADER_VERSION {
        // Only show a plausible version string; arbitrary bytes are not an
        // authenticated writer identity and must not become GUI markup.
        let v=&header.version;
        if v.len()>32||v.split('.').count()<2||v.split('.').any(|p|p.is_empty()||!p.bytes().all(|c|c.is_ascii_digit())) {
            return Err(DirectOpenError::InvalidHeader("Invalid ITL version field".into()));
        }
        return Err(DirectOpenError::UnsupportedVersion(header.version));
    }
    if cancel.load(Ordering::Relaxed){return Err("ITL preview cancelled".into())}
    let maps=crate::media_map::parse_rules(rules)?;
    let source_hash=format!("{:x}",Sha256::digest(&raw));
    let mut hash=Sha256::new();hash.update(b"wapititune-direct-itl-index-v6\0");hash.update(source_hash.as_bytes());hash.update(source.as_os_str().as_bytes());hash.update([0]);hash.update(serde_json::to_vec(rules).map_err(|e|e.to_string())?);
    let key=format!("{:x}",hash.finalize());
    match std::fs::DirBuilder::new().mode(0o700).create(cache){
        Ok(())=>(),Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>(),Err(e)=>return Err(e.to_string().into())
    }
    let cm=std::fs::symlink_metadata(cache).map_err(|e|e.to_string())?;
    if !cm.is_dir()||cm.file_type().is_symlink()||cm.uid()!=unsafe{libc::geteuid()}||cm.mode()&0o077!=0{return Err("ITL index cache must be a private owned real directory (0700)".into())}
    let cache=cache.canonicalize().map_err(|e|e.to_string())?;
    let dest=cache.join(format!("{key}.sqlite"));
    let mut cache_hit=false;let mapped;
    if let Ok(m)=std::fs::symlink_metadata(&dest){
        if !m.is_file()||m.file_type().is_symlink()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o222!=0{return Err("Unsafe or writable derived ITL index; refuse reuse".into())}
        let meta=crate::catalog::library_metadata(&dest)?;
        if meta["Wapititune Direct Index Key"]!=key||meta["Wapititune Direct Source SHA256"]!=source_hash{return Err("Derived index does not match source fingerprint; do not use".into())}
        cache_hit=true;
        mapped=meta["Wapititune Direct Mapped"].as_u64().unwrap_or(0) as usize;
    }else{
        let mut lib=import_experimental_bytes(&raw).map_err(DirectOpenError::InvalidStructure)?;
        mapped=crate::media_map::apply(&mut lib,&maps)?;
        lib["Wapititune Direct Index Key"]=json!(key);
        lib["Wapititune Direct Source SHA256"]=json!(source_hash);
        lib["Wapititune Direct ITL Source"]=json!(source.to_string_lossy());
        lib["Wapititune Direct Mapped"]=json!(mapped);
        lib["Wapititune Direct Rules"]=serde_json::to_value(rules).map_err(|e|e.to_string())?;
        lib["RockDock Library Name"]=json!(source.file_stem().unwrap_or_default().to_string_lossy());
        crate::catalog::build_catalog_cancellable(&lib,&dest,cancel)?;
        std::fs::set_permissions(&dest,std::fs::Permissions::from_mode(0o400)).map_err(|e|e.to_string())?;
    }
    // Already verified actual source bytes and SHA, not a cached flag.
    let library_pid=format!("{:016X}",u64::from_be_bytes(raw[52..60].try_into().unwrap()));
    let native_editable=crate::itl_constructor::is_native_editable_revision(&source,&source_hash,&library_pid);
    Ok(json!({"catalog":dest,"source":source,"sha256":source_hash,"cache_hit":cache_hit,"mapped":mapped,"read_only":true,"native_editable":native_editable,"version":header.version}))
}
/// Historical direct ITL, unmapped base only: use the existing stat-only location
/// analyzer. An original-source hash, eligible count and fresh preview token
/// must agree before any new disposable index is offered to the UI.
fn historical_mapping_context(index:&Path)->Result<(std::path::PathBuf,String),String>{
    use std::os::unix::fs::MetadataExt;
    let m=std::fs::symlink_metadata(index).map_err(|e|e.to_string())?;
    if !m.is_file()||m.file_type().is_symlink()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o222!=0{return Err("Historical mapping requires a private read-only derived ITL index".into())}
    let meta=crate::catalog::library_metadata(index)?;
    let source=std::path::PathBuf::from(meta["Wapititune Direct ITL Source"].as_str().ok_or("Not a direct ITL index")?);
    let sha=meta["Wapititune Direct Source SHA256"].as_str().ok_or("Missing source revision")?.to_owned();
    let pid=meta["Library Persistent ID"].as_str().ok_or("Missing library identity")?;
    if meta["Wapititune Direct Rules"].as_array().is_none_or(|a|!a.is_empty()){
        return Err("Reopen the historical ITL without any mapping before reviewing new rules".into())
    }
    if crate::itl_constructor::is_native_editable_revision(&source,&sha,pid){
        return Err("Historical migration review excludes editable native ITL copies".into())
    }
    use sha2::{Sha256,Digest};
    if format!("{:x}",Sha256::digest(bytes(&source)?))!=sha{return Err("ITL source changed; reopen before reviewing".into())}
    Ok((source,sha))
}
pub fn historical_mapping_preview(index:&Path,rules:&[crate::media_map::Rule],cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    let (_,sha)=historical_mapping_context(index)?;
    let mut report=crate::catalog::preview_location_mapping(index,rules,cancel,progress)?;
    let counts=report["counts"].as_object().ok_or("Missing review counts")?;
    // The ordinary direct index rule API maps *all* matching paths. Never
    // apply it when any matched entry could be absent/unsafe/wrong-size.
    // Unmatched legacy entries remain as their original URI.
    let incomplete=counts.iter().filter(|(k,_)|k.starts_with("mapped_")&&k.as_str()!="mapped_exists"||matches!(k.as_str(),"already_associated_size_mismatch"|"ambiguous_rule"|"target_collision")).map(|(_,v)|v.as_u64().unwrap_or(0)).sum::<u64>();
    let ready=report["eligible"].as_u64().unwrap_or(0)>0&&incomplete==0&&report["replacing_existing"].as_u64().unwrap_or(0)==0;
    report["can_apply"]=json!(ready);
    report["historical_review"]=json!(true);
    report["historical_blocked"]=json!(incomplete);
    report["historical_source_sha256"]=json!(sha);
    Ok(report)
}
pub fn historical_mapping_open(index:&Path,cache:&Path,rules:&[crate::media_map::Rule],token:&str,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    let (source,sha)=historical_mapping_context(index)?;
    let checked=historical_mapping_preview(index,rules,cancel,&mut progress)?;
    if checked["token"]!=token||checked["can_apply"]!=true||checked["historical_source_sha256"]!=sha{
        return Err("Historical association changed or includes unsafe/missing matches; review again or browse without mapping".into())
    }
    let result=direct_index(&source,cache,rules,cancel)?;
    let after=historical_mapping_preview(index,rules,cancel,progress)?;
    let associated=checked["eligible"].as_u64().unwrap_or(0)+checked["counts"]["already_associated"].as_u64().unwrap_or(0);
    if result["sha256"]!=sha||result["native_editable"]!=false||result["mapped"].as_u64()!=Some(associated)||after["token"]!=token||after["can_apply"]!=true{
        return Err("Source or target changed during review; unopened derived index, review again".into())
    }
    Ok(result)
}
pub fn direct_cache_home()->Result<std::path::PathBuf,String>{
    let home=std::env::var_os("HOME").map(std::path::PathBuf::from).ok_or("HOME not set")?;
    let base=std::env::var_os("XDG_CACHE_HOME").map(std::path::PathBuf::from).filter(|p|p.is_absolute()).unwrap_or_else(||home.join(".cache"));
    if !base.is_dir(){return Err("XDG cache directory not present; select a private cache directory".into())}
    Ok(base.join("wapititune-direct-itl-v1"))
}
pub(crate) fn import_experimental_bytes(raw:&[u8])->Result<Value,String>{
    let header = inspect_header(raw)?;
    if header.version != TESTED_HEADER_VERSION {
        return Err(format!(
            "Unverified ITL version {}. Only {} has a genuine header fixture; no import attempted.",
            header.version, TESTED_HEADER_VERSION
        ));
    }
    let lib = parse(raw)?;
    let mut tracks = Map::new();
    let mut warnings = Vec::new();
    let mut persistent = HashSet::new();
    for t in lib.tracks() {
        let id = t.id();
        let mut m = Map::new();
        m.insert("Track ID".into(), json!(id));
        let pid = t.persistent_id();
        if pid != 0 {
            let pid = format!("{pid:016X}");
            if !persistent.insert(pid.clone()) {
                warnings.push(format!(
                    "Duplicate track persistent ID {pid}; do not use to sync"
                ))
            }
            m.insert("Persistent ID".into(), json!(pid));
        } else {
            warnings.push(format!("Track {id}: persistent ID absent"))
        }
        for (k, v) in [
            ("Name", t.title()),
            ("Artist", t.artist()),
            ("Album", t.album()),
            ("Album Artist", t.album_artist()),
            ("Genre", t.genre()),
            ("Composer", t.composer()),
            ("Kind", t.kind()),
            ("Sort Name", t.sort_title()),
            ("Sort Artist", t.sort_artist()),
            ("Sort Album", t.sort_album()),
        ] {
            text_field(&mut m, k, v)
        }
        for (key, kind) in [
            ("Comments", itl_rs::DataFieldType::Comment),
            ("Grouping", itl_rs::DataFieldType::Grouping),
            ("Work", itl_rs::DataFieldType::WorkName),
            ("Sort Album Artist", itl_rs::DataFieldType::SortAlbumArtist),
            ("Sort Composer", itl_rs::DataFieldType::SortComposer),
            ("Series", itl_rs::DataFieldType::TvShowTitle),
            ("Episode", itl_rs::DataFieldType::EpisodeId),
            ("Description", itl_rs::DataFieldType::ShortDescription),
            ("Long Description", itl_rs::DataFieldType::FullDescription),
            ("Content Rating", itl_rs::DataFieldType::TvRating),
            ("Category", itl_rs::DataFieldType::Category),
        ] {
            text_field(
                &mut m,
                key,
                t.data_fields()
                    .iter()
                    .find(|f| f.known_type() == Some(kind))
                    .and_then(|f| f.as_str()),
            );
        }
        if let Some(p) = t.local_path() {
            m.insert("RockDock Original Location".into(), json!(p));
            m.insert("Location".into(), json!(file_uri(p)));
        }
        for (k, v) in [
            ("Track Number", t.track_number()),
            ("Track Count", t.track_count()),
            ("Year", t.year()),
            ("Disc Number", t.disc_number()),
            ("Disc Count", t.disc_count()),
            ("BPM", t.bpm()),
        ] {
            if let Some(v) = v {
                m.insert(k.into(), json!(v));
            }
        }
        m.insert("Size".into(), json!(t.size_bytes()));
        m.insert("Total Time".into(), json!(t.duration_ms()));
        m.insert("Play Count".into(), json!(t.play_count()));
        if t.rating() <= 100 {
            m.insert("Rating".into(), json!(t.rating()));
        } else {
            warnings.push(format!("Track {id}: unexpected rating"));
        }
        // The genuine silent video XML omits zero bit/sample rates; an
        // otherwise matching movie with a silent audio stream reports its
        // nonzero audio bitrate. Numeric season/order are gated to the exact
        // observed MIME-like Kind and the already validated header version.
        let observed_video=t.kind()==Some("MPEG-4 video file");
        let observed_pdf=t.kind()==Some("PDF document");
        if !(observed_video||observed_pdf)||t.bit_rate()!=0{m.insert("Bit Rate".into(), json!(t.bit_rate()));}
        if !(observed_video||observed_pdf)||t.sample_rate()!=0{m.insert("Sample Rate".into(), json!(t.sample_rate()));}
        if observed_video{
            if let Some(n)=t.video_season_1210(){m.insert("Season".into(),json!(n));}
            if let Some(n)=t.video_episode_order_1210(){m.insert("Episode Order".into(),json!(n));}
            if let Some((w,h))=t.video_dimensions_1210(){m.insert("Video Width".into(),json!(w));m.insert("Video Height".into(),json!(h));}
        }
        if t.date_added_raw() != 0 {
            if let Some(v) = date(t.date_added_unix()) {
                m.insert("Date Added".into(), json!({"$type":"date","value":v}));
            }
        }
        if tracks.insert(id.to_string(), Value::Object(m)).is_some() {
            return Err(format!("Duplicate ITL Track ID {id}; import halted"));
        }
    }
    let mut playlists = Vec::new();
    let mut pids = HashSet::new();
    // Only classify the exact complete 14-list system prefix observed in
    // both real references. Unknown layouts retain all lists visibly.
    let system_template = [
        "####!####",
        "Downloaded",
        "Music",
        "Music Videos",
        "TV & Movies",
        "Rentals",
        "Downloaded",
        "Movies",
        "Home Videos",
        "Downloaded",
        "TV Shows",
        "Podcasts",
        "Audiobooks",
        "Genius",
    ];
    let observed_system_prefix = lib.playlists().len() >= system_template.len()
        && lib
            .playlists()
            .iter()
            .zip(system_template)
            .all(|(p, n)| p.title() == Some(n));
    for (ordinal, p) in lib.playlists().iter().enumerate() {
        let mut m = Map::new();
        text_field(&mut m, "Name", p.title());
        // Confirmed against the genuine iTunes 12.10.11 XML reference.
        // Preserve the original system sentinel, but display the XML name.
        if p.title() == Some("####!####") {
            m.insert(
                "RockDock ITL Original Playlist Name".into(),
                json!("####!####"),
            );
            m.insert("Name".into(), json!("Library"));
            m.insert("Master".into(), json!(true));
            m.insert("Visible".into(), json!(false));
        }
        let pid = p.persistent_id();
        m.insert("RockDock ITL Playlist Ordinal".into(), json!(ordinal));
        if observed_system_prefix && ordinal < system_template.len() {
            m.insert("RockDock ITL System Candidate".into(), json!(true));
        }
        if pid != 0 {
            let pid = format!("{pid:016X}");
            if !pids.insert(pid.clone()) {
                warnings.push(format!("Duplicate playlist persistent ID {pid}"));
            }
            m.insert("Playlist Persistent ID".into(), json!(pid));
        }
        if let Some(parent) = p.parent_persistent_id() {
            m.insert(
                "Parent Persistent ID".into(),
                json!(format!("{parent:016X}")),
            );
        }
        // Exact envelope version was checked before parsing. Genuine
        // 12.10.11.2 folders use the mirror flag rather than the primary.
        if p.is_folder_v1210() {
            m.insert("Folder".into(), json!(true));
        }
        if let Some(info) = p.smart_info() {
            m.insert(
                "Smart Info".into(),
                json!({"$type":"data","base64":base64(info)}),
            );
        }
        if let Some(criteria) = p.smart_criteria() {
            m.insert(
                "Smart Criteria".into(),
                json!({"$type":"data","base64":base64(criteria)}),
            );
        }
        let items: Vec<_> = p
            .track_ids()
            .into_iter()
            .map(|id| {
                if !tracks.contains_key(&id.to_string()) {
                    warnings.push(format!(
                        "Playlist ordinal {ordinal}: unresolved Track ID {id}"
                    ));
                }
                json!({"Track ID":id})
            })
            .collect();
        m.insert("Playlist Items".into(), json!(items));
        playlists.push(Value::Object(m));
    }
    if observed_system_prefix {crate::media_categories::annotate_itl_system_membership(&mut tracks,&playlists);}
    Ok(
        json!({"Library Persistent ID":format!("{:016X}",lib.library_persistent_id()),
        "Application Version":lib.version(),"Tracks":tracks,"Playlists":playlists,
        "RockDock Import Format":"Experimental ITL read-only projection",
        "RockDock ITL Warnings":warnings,"RockDock ITL Metadata Fidelity Verified":false}),
    )
}

fn valid_pid(v:&Value)->Option<String>{
    let pid=v.as_str()?;
    (pid.len()==16&&pid.bytes().all(|b|b.is_ascii_hexdigit())&&pid.bytes().any(|b|b!=b'0')).then(||pid.to_ascii_uppercase())
}
fn tracks_by_id(value:&Value)->Result<std::collections::BTreeMap<u64,&Value>,String>{
    let mut out=std::collections::BTreeMap::new();
    for track in value["Tracks"].as_object().ok_or("Missing track dictionary")?.values(){
        let id=track["Track ID"].as_u64().ok_or("Invalid track ID")?;
        if out.insert(id,track).is_some(){return Err("Duplicate track ID".into())}
    }
    Ok(out)
}
fn pid_stats<'a>(values:impl Iterator<Item=&'a Value>,field:&str)->(usize,usize){
    let mut seen=HashSet::new();let(mut invalid,mut duplicate)=(0,0);
    for v in values{if let Some(pid)=valid_pid(&v[field]){if !seen.insert(pid){duplicate+=1}}else{invalid+=1}}
    (invalid,duplicate)
}
fn same_track_field(key:&str,a:&Value,b:&Value)->bool{
    match key{
        "Rating"|"Play Count"|"Skip Count"=> {
            let a=if a.is_null(){Some(0)}else{a.as_u64()};let b=if b.is_null(){Some(0)}else{b.as_u64()};
            a.is_some()&&a==b
        }
        "Compilation"=>{
            let a=if a.is_null(){Some(false)}else{a.as_bool()};let b=if b.is_null(){Some(false)}else{b.as_bool()};
            a.is_some()&&a==b
        },
        "Location"=>match(a.as_str(),b.as_str()){
            (Some(a),Some(b))=>crate::media_map::equivalent_source_paths(a,b),
            (None,None)=>a.is_null()&&b.is_null(),
            _=>false
        },
        _=>a==b,
    }
}
fn date_utc_seconds(v:&Value)->Option<i64>{
    if v["$type"]!="date"{return None}
    let s=v["value"].as_str()?;let b=s.as_bytes();
    if b.len()!=20||b[4]!=b'-'||b[7]!=b'-'||b[10]!=b'T'||b[13]!=b':'||b[16]!=b':'||b[19]!=b'Z'{return None}
    let n=|a:usize,z:usize|s.get(a..z)?.parse::<i64>().ok();
    let year=n(0,4)?;let month=n(5,7)?;let day=n(8,10)?;let h=n(11,13)?;let m=n(14,16)?;let second=n(17,19)?;
    if year<1||!(1..=12).contains(&month)||!(0..24).contains(&h)||!(0..60).contains(&m)||!(0..60).contains(&second){return None}
    let leap=year%4==0&&(year%100!=0||year%400==0);
    let month_days=[31,if leap{29}else{28},31,30,31,30,31,31,30,31,30,31];
    if day<1||day>month_days[(month-1) as usize]{return None}
    let y=year-1;
    let days=365*y+y/4-y/100+y/400+month_days[..(month-1) as usize].iter().sum::<i64>()+day-1;
    Some(days*86400+h*3600+m*60+second)
}
fn member_ids(p:&Value)->Result<Vec<u64>,String>{
    match p.get("Playlist Items"){
        None=>Ok(vec![]),
        Some(v)=>v.as_array().ok_or("Invalid playlist members")?.iter().map(|m|m["Track ID"].as_u64().ok_or("Invalid playlist track ID".into())).collect(),
    }
}
/// Bounded summary-only consistency checks, no track titles, raw paths or
/// persistent IDs are emitted. This never certifies physical synchronization.
pub fn compare_library_values(itl:&Value,xml:&Value)->Result<Value,String>{
    use std::collections::{BTreeMap,BTreeSet};
    let fields=["Name","Artist","Album","Album Artist","Composer","Genre","Year","Track Number","Track Count","Disc Number","Disc Count","Total Time","Size","Bit Rate","Sample Rate","Rating","Play Count","Skip Count","Date Added","Play Date UTC","Comments","Grouping","BPM","Compilation","Sort Name","Sort Artist","Sort Album","Sort Album Artist","Sort Composer","Work","Location"];
    let a=tracks_by_id(itl)?;let b=tracks_by_id(xml)?;
    let (ai,ad)=pid_stats(a.values().copied(),"Persistent ID");let(bi,bd)=pid_stats(b.values().copied(),"Persistent ID");
    let library_pid_match=valid_pid(&itl["Library Persistent ID"]).is_some_and(|x|Some(x)==valid_pid(&xml["Library Persistent ID"]));
    let mut shared=0usize;let mut track_pid_mismatch=0usize;
    let mut stats=BTreeMap::<&str,[usize;3]>::new();
    let mut date_added_offsets=BTreeMap::<String,usize>::new();
    for k in fields{stats.insert(k,[0,0,0]);}
    for (id,x) in &b{
        if let Some(y)=a.get(id){
            shared+=1;if !valid_pid(&x["Persistent ID"]).is_some_and(|p|Some(p)==valid_pid(&y["Persistent ID"])){track_pid_mismatch+=1}
            for k in fields{
                let slot=stats.get_mut(k).unwrap();
                if x[k].is_null()&&y[k].is_null(){slot[2]+=1}
                else if same_track_field(k,&x[k],&y[k]){slot[0]+=1}else{slot[1]+=1}
                if k=="Date Added"{
                    if let (Some(t),Some(u))=(date_utc_seconds(&y[k]),date_utc_seconds(&x[k])){
                        *date_added_offsets.entry((t-u).to_string()).or_default()+=1;
                    }
                }
            }
        }
    }
    let metadata_fields=stats.iter().map(|(k,v)|(*k,json!({"matched":v[0],"mismatched":v[1],"both_absent":v[2]}))).collect::<BTreeMap<_,_>>();
    let supported=fields.into_iter().chain(["Track ID","Persistent ID"]).collect::<BTreeSet<_>>();
    let unassessed=b.values().filter_map(|v|v.as_object()).flat_map(|m|m.keys().map(String::as_str)).filter(|k|!supported.contains(k)).collect::<BTreeSet<_>>();
    let ap=itl["Playlists"].as_array().ok_or("Missing ITL playlists")?;
    let bp=xml["Playlists"].as_array().ok_or("Missing XML playlists")?;
    let (api,apd)=pid_stats(ap.iter(),"Playlist Persistent ID");let(bpi,bpd)=pid_stats(bp.iter(),"Playlist Persistent ID");
    let mut apid=BTreeMap::<String,Vec<&Value>>::new();let mut bpid=BTreeMap::<String,Vec<&Value>>::new();
    for p in ap{if let Some(pid)=valid_pid(&p["Playlist Persistent ID"]){apid.entry(pid).or_default().push(p)}}
    for p in bp{if let Some(pid)=valid_pid(&p["Playlist Persistent ID"]){bpid.entry(pid).or_default().push(p)}}
    let parent_issues=|rows:&[Value],pids:&BTreeMap<String,Vec<&Value>>|->usize{
        rows.iter().filter(|p|!p["Parent Persistent ID"].is_null()&&!valid_pid(&p["Parent Persistent ID"]).is_some_and(|pid|pids.get(&pid).is_some_and(|r|r.len()==1&&r[0]["Folder"]==true))).count()
    };
    let itl_parent_issues=parent_issues(ap,&apid);let xml_parent_issues=parent_issues(bp,&bpid);
    let(mut matched_playlists,mut missing_xml_playlists,mut name_mismatch,mut hierarchy_mismatch,mut membership_mismatch,mut smart_mismatch)=(0,0,0,0,0,0);
    let mut unresolved_itl=0usize;let mut unresolved_xml=0usize;
    for p in ap{unresolved_itl+=member_ids(p)?.iter().filter(|id|!a.contains_key(id)).count()}
    for p in bp{unresolved_xml+=member_ids(p)?.iter().filter(|id|!b.contains_key(id)).count()}
    for (pid,x) in &bpid{
        if x.len()!=1{continue}
        let Some(y)=apid.get(pid).filter(|v|v.len()==1)else{missing_xml_playlists+=1;continue};
        let (x,y)=(x[0],y[0]);matched_playlists+=1;
        if x["Name"]!=y["Name"]{name_mismatch+=1}
        if valid_pid(&x["Parent Persistent ID"])!=valid_pid(&y["Parent Persistent ID"])||x["Folder"].as_bool().unwrap_or(false)!=y["Folder"].as_bool().unwrap_or(false){hierarchy_mismatch+=1}
        if member_ids(x)?!=member_ids(y)?{membership_mismatch+=1}
        if x["Smart Info"]!=y["Smart Info"]||x["Smart Criteria"]!=y["Smart Criteria"]{smart_mismatch+=1}
    }
    let(mut system_extra,mut ordinary_extra)=(0,0);
    for (pid,rows) in &apid{
        if !bpid.contains_key(pid){for p in rows{if p["RockDock ITL System Candidate"]==true||p["Master"]==true||p["Distinguished Kind"].as_u64().is_some_and(|n|n>0){system_extra+=1}else{ordinary_extra+=1}}}
    }
    let identity_candidate=library_pid_match&&!a.is_empty()&&shared==a.len()&&shared==b.len()&&track_pid_mismatch==0&&ai+ad+bi+bd==0;
    let playlists_candidate=api+apd+bpi+bpd+missing_xml_playlists+ordinary_extra+hierarchy_mismatch+membership_mismatch+unresolved_itl+unresolved_xml+itl_parent_issues+xml_parent_issues==0;
    Ok(json!({"comparison_only":true,"physical_device_compatibility_verified":false,"sync_authorized":false,
        "track_identity_candidate":identity_candidate,"playlist_identity_order_candidate":playlists_candidate,
        "library_pid_match":library_pid_match,"tracks":{"itl":a.len(),"xml":b.len(),"shared_track_ids":shared,
        "only_itl":a.len()-shared,"only_xml":b.len()-shared,"pid_mismatch":track_pid_mismatch,"invalid_itl_pid":ai,"duplicate_itl_pid":ad,"invalid_xml_pid":bi,"duplicate_xml_pid":bd},
        "metadata_fields":metadata_fields,"unassessed_xml_field_names":unassessed,
        "date_added_itl_minus_xml_seconds":date_added_offsets,
        "playlists":{"itl":ap.len(),"xml":bp.len(),"matched_by_pid":matched_playlists,"xml_missing_in_itl":missing_xml_playlists,
        "extra_itl_system":system_extra,"extra_itl_ordinary":ordinary_extra,"name_mismatch":name_mismatch,"hierarchy_mismatch":hierarchy_mismatch,
        "membership_order_mismatch":membership_mismatch,"smart_rule_mismatch":smart_mismatch,"itl_parent_issues":itl_parent_issues,"xml_parent_issues":xml_parent_issues,"invalid_itl_pid":api,"duplicate_itl_pid":apd,"invalid_xml_pid":bpi,"duplicate_xml_pid":bpd,
        "unresolved_itl_members":unresolved_itl,"unresolved_xml_members":unresolved_xml},
        "limitations":["Only listed fields compared; absent fields are not evidence of fidelity","Counters missing in XML are treated as zero","Date Added offset is diagnostic only; do not infer a historical time zone or DST from a single offset","Matching identities do not establish device protocol compatibility or permit sync"]}))
}
pub fn compare_copies(itl:&Path,xml:&Path)->Result<Value,String>{
    use std::os::unix::{fs::{OpenOptionsExt,MetadataExt},io::AsRawFd};
    use sha2::{Digest,Sha256};
    let raw=bytes(itl)?;
    let source_hash=format!("{:x}",Sha256::digest(&raw));
    let a=import_experimental_bytes(&raw)?;drop(raw);
    let f=std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(xml).map_err(|e|e.to_string())?;
    let before=f.metadata().map_err(|e|e.to_string())?;
    if !before.is_file()||before.len()>256*1024*1024{return Err("XML copy must be a bounded regular file".into())}
    let pinned=std::path::PathBuf::from(format!("/proc/self/fd/{}",f.as_raw_fd()));
    let b=crate::import_xml(&pinned)?;
    use std::io::{Seek,SeekFrom};
    let mut reader=&f;reader.seek(SeekFrom::Start(0)).map_err(|e|e.to_string())?;
    let mut hasher=Sha256::new();let mut remaining=before.len();let mut buffer=[0u8;65536];
    while remaining>0{
        let n=reader.read(&mut buffer[..remaining.min(65536) as usize]).map_err(|e|e.to_string())?;
        if n==0{return Err("XML copy shortened while hashing".into())}
        hasher.update(&buffer[..n]);remaining-=n as u64;
    }
    let after=f.metadata().map_err(|e|e.to_string())?;
    if (before.dev(),before.ino(),before.len(),before.mtime(),before.mtime_nsec(),before.ctime(),before.ctime_nsec())!=(after.dev(),after.ino(),after.len(),after.mtime(),after.mtime_nsec(),after.ctime(),after.ctime_nsec()){return Err("XML copy changed while reading".into())}
    let mut report=compare_library_values(&a,&b)?;
    report["itl_copy_sha256"]=json!(source_hash);
    report["xml_copy_sha256"]=json!(format!("{:x}",hasher.finalize()));
    Ok(report)
}
