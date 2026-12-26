// SPDX-License-Identifier: AGPL-3.0-only
//! Lab-only writer feasibility probe for a COPY of an ITL. Not a production
//! writer or a migration command. Does not open audio. Outputs a new directory
//! and never modifies or replaces the input, even if the probe fails.
use std::{fs::{self,OpenOptions},io::{Read,Write},path::{Path,PathBuf},os::unix::fs::OpenOptionsExt};
use serde_json::Value;
const MAX:u64=128*1024*1024;
fn read_copy(path:&Path)->Result<Vec<u8>,String>{
    let mut f=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|e|e.to_string())?;
    let m=f.metadata().map_err(|e|e.to_string())?;
    if !m.is_file()||m.len()>MAX{return Err("Pass a bounded regular copied ITL".into())}
    let mut bytes=Vec::new();(&mut f).take(MAX+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len() as u64!=m.len(){return Err("Input changed while reading".into())}
    let header=rockdock::itl::inspect_header(&bytes)?;
    if header.version!=rockdock::itl::TESTED_HEADER_VERSION{return Err("Only the tested 12.10.11.2 envelope may be probed".into())}
    Ok(bytes)
}
fn write_new(path:&Path,raw:&[u8])->Result<(),String>{
    let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).map_err(|e|e.to_string())?;
    f.write_all(raw).and_then(|_|f.sync_all()).map_err(|e|e.to_string())
}
fn projection(path:&Path)->Result<Value,String>{rockdock::itl::import_experimental(path)}
fn execute()->Result<(),String>{
    let mut args=std::env::args_os().skip(1);
    let source=PathBuf::from(args.next().ok_or("Input copied ITL required")?);
    let out=PathBuf::from(args.next().ok_or("New output directory required")?);
    let mutate=args.next().map(|v|v.to_string_lossy().parse::<usize>().map_err(|_|"Invalid playlist ordinal")).transpose()?;
    if args.next().is_some(){return Err("Unexpected argument".into())}
    let original=read_copy(&source)?;
    let before=projection(&source)?;
    let mut lib=itl_rs::ItlFile::from_bytes(&original).map_err(|e|e.to_string())?;
    fs::create_dir(&out).map_err(|e|e.to_string())?;
    let roundtrip=out.join("roundtrip.itl");
    write_new(&roundtrip,&lib.to_bytes().map_err(|e|e.to_string())?)?;
    let after=projection(&roundtrip)?;
    for key in ["Library Persistent ID","Application Version","Tracks","Playlists"]{
        if before[key]!=after[key]{return Err(format!("Roundtrip projection mismatch: {key}"))}
    }
    println!("Pure writer/read roundtrip: {} tracks, {} playlists, all projected tracks, playlist membership/IDs, library ID and version unchanged.",
        lib.tracks().len(),lib.playlists().len());
    println!("Original compressed bytes {} · serialized bytes {}",original.len(),fs::metadata(&roundtrip).map_err(|e|e.to_string())?.len());
    for (i,p) in lib.playlists().iter().enumerate(){
        if before["Playlists"][i]["RockDock ITL System Candidate"]!=true&&!p.is_folder()&&!p.is_smart(){
            println!("Editable example ordinal {} PID {:016X} title {:?} tracks {}",i,p.persistent_id(),p.title(),p.track_ids().len());
        }
    }
    if let Some(index)=mutate{
        let p=lib.playlists().get(index).ok_or("Playlist ordinal out of range")?;
        let metadata=&before["Playlists"][index];
        if metadata["RockDock ITL System Candidate"]==true||metadata["Master"]==true||p.is_folder()||p.is_smart()||p.persistent_id()==0{return Err("Choose an identified ordinary playlist only".into())}
        let mut expected=p.track_ids();
        let pid=p.persistent_id();
        if lib.playlists().iter().filter(|p|p.persistent_id()==pid).count()!=1{return Err("Ambiguous playlist persistent ID".into())}
        let added=lib.tracks().iter().map(|t|t.id()).find(|id|!expected.contains(id)).ok_or("No distinct item to add")?;
        expected.push(added);
        let mut pid_bytes=[0u8;8];
        fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut pid_bytes)).map_err(|e|e.to_string())?;
        let occurrence_pid=u64::from_le_bytes(pid_bytes);
        lib.append_1210_occurrence_experimental(pid,added,occurrence_pid).map_err(|e|e.to_string())?;
        let edited=out.join("edited.itl");
        write_new(&edited,&lib.to_bytes().map_err(|e|e.to_string())?)?;
        let edited_value=projection(&edited)?;
        if edited_value["Tracks"]!=before["Tracks"]||edited_value["Library Persistent ID"]!=before["Library Persistent ID"]{
            return Err("Track or library identity changed".into())
        }
        let mut expected_projection=before["Playlists"].clone();
        expected_projection[index]["Playlist Items"]=serde_json::json!(expected.iter().map(|id|serde_json::json!({"Track ID":id})).collect::<Vec<_>>());
        if edited_value["Playlists"]!=expected_projection{return Err("Edited playlist projection diverged beyond the explicit added occurrence".into())}
        println!("Edited new ITL: ordinal {index}, PID {pid:016X}, appended one track ID {added}; order, duplicate occurrences, all other projected metadata unchanged.");
    }
    if read_copy(&source)?!=original{return Err("Input copy bytes unexpectedly changed".into())}
    println!("Input copy unchanged. These parser checks do not establish that iTunes accepts the output.");
    Ok(())
}
fn main(){if let Err(e)=execute(){eprintln!("{e}");std::process::exit(1)}}
