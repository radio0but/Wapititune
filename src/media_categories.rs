// SPDX-License-Identifier: AGPL-3.0-only
//! A read-only media projection, not a new ITL record writer. Original track
//! IDs, paths, Kind and XML fields remain untouched. Inferred categories are
//! intentionally distinct from explicit category evidence.
use serde_json::{Value,json};
use std::collections::{HashMap,HashSet};

pub const CATEGORIES: &[&str] = &["movies","tv","music-videos","videos","audiobooks","books","podcasts"];
/// Music is a valid explicit browser filter, but not an inferred native
/// nonmusic system-list marker. Keep the inference whitelist untouched.
pub fn is_view_category(kind:&str)->bool{kind=="music"||CATEGORIES.contains(&kind)}
const ITL_CATEGORY_KEY: &str = "RockDock ITL Inferred Category";

/// An exact iTunes system prefix has already been established by the caller.
/// Do not use user-created lists merely named "Music", "Movies", etc.
/// Ambiguous membership is never used to classify a row.
pub fn annotate_itl_system_membership(tracks:&mut serde_json::Map<String,Value>,playlists:&[Value]){
    let mut memberships:HashMap<u64,HashSet<&str>>=HashMap::new();
    for (ordinal, category) in [(3,"music-videos"),(7,"movies"),(8,"videos"),(10,"tv"),(11,"podcasts"),(12,"audiobooks")] {
        let Some(p)=playlists.get(ordinal) else {return};
        if p["RockDock ITL System Candidate"]!=true{return}
        if let Some(items)=p["Playlist Items"].as_array(){
            for i in items{
                if let Some(id)=i["Track ID"].as_u64(){memberships.entry(id).or_default().insert(category);}
            }
        }
    }
    for (id,cats) in memberships {
        if cats.len()!=1 {continue}
        let Some(category)=cats.iter().next() else {continue};
        if let Some(row)=tracks.get_mut(&id.to_string()).and_then(Value::as_object_mut){
            row.insert(ITL_CATEGORY_KEY.into(),json!(category));
        }
    }
}

const FLAG_RULES:&[(&str,&str)]=&[
    ("Audiobook","audiobooks"),("Book","books"),("Podcast","podcasts"),
    ("Music Video","music-videos"),("TV Show","tv"),("Movie","movies"),
    ("Video","videos"),("Has Video","videos"),
];
const KIND_RULES:&[(&str,&str)]=&[
    ("audiobook","audiobooks"),("audiolivre","audiobooks"),("livre audio","audiobooks"),
    ("ebook","books"),("epub","books"),("pdf","books"),
    ("podcast","podcasts"),("music video","music-videos"),("tv show","tv"),
    ("movie","movies"),("video","videos"),("vidéo","videos"),
];
const EXT_RULES:&[(&str,&str)]=&[
    ("m4b","audiobooks"),("aa","audiobooks"),("aax","audiobooks"),
    ("epub","books"),("pdf","books"),("ibooks","books"),
    ("m4v","videos"),("mov","videos"),("mkv","videos"),("avi","videos"),
    ("webm","videos"),("mpg","videos"),("mpeg","videos"),("wmv","videos"),
    ("ogv","videos"),("mp4","videos"),
];
/// Explicit XML booleans take priority; a proven system membership takes
/// priority over descriptive Kind and suffix. The generic .mp4 suffix is
/// ambiguous: classify as video only when a Kind also indicates video.
pub fn category(raw:&Value)->(&'static str,&'static str){
    // Distinct specific flags take priority over generic Video.
    for &(key,cat) in FLAG_RULES.iter().filter(|(k,_)|*k!="Video"&&*k!="Has Video"){
        if raw[key]==true {return (cat,"xml-flag")}
    }
    if let Some(c)=raw[ITL_CATEGORY_KEY].as_str().and_then(|s|CATEGORIES.iter().copied().find(|v|*v==s)){return (c,"itl-system-list")}
    if raw["Video"]==true||raw["Has Video"]==true{return ("videos","xml-flag")}
    let kind=raw["Kind"].as_str().unwrap_or("").to_lowercase();
    for &(needle,cat) in KIND_RULES{if kind.contains(needle){return (cat,"kind")}}
    let location=raw["Location"].as_str().or(raw["RockDock Original Location"].as_str()).unwrap_or("").to_ascii_lowercase();
    for &(ext,cat) in EXT_RULES{
        if ext!="mp4" && location.ends_with(&format!(".{ext}")){return (cat,"file-suffix")}
    }
    ("music","default")
}

