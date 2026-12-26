// SPDX-License-Identifier: AGPL-3.0-only
//! Synthetic-metadata-only append oracle input. Creates a new laboratory
//! directory with original, two-revision candidate and expected projection.
//! Never reads media or modifies any existing file/library.
use rockdock::itl_constructor::{NativeEdit,TrackSpec,LibrarySpec,PlaylistSpec,write_new_candidate,create_native_editable_copy,edit_native_candidate};
use std::{path::PathBuf,fs};
fn track(n:u32,artist:&str,album:&str,album_artist:&str,format:&str)->TrackSpec{
    let ext=match format{"aac"|"alac"=>"m4a",x=>x};let path=format!("/lab/native-append-fictional/missing-{n}.{ext}");
    TrackSpec{source_id:n,persistent_id:None,name:format!("Fictional append {n:02}"),artist:artist.into(),album:album.into(),album_artist:album_artist.into(),genre:"Fictional Rock".into(),composer:format!("Fictional composer {n}"),comments:format!("Synthetic note {n}"),location:format!("file://localhost{path}"),native_path:path,format:format.into(),size:1234+n,duration:1000+n*10,year:2000+n as u16,track:n as u16,track_count:10,disc:1,disc_count:1,bitrate:128,sample_rate:44100,play_count:n,rating:80,date_added:None,audiobook:None}
}
fn run()->Result<(),String>{
    let out=PathBuf::from(std::env::args_os().nth(1).ok_or("Choose a new synthetic oracle directory")?);
    if std::env::args_os().nth(2).is_some(){return Err("Unexpected argument".into())}
    fs::create_dir(&out).map_err(|e|e.to_string())?;
    let source=out.join("original.itl");let dest=out.join("appended.itl");
    let spec=LibrarySpec{name:"Synthetic append oracle".into(),library_persistent_id:None,management_uri:"file://localhost/lab/native-append-management/".into(),tracks:vec![track(1,"Zeta","ZZ album","","mp3"),track(2,"Alpha","AA album","Various","flac"),track(3,"Zeta","ZZ album","","aac"),track(4,"Beta","B album","Beta","alac")],playlists:vec![PlaylistSpec{name:"Fictional A-B-A".into(),persistent_id:None,members:vec![1,2,1]},PlaylistSpec{name:"Fictional C-D-C".into(),persistent_id:None,members:vec![3,4,3]}]};
    write_new_candidate(&spec,&source)?;let original=rockdock::itl::import_experimental(&source)?;
    let initial=create_native_editable_copy(&source,&dest)?;
    let first=edit_native_candidate(&dest,initial["sha256"].as_str().ok_or("Missing hash")?,NativeEdit::AppendTracks{tracks:vec![track(5,"Zeta","ZZ album","Zeta","mp3"),track(6,"Early","AAA earlier album","","flac")]})?;
    let second=edit_native_candidate(&dest,first["sha256"].as_str().ok_or("Missing hash")?,NativeEdit::AppendTracks{tracks:vec![track(7,"Alpha","AA album","Various","aac"),track(8,"New","New album","New","alac")]})?;
    let expected=rockdock::itl::import_experimental(&dest)?;
    for (id,row) in original["Tracks"].as_object().ok_or("Original tracks missing")?{if expected["Tracks"][id]!=*row{return Err("Prior metadata changed".into())}}
    for i in 14..16{if original["Playlists"][i]!=expected["Playlists"][i]{return Err("Prior playlist membership changed".into())}}
    fs::write(out.join("original.json"),serde_json::to_vec_pretty(&original).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    fs::write(out.join("expected.json"),serde_json::to_vec_pretty(&expected).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    println!("8 synthetic reference tracks; two append revisions; exact prior tracks and repeated ordinary playlists; final SHA {}",second["sha256"]);Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
