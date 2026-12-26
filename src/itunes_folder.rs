// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only structural preview. Directory recognition is not binary format
//! acceptance or permission to change an existing iTunes library.
use serde_json::{json,Value};
use std::{path::{Path,PathBuf},fs,os::unix::fs::{OpenOptionsExt,MetadataExt},os::fd::AsRawFd};
const MAX_ENTRIES:usize=4096;
fn kind(meta:&fs::Metadata)->&'static str{
    if meta.file_type().is_symlink(){"symlink"}else if meta.is_dir(){"directory"}else if meta.is_file(){"file"}else{"other"}
}
fn role(name:&str)->Option<&'static str>{
    match name.to_ascii_lowercase().as_str(){
        "itunes library.itl"|"itunes library"|"wapititune library.itl"=>Some("library-itl"),
        "itunes music library.xml"|"itunes library.xml"|"wapititune library.xml"=>Some("library-xml"),
        "itunes media"|"itunes music"|"wapititune media"=>Some("media"),
        "album artwork"=>Some("artwork"),
        "previous itunes libraries"|"previous wapititune libraries"=>Some("previous-libraries"),
        "itunes library extras.itdb"=>Some("extras"),
        "itunes library genius.itdb"=>Some("genius"),
        ".itunes preferences.plist"|"itunes preferences.plist"=>Some("preferences"),
        "itunes library.itl.tmp"|"sentinel"=>Some("temporary-or-state"),
        _=>None
    }
}
fn media_role(name:&str)->&'static str{
    match name.to_ascii_lowercase().as_str(){
        "music"=>"music", "movies"=>"movies", "tv shows"=>"tv-shows",
        "podcasts"=>"podcasts","audiobooks"=>"audiobooks","books"=>"books",
        "tones"|"ringtones"=>"tones","downloads"=>"downloads",
        "automatically add to itunes"|"automatically add to music"=>"automatic-add",
        ".itunes preferences.plist"=>"preferences",
        _=>"legacy-or-unclassified"
    }
}
fn open_directory(path:&Path,expected:&fs::Metadata)->Result<fs::File,String>{
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_DIRECTORY|libc::O_NONBLOCK)
        .open(path).map_err(|e|e.to_string())?;
    let actual=f.metadata().map_err(|e|e.to_string())?;
    if actual.dev()!=expected.dev()||actual.ino()!=expected.ino(){return Err("Directory changed while inspecting".into())}
    Ok(f)
}
fn fd_dir(f:&fs::File)->PathBuf{PathBuf::from(format!("/proc/self/fd/{}",f.as_raw_fd()))}
fn entries(root:&Path)->Result<Vec<fs::DirEntry>,String>{
    let mut out=Vec::new();
    for item in fs::read_dir(root).map_err(|e|e.to_string())?{
        if out.len()>=MAX_ENTRIES{return Err("Folder inspection limit exceeded; select the library directory itself".into())}
        out.push(item.map_err(|e|e.to_string())?);
    }
    out.sort_by_key(|v|v.file_name());
    Ok(out)
}
pub fn inspect(root:&Path)->Result<Value,String>{
    let r=fs::symlink_metadata(root).map_err(|e|e.to_string())?;
    if !r.is_dir()||r.file_type().is_symlink(){return Err("Select a real existing library directory, not a symlink".into())}
    let root=root.canonicalize().map_err(|e|e.to_string())?;
    let root_fd=open_directory(&root,&r)?;
    let mut known=vec![];let mut unknown=vec![];let mut candidates=vec![];let mut warnings=vec![];
    for e in entries(&fd_dir(&root_fd))?{
        let p=e.path();
        let n=e.file_name().to_string_lossy().into_owned();
        let m=fs::symlink_metadata(&p).map_err(|e|format!("{n}: {e}"))?;
        let k=kind(&m);
        let Some(role)=role(&n) else {unknown.push(json!({"name":n,"kind":k}));continue};
        if k=="symlink"{warnings.push(format!("Linked {role} not traversed; explicitly select resolved path if needed"))}
        if role=="library-itl"&&k=="file"{candidates.push(n.clone())}
        let mut info=json!({"name":n,"role":role,"kind":k,"bytes":if k=="file"{Some(m.len())}else{None}});
        // Only enumerate the immediate subdirectories of well-known media/cache
        // containers. Never visit artist/album children or open media/artwork.
        if k=="directory" && matches!(role,"media"|"artwork"|"previous-libraries"){
            match open_directory(&p,&m).and_then(|fd|entries(&fd_dir(&fd)).map(|list|(fd,list))){
                Ok((_fd,list))=>{
                    let mut children=vec![];
                    for child in list{
                        let name=child.file_name().to_string_lossy().into_owned();
                        let cm=fs::symlink_metadata(child.path()).map_err(|e|e.to_string())?;
                        let class=match role{
                            "media"=>media_role(&name),
                            "previous-libraries" if name.to_ascii_lowercase().ends_with(".itl")=>"previous-snapshot",
                            "artwork"=>"artwork-cache-entry",
                            _=>"unclassified"
                        };
                        children.push(json!({"name":name,"kind":kind(&cm),"role":class}));
                    }
                    info["children"]=json!(children);
                },
                Err(e)=>warnings.push(format!("{role}: {e}")),
            }
        }
        known.push(info);
    }
    let chosen=if candidates.len()==1{Some(candidates[0].clone())}else{None};
    if candidates.len()>1{warnings.push("Multiple iTunes library files; explicitly choose one; no automatic selection".into())}
    Ok(json!({"folder":root.to_string_lossy(),"read_only":true,"recognized":known,"unknown_preserved":unknown,
              "itl_candidates":candidates,"single_itl_candidate":chosen,"warnings":warnings,
              "note":"Structural recognition only; ITL/playlist format, external media paths and native device compatibility require separate validation. No library/media file contents read and nothing moved."}))
}
/// XDG user-dirs values are data, not shell programs. Expand only a leading
/// HOME token and refuse shell expressions/relative paths.
pub fn parse_xdg_music(config:&str,home:&Path)->Option<PathBuf>{
    let line=config.lines().find_map(|s|s.trim().strip_prefix("XDG_MUSIC_DIR="))?;
    let raw=line.strip_prefix('"')?.strip_suffix('"')?;
    if raw.contains(['\0','\n','\r','`',';']){return None}
    let p=if let Some(suffix)=raw.strip_prefix("$HOME/"){
        if suffix.contains(['$','\\']){return None}
        home.join(suffix)
    }else{
        if raw.contains(['$','\\']){return None}
        PathBuf::from(raw)
    };
    if !p.is_absolute()||p==home||p.components().any(|c|matches!(c,std::path::Component::ParentDir)){return None}
    Some(p)
}
pub fn proposed_default(home:&Path,xdg:Option<&str>)->Result<PathBuf,String>{
    if !home.is_absolute(){return Err("Absolute home path required".into())}
    Ok(xdg.and_then(|s|parse_xdg_music(s,home)).unwrap_or_else(||home.join("Music")).join("Wapititune"))
}
/// Resolve the user-localized default path without creating it.
pub fn default_itl_path()->Result<PathBuf,String>{
    let home=PathBuf::from(std::env::var_os("HOME").ok_or("HOME is not set")?);
    let config=std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p|p.is_absolute()).unwrap_or_else(||home.join(".config"));
    let settings=fs::read_to_string(config.join("user-dirs.dirs")).ok();
    Ok(proposed_default(&home,settings.as_deref())?.join("Wapititune Library.itl"))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn recognizes_real_hierarchy_without_follow_or_write(){
        let r=std::env::temp_dir().join(format!("wapititune-folder-{}",std::process::id()));
        fs::create_dir(&r).unwrap();
        fs::create_dir_all(r.join("iTunes Media/Music/Artist/Album")).unwrap();
        fs::create_dir_all(r.join("Album Artwork/Cache")).unwrap();
        fs::create_dir(r.join("Previous iTunes Libraries")).unwrap();
        fs::write(r.join("iTunes Library.itl"),b"synthetic metadata only").unwrap();
        fs::write(r.join("iTunes Music Library.xml"),b"synthetic").unwrap();
        fs::write(r.join("Previous iTunes Libraries/iTunes Library 2008.itl"),b"old").unwrap();
        fs::write(r.join("iTunes Library Extras.itdb"),b"extras").unwrap();
        fs::write(r.join("unrecognized.dat"),b"preserve").unwrap();
        std::os::unix::fs::symlink("/nonexistent",r.join("iTunes Music")).unwrap();
        let before=fs::read(r.join("iTunes Library.itl")).unwrap();
        let report=inspect(&r).unwrap();
        assert_eq!(report["single_itl_candidate"],"iTunes Library.itl");
        assert_eq!(report["recognized"].as_array().unwrap().len(),7);
        assert_eq!(report["unknown_preserved"][0]["name"],"unrecognized.dat");
        let raw=report.to_string();assert!(raw.contains("previous-snapshot"));assert!(raw.contains("symlink"));
        assert!(!raw.contains("Artist"));assert!(!raw.contains("Album/"));
        assert_eq!(fs::read(r.join("iTunes Library.itl")).unwrap(),before);
        fs::write(r.join("iTunes Library"),b"ambiguous").unwrap();
        assert!(inspect(&r).unwrap()["single_itl_candidate"].is_null());
        fs::remove_dir_all(r).unwrap();
    }
    #[test]fn localized_default_no_shell_no_creation(){
        let h=Path::new("/home/example");
        assert_eq!(proposed_default(h,Some("XDG_MUSIC_DIR=\"$HOME/Musique\"")).unwrap(),h.join("Musique/Wapititune"));
        assert_eq!(proposed_default(h,Some("XDG_MUSIC_DIR=\"$(touch bad)\"")).unwrap(),h.join("Music/Wapititune"));
        assert_eq!(parse_xdg_music("XDG_MUSIC_DIR=\"/mnt/archive/Musique\"",h),Some("/mnt/archive/Musique".into()));
        assert_eq!(parse_xdg_music("XDG_MUSIC_DIR=\"$HOME/../other\"",h),None);
    }
}