/// Same predicates as category(), for pagination/shuffle without loading all
/// rows. This SQL contains only fixed literals and the tracks alias; callers
/// bind the requested category as a parameter. No user-supplied SQL.
pub fn sql_expression()->String{
    let col=|key:&str|format!(r#"json_extract(t.raw,'$."{key}"')"#);
    let mut expression=String::from("CASE");
    use std::fmt::Write;
    for &(key,cat) in FLAG_RULES.iter().filter(|(k,_)|*k!="Video"&&*k!="Has Video"){
        // SQLite's JSON extraction returns 1 for true AND numeric one;
        // require the original JSON type so Rust and SQL agree.
        write!(expression,r#" WHEN json_type(t.raw,'$."{key}"')='true' THEN '{cat}'"#).unwrap();
    }
    write!(expression," WHEN {} IN ({}) THEN {}",col(ITL_CATEGORY_KEY),CATEGORIES.iter().map(|c|format!("'{c}'")).collect::<Vec<_>>().join(","),col(ITL_CATEGORY_KEY)).unwrap();
    expression.push_str(r#" WHEN json_type(t.raw,'$."Video"')='true' OR json_type(t.raw,'$."Has Video"')='true' THEN 'videos'"#);
    for &(needle,cat) in KIND_RULES{
        write!(expression," WHEN instr(lower(replace(COALESCE({},''),'É','é')),'{needle}')>0 THEN '{cat}'",col("Kind")).unwrap();
    }
    for &(ext,cat) in EXT_RULES{
        if ext!="mp4"{write!(expression," WHEN lower(COALESCE({}, {},'')) LIKE '%.{ext}' THEN '{cat}'",col("Location"),col("RockDock Original Location")).unwrap();}
    }
    expression.push_str(" ELSE 'music' END");
    expression
}

/// Refuse opening files with indication of protection; no attempt to inspect
/// or circumvent DRM. Suffix is a hint, not proof of unprotected content.
pub fn protected(raw:&Value)->bool{
    let kind=raw["Kind"].as_str().unwrap_or("").to_lowercase();
    let loc=raw["Location"].as_str().unwrap_or("").to_ascii_lowercase();
    raw["Protected"]==true || kind.contains("protected") || kind.contains("protégé") ||
      [".m4p",".aax",".aa",".ibooks"].iter().any(|e|loc.ends_with(e))
}

/// Check the standard document signature before asking the desktop to open a
/// selected local book. For EPUB the first stored ZIP entry must be the
/// required mimetype file (not just any renamed archive).
pub fn validate_book_signature(path:&std::path::Path)->Result<(),String>{
    use std::{io::Read,os::unix::fs::OpenOptionsExt};
    let mut file=std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|e|e.to_string())?;
    if !file.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Regular document file required".into())}
    if path.extension().is_some_and(|e|e.eq_ignore_ascii_case("pdf")){
        let mut header=[0;5];
        file.read_exact(&mut header).map_err(|e|e.to_string())?;
        if &header==b"%PDF-"{return Ok(())}
    }else if path.extension().is_some_and(|e|e.eq_ignore_ascii_case("epub")){
        let mut header=[0;30];
        file.read_exact(&mut header).map_err(|e|e.to_string())?;
        let u16le=|o:usize|u16::from_le_bytes([header[o],header[o+1]]);
        let u32le=|o:usize|u32::from_le_bytes(header[o..o+4].try_into().unwrap());
        if &header[..4]==b"PK\x03\x04" && u16le(6)&9==0 && u16le(8)==0 && u16le(26)==8 && u16le(28)==0
            && u32le(18)==20 && u32le(22)==20 {
            let mut contents=[0;28];
            file.read_exact(&mut contents).map_err(|e|e.to_string())?;
            if &contents==b"mimetypeapplication/epub+zip"{return Ok(())}
        }
    }
    Err("File signature does not match a supported document".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_and_inferred_evidence(){
        assert_eq!(category(&json!({"TV Show":true,"Video":true,"Location":"file:///x.m4v"})),("tv","xml-flag"));
        assert_eq!(category(&json!({"Location":"file:///x.M4B"})),("audiobooks","file-suffix"));
        assert_eq!(category(&json!({"Kind":"MPEG-4 audio file","Location":"file:///x.mp4"})).0,"music");
        assert_eq!(category(&json!({"Location":"file:///x.pdf"})).0,"books");
        assert_eq!(category(&json!({"Kind":"QuickTime video file","Location":"file:///x.mp4"})).0,"videos");
        assert!(protected(&json!({"Protected":true})));
        assert!(protected(&json!({"Location":"file:///x.aax"})));
        assert!(!protected(&json!({"Location":"file:///x.ogg"})));
    }
    #[test]
    fn only_known_system_lists_and_not_ambiguous(){
        let mut tracks=json!({"1":{"Track ID":1},"2":{"Track ID":2},"3":{"Track ID":3}}).as_object().unwrap().clone();
        let mut lists=vec![json!({"RockDock ITL System Candidate":true,"Playlist Items":[]});14];
        lists[7]["Playlist Items"]=json!([{"Track ID":1},{"Track ID":2}]);
        lists[10]["Playlist Items"]=json!([{"Track ID":2}]);
        lists[12]["Playlist Items"]=json!([{"Track ID":3}]);
        annotate_itl_system_membership(&mut tracks,&lists);
        assert_eq!(category(&tracks["1"]),("movies","itl-system-list"));
        assert_eq!(category(&tracks["2"]).0,"music");
        assert_eq!(category(&tracks["3"]).0,"audiobooks");
    }
}
