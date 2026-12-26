// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::itl_constructor::{LibrarySpec,write_new_candidate,write_new_candidate_cancellable};
use std::sync::atomic::AtomicBool;
struct TestDir(std::path::PathBuf);
impl TestDir{
    fn new()->Self{
        let p=std::env::temp_dir().join(format!("wapititune-constructor-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&p).unwrap();Self(p)
    }
    fn path(&self)->&std::path::Path{&self.0}
}
impl Drop for TestDir{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
fn candidate()->LibrarySpec{
    serde_json::from_value(serde_json::json!({
        "name":"Laboratoire uniquement","management_uri":"file://localhost/lab/management/",
        "tracks":[{"source_id":1,"name":"Piste fictive é","artist":"Artiste","album":"Album","location":"file://localhost/lab/media/une%20piste.mp3","native_path":"/lab/media/une piste.mp3","format":"mp3","size":123,"duration":1000},
        {"source_id":2,"name":"Piste fictive B","artist":"Artiste","album":"Album","location":"file://localhost/lab/media/b.flac","native_path":"/lab/media/b.flac","format":"flac","size":456,"duration":2000}],
        "playlists":[{"name":"A-B-A","members":[1,2,1]}]
    })).unwrap()
}
#[test]
fn independent_candidate_preserves_locations_distinct_kinds_and_occurrences(){
    let d=TestDir::new(); let path=d.path().join("test.itl");
    let spec=candidate();
    let report=write_new_candidate(&spec,&path).unwrap();
    assert_eq!(report["tracks"].as_array().unwrap().len(),2);
    let original=std::fs::read(&path).unwrap();
    assert!(write_new_candidate(&spec,&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(),original);
    let parsed=rockdock::itl::import_experimental(&path).unwrap();
    assert_eq!(parsed["Library Persistent ID"],report["library_persistent_id"]);
    assert_eq!(parsed["Tracks"].as_object().unwrap().len(),2);
    let list=parsed["Playlists"].as_array().unwrap().iter().find(|p|p["Name"]=="A-B-A").unwrap();
    assert_eq!(list["Playlist Items"][0],list["Playlist Items"][2]);
    assert_ne!(list["Playlist Items"][0],list["Playlist Items"][1]);
}
#[test]
fn invalid_or_cancelled_candidate_does_not_create_output(){
    let d=TestDir::new();let path=d.path().join("candidate.itl");
    let mut spec=candidate();spec.tracks[0].format="unknown".to_owned();
    assert!(write_new_candidate(&spec,&path).is_err());assert!(!path.exists());
    let spec=candidate();
    assert!(write_new_candidate_cancellable(&spec,&path,&AtomicBool::new(true)).is_err());assert!(!path.exists());
    assert_eq!(std::fs::read_dir(d.path()).unwrap().count(),0);
}

#[test]
fn custom_empty_library_never_overwrites_and_cancel_preserves_identity(){
    use rockdock::itl_constructor::{create_empty_at,is_owned_empty,fill_owned_default};
    let d=TestDir::new();let folder=d.path().join("custom");let dest=folder.join("Wapititune Library.itl");
    create_empty_at(&dest).unwrap();
    assert!(is_owned_empty(&dest));
    let before=std::fs::read(&dest).unwrap();
    let parsed=rockdock::itl::import_experimental(&dest).unwrap();
    assert_eq!(parsed["Tracks"].as_object().unwrap().len(),0);
    assert!(create_empty_at(&dest).is_err());assert_eq!(before,std::fs::read(&dest).unwrap());
    let source=d.path().join("media");std::fs::create_dir(&source).unwrap();
    assert!(fill_owned_default(&source,&dest,&AtomicBool::new(true),|_,_|{}).is_err());
    assert!(is_owned_empty(&dest));assert_eq!(before,std::fs::read(&dest).unwrap());
    // An unowned existing library (even a byte-identical ITL) is never
    // mistaken for an approved initial fill.
    let unowned=d.path().join("Other.itl");std::fs::write(&unowned,&before).unwrap();
    assert!(!is_owned_empty(&unowned));
    assert!(fill_owned_default(&source,&unowned,&AtomicBool::new(false),|_,_|{}).is_err());
    assert_eq!(before,std::fs::read(&unowned).unwrap());
}

#[test]
fn copy_repair_preserves_projection_and_never_overwrites_input(){
    use rockdock::itl_constructor::repair_own_candidate_copy;
    let d=TestDir::new();let a=d.path().join("input.itl");let b=d.path().join("corrected.itl");
    let mut spec=candidate();spec.tracks[0].artist="Zeta Artist".into();spec.tracks[0].album_artist="Various Artist".into();spec.tracks[0].composer="Another Composer".into();
    spec.tracks[1].artist="Alpha Artist".into();spec.tracks[1].album_artist="A different album artist".into();spec.tracks[1].composer="Zeta Artist".into();
    write_new_candidate(&spec,&a).unwrap();let original=std::fs::read(&a).unwrap();
    let report=repair_own_candidate_copy(&a,&b).unwrap();
    assert_eq!(report["all_projected_tracks_playlists_unchanged"],true);
    let before=rockdock::itl::import_experimental(&a).unwrap();let after=rockdock::itl::import_experimental(&b).unwrap();
    for key in ["Library Persistent ID","Tracks","Playlists"]{assert_eq!(before[key],after[key]);}
    assert!(repair_own_candidate_copy(&a,&b).is_err());
    assert!(repair_own_candidate_copy(&a,&a).is_err());
    assert_eq!(original,std::fs::read(&a).unwrap());
}

#[test]
fn native_edit_transaction_preserves_original_and_rejects_stale(){
    use rockdock::itl_constructor::{NativeEdit,create_native_editable_copy,edit_native_candidate,is_native_editable};
    use sha2::{Digest,Sha256};
    let d=TestDir::new();let source=d.path().join("source.itl");let dest=d.path().join("editing-copy.itl");
    write_new_candidate(&candidate(),&source).unwrap();
    let raw=std::fs::read(&source).unwrap();let original=rockdock::itl::import_experimental(&source).unwrap();
    assert!(!is_native_editable(&source));
    let adoption=create_native_editable_copy(&source,&dest).unwrap();assert!(is_native_editable(&dest));
    let init=adoption["sha256"].as_str().unwrap();
    let libpid=original["Library Persistent ID"].as_str().unwrap();
    assert!(rockdock::itl_constructor::is_native_editable_revision(&dest,init,libpid));
    assert!(!rockdock::itl_constructor::is_native_editable_revision(&source,init,libpid));
    assert!(!rockdock::itl_constructor::is_native_editable_revision(&dest,&"0".repeat(64),libpid));

    assert!(edit_native_candidate(&source,init,NativeEdit::CreatePlaylist{name:"No".into(),members:vec![]}).is_err());
    let mut ids=original["Tracks"].as_object().unwrap().keys().map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();ids.sort_unstable();
    let p=original["Playlists"][14]["Playlist Persistent ID"].as_str().unwrap().to_owned();
    let members=vec![ids[0],ids[1],ids[0]];
    let create=edit_native_candidate(&dest,init,NativeEdit::CreatePlaylist{name:"Nouveau é".into(),members:members.clone()}).unwrap();
    let backup=create["backup"].as_str().unwrap();assert_eq!(std::fs::read(backup).unwrap(),raw);
    assert!(edit_native_candidate(&dest,init,NativeEdit::DeletePlaylist{pid:p.clone()}).is_err());
    let next=create["sha256"].as_str().unwrap();
    let rename=edit_native_candidate(&dest,next,NativeEdit::RenamePlaylist{pid:p.clone(),name:"Renommé".into()}).unwrap();
    let next=rename["sha256"].as_str().unwrap();
    assert!(edit_native_candidate(&dest,next,NativeEdit::ReplacePlaylistMembers{pid:p.clone(),expected:vec![],members:vec![]}).is_err());
    let reorder=edit_native_candidate(&dest,next,NativeEdit::ReplacePlaylistMembers{pid:p.clone(),expected:members.clone(),members:vec![ids[1],ids[0],ids[1],ids[0]]}).unwrap();
    let next=reorder["sha256"].as_str().unwrap();
    let metadata=edit_native_candidate(&dest,next,NativeEdit::TrackMetadata{ids:vec![ids[0]],patch:serde_json::json!({"Name":"Titre modifié","Artist":"Autre artiste","Album":"Autre album","Album Artist":"Artiste de disque","Composer":"Compositeur","Genre":"Rock fictif","Comments":"Test é","Rating":80,"Year":2026,"Track Number":1})}).unwrap();
    let next=metadata["sha256"].as_str().unwrap();
    let deleted=edit_native_candidate(&dest,next,NativeEdit::DeletePlaylist{pid:create["playlist_pid"].as_str().unwrap().into()}).unwrap();
    let current=rockdock::itl::import_experimental(&dest).unwrap();
    assert_eq!(current["Library Persistent ID"],original["Library Persistent ID"]);
    assert_eq!(current["Playlists"].as_array().unwrap().len(),15);
    assert_eq!(current["Playlists"][14]["Name"],"Renommé");
    assert_eq!(current["Playlists"][14]["Playlist Persistent ID"],p);
    assert_eq!(current["Playlists"][14]["Playlist Items"][0]["Track ID"],ids[1]);
    assert_eq!(current["Tracks"][ids[1].to_string()],original["Tracks"][ids[1].to_string()]);
    assert_eq!(current["Tracks"][ids[0].to_string()]["Persistent ID"],original["Tracks"][ids[0].to_string()]["Persistent ID"]);
    assert_eq!(current["Tracks"][ids[0].to_string()]["Name"],"Titre modifié");
    assert_eq!(current["Tracks"][ids[0].to_string()]["Genre"],"Rock fictif");
    assert_eq!(current["Tracks"][ids[0].to_string()]["Rating"],80);
    assert_eq!(&current["Playlists"].as_array().unwrap()[..14],&original["Playlists"].as_array().unwrap()[..14]);
    assert_eq!(std::fs::read(&source).unwrap(),raw);
    assert_eq!(deleted["sha256"],format!("{:x}",Sha256::digest(std::fs::read(&dest).unwrap())));
    assert!(is_native_editable(&dest));
    let system=current["Playlists"][0]["Playlist Persistent ID"].as_str().unwrap();
    assert!(edit_native_candidate(&dest,deleted["sha256"].as_str().unwrap(),NativeEdit::DeletePlaylist{pid:system.into()}).is_err());
    assert!(edit_native_candidate(&dest,deleted["sha256"].as_str().unwrap(),NativeEdit::TrackMetadata{ids:vec![ids[0]],patch:serde_json::json!({"Location":"Unsafe"})}).is_err());
}
#[test]
fn first_folder_fill_becomes_owned_editable_and_external_change_fails_closed(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,is_native_editable,edit_native_candidate,NativeEdit};
    use sha2::{Digest,Sha256};
    let d=TestDir::new();let dest=d.path().join("management").join("Wapititune Library.itl");
    create_empty_at(&dest).unwrap();let before=std::fs::read(&dest).unwrap();let p=rockdock::itl::import_experimental(&dest).unwrap();
    let media=d.path().join("media");std::fs::create_dir(&media).unwrap();
    std::fs::write(media.join("silence.flac"),include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    let report=fill_owned_default(&media,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();
    assert_eq!(report["native_editable"],true);assert!(is_native_editable(&dest));
    let raw=std::fs::read(&dest).unwrap();assert_ne!(before,raw);
    let projection=rockdock::itl::import_experimental(&dest).unwrap();
    assert_eq!(projection["Library Persistent ID"],p["Library Persistent ID"]);
    let sha=format!("{:x}",Sha256::digest(raw));
    let edit=edit_native_candidate(&dest,&sha,NativeEdit::CreatePlaylist{name:"First playlist".into(),members:vec![]}).unwrap();
    assert!(is_native_editable(&dest));
    let good=std::fs::read(&dest).unwrap();let mut changed=good.clone();changed[100]^=1;
    std::fs::write(&dest,&changed).unwrap();assert!(!is_native_editable(&dest));
    assert!(edit_native_candidate(&dest,edit["sha256"].as_str().unwrap(),NativeEdit::CreatePlaylist{name:"No".into(),members:vec![]}).is_err());
    assert_eq!(std::fs::read(&dest).unwrap(),changed);
    assert_eq!(std::fs::read(media.join("silence.flac")).unwrap(),include_bytes!("fixtures/synthetic-silence.flac"));
}

#[test]
fn native_append_preserves_old_graph_and_repeated_playlist_order(){
    use rockdock::itl_constructor::{NativeEdit,create_native_editable_copy,edit_native_candidate,is_native_editable};
    let d=TestDir::new();let source=d.path().join("source.itl");let dest=d.path().join("editing-copy.itl");
    write_new_candidate(&candidate(),&source).unwrap();let raw=std::fs::read(&source).unwrap();
    let original=rockdock::itl::import_experimental(&source).unwrap();
    let admission=create_native_editable_copy(&source,&dest).unwrap();let sha=admission["sha256"].as_str().unwrap();
    let mut a=candidate().tracks[0].clone();a.source_id=1;a.name="Nouveau é".into();a.album_artist="Artiste".into();a.native_path="/lab/media/new-a.mp3".into();a.location="file://localhost/lab/media/new-a.mp3".into();a.bitrate=128;a.sample_rate=44100;a.comments="Nouveau commentaire".into();
    let mut b=candidate().tracks[1].clone();b.source_id=2;b.name="Autre chanson".into();b.artist="AAA artiste".into();b.album="AAA album".into();b.native_path="/lab/media/new-b.flac".into();b.location="file://localhost/lab/media/new-b.flac".into();b.genre="Rock".into();b.year=2026;
    assert!(edit_native_candidate(&source,sha,NativeEdit::AppendTracks{tracks:vec![a.clone()]}).is_err());
    let result=edit_native_candidate(&dest,sha,NativeEdit::AppendTracks{tracks:vec![a.clone(),b.clone()]}).unwrap();
    assert_eq!(result["added"],2);assert_eq!(result["media_copied"],false);assert!(is_native_editable(&dest));assert_eq!(std::fs::read(result["backup"].as_str().unwrap()).unwrap(),raw);
    let after=rockdock::itl::import_experimental(&dest).unwrap();assert_eq!(after["Library Persistent ID"],original["Library Persistent ID"]);
    for (id,t) in original["Tracks"].as_object().unwrap(){assert_eq!(&after["Tracks"][id],t)}
    for i in 0..14{assert_eq!(after["Playlists"][i]["Playlist Persistent ID"],original["Playlists"][i]["Playlist Persistent ID"]);if i<3{assert_eq!(after["Playlists"][i]["Playlist Items"].as_array().unwrap().len(),4)}else{assert_eq!(after["Playlists"][i],original["Playlists"][i])}}
    assert_eq!(after["Playlists"][14],original["Playlists"][14]);
    let stable=std::fs::read(&dest).unwrap();let rev=result["sha256"].as_str().unwrap();
    assert!(edit_native_candidate(&dest,rev,NativeEdit::AppendTracks{tracks:vec![a.clone()]}).is_err());assert_eq!(std::fs::read(&dest).unwrap(),stable);
    assert!(edit_native_candidate(&dest,sha,NativeEdit::AppendTracks{tracks:vec![a.clone()]}).is_err());
    b.native_path="/lab/media/new-c.flac".into();b.location="file://localhost/lab/media/new-c.flac".into();b.format="unknown".into();assert!(edit_native_candidate(&dest,rev,NativeEdit::AppendTracks{tracks:vec![b.clone()]}).is_err());assert_eq!(std::fs::read(&dest).unwrap(),stable);
    b.format="flac".into();b.name="Troisième".into();let second=edit_native_candidate(&dest,rev,NativeEdit::AppendTracks{tracks:vec![b]}).unwrap();assert_eq!(second["added"],1);
    let final_projection=rockdock::itl::import_experimental(&dest).unwrap();assert_eq!(final_projection["Tracks"].as_object().unwrap().len(),5);assert_eq!(final_projection["Playlists"][14],original["Playlists"][14]);
    for (id,t) in after["Tracks"].as_object().unwrap(){assert_eq!(&final_projection["Tracks"][id],t)}
    assert_eq!(std::fs::read(&source).unwrap(),raw);
}

#[test]
fn native_append_scan_reference_duplicate_noop_unsupported_and_cancel(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,append_native_references,is_native_editable};
    use sha2::{Digest,Sha256};
    let d=TestDir::new();let dest=d.path().join("management").join("Wapititune Library.itl");
    create_empty_at(&dest).unwrap();let media=d.path().join("media");std::fs::create_dir(&media).unwrap();
    let a=media.join("original.flac");let b=media.join("additional.mp3");let c=media.join("third.m4a");
    std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    fill_owned_default(&media,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();assert!(is_native_editable(&dest));
    let old=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&old));
    std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
    let result=append_native_references(&dest,&sha,&[a.clone(),b.clone()],false,&AtomicBool::new(false),|_,_|{}).unwrap();
    assert_eq!(result["added"],1);assert_eq!(result["unverified"],1);assert_eq!(result["library_count"],2);assert!(!result["media_copied"].as_bool().unwrap());
    let saved=std::fs::read(&dest).unwrap();let next=result["sha256"].as_str().unwrap();let files=std::fs::read_dir(dest.parent().unwrap()).unwrap().count();
    let no_op=append_native_references(&dest,next,&[media.clone()],true,&AtomicBool::new(false),|_,_|{}).unwrap();assert_eq!(no_op["added"],0);assert_eq!(no_op["no_op"],true);assert_eq!(no_op["unverified"],2);
    assert_eq!(std::fs::read(&dest).unwrap(),saved);assert_eq!(std::fs::read_dir(dest.parent().unwrap()).unwrap().count(),files);
    std::fs::write(&c,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    assert!(append_native_references(&dest,&sha,&[c.clone()],false,&AtomicBool::new(false),|_,_|{}).is_err());
    assert!(append_native_references(&dest,next,&[c.clone()],false,&AtomicBool::new(true),|_,_|{}).is_err());
    let invalid=media.join("not-audio.txt");std::fs::write(&invalid,b"fictional").unwrap();assert!(append_native_references(&dest,next,&[invalid],false,&AtomicBool::new(false),|_,_|{}).is_err());assert_eq!(std::fs::read(&dest).unwrap(),saved);
    let third=append_native_references(&dest,next,&[c.clone()],false,&AtomicBool::new(false),|_,_|{}).unwrap();assert_eq!(third["added"],1);assert_eq!(third["library_count"],3);
    assert_eq!(std::fs::read(&a).unwrap(),include_bytes!("fixtures/synthetic-silence.flac"));assert_eq!(std::fs::read(&b).unwrap(),include_bytes!("fixtures/synthetic-silence.mp3"));assert_eq!(std::fs::read(&c).unwrap(),include_bytes!("fixtures/synthetic-silence.m4a"));
    let mut externally_changed=std::fs::read(&dest).unwrap();externally_changed[100]^=1;std::fs::write(&dest,&externally_changed).unwrap();
    assert!(!is_native_editable(&dest));assert!(append_native_references(&dest,third["sha256"].as_str().unwrap(),&[a],false,&AtomicBool::new(false),|_,_|{}).is_err());assert_eq!(std::fs::read(&dest).unwrap(),externally_changed);
}

#[test]
fn owned_native_folder_hierarchy_is_transactional_and_preserves_occurrences(){
    use rockdock::itl_constructor::{NativeEdit,create_native_editable_copy,edit_native_candidate,is_native_editable};
    use serde_json::json;
    let d=TestDir::new();
    let original=d.path().join("source.itl");
    let owned=d.path().join("folder-copy.itl");
    write_new_candidate(&candidate(),&original).unwrap();
    let original_bytes=std::fs::read(&original).unwrap();
    let base=rockdock::itl::import_experimental(&original).unwrap();
    let adoption=create_native_editable_copy(&original,&owned).unwrap();
    let mut revision=adoption["sha256"].as_str().unwrap().to_owned();
    let list=base["Playlists"][14]["Playlist Persistent ID"].as_str().unwrap().to_owned();
    let original_members=base["Playlists"][14]["Playlist Items"].clone();
    let create=edit_native_candidate(&owned,&revision,NativeEdit::CreatePlaylistFolder{name:"Folder A".into(),parent:None}).unwrap();
    let a=create["playlist_pid"].as_str().unwrap().to_owned();revision=create["sha256"].as_str().unwrap().into();
    assert_eq!(std::fs::read(create["backup"].as_str().unwrap()).unwrap(),original_bytes);
    let b=edit_native_candidate(&owned,&revision,NativeEdit::CreatePlaylistFolder{name:"Folder B".into(),parent:Some(a.clone())}).unwrap();
    let child=b["playlist_pid"].as_str().unwrap().to_owned();revision=b["sha256"].as_str().unwrap().into();
    let before=std::fs::read(&owned).unwrap();
    assert!(edit_native_candidate(&owned,&revision,NativeEdit::MovePlaylist{pid:a.clone(),expected_parent:None,parent:Some(child.clone())}).is_err());
    assert_eq!(std::fs::read(&owned).unwrap(),before);
    assert!(edit_native_candidate(&owned,&revision,NativeEdit::MovePlaylist{pid:list.clone(),expected_parent:None,parent:Some(list.clone())}).is_err());
    let moved=edit_native_candidate(&owned,&revision,NativeEdit::MovePlaylist{pid:list.clone(),expected_parent:None,parent:Some(child.clone())}).unwrap();
    revision=moved["sha256"].as_str().unwrap().into();
    let check=rockdock::itl::import_experimental(&owned).unwrap();
    let find=|pid:&str|check["Playlists"].as_array().unwrap().iter().find(|p|p["Playlist Persistent ID"].as_str()==Some(pid)).unwrap();
    assert_eq!(find(&list)["Playlist Items"],original_members);
    assert_eq!(find(&list)["Parent Persistent ID"],child);
    assert_eq!(find(&child)["Parent Persistent ID"],a);
    let pos=|pid:&str|check["Playlists"].as_array().unwrap().iter().position(|p|p["Playlist Persistent ID"].as_str()==Some(pid)).unwrap();
    assert!(pos(&a)<pos(&child)&&pos(&child)<pos(&list)); // iTunes reads parents before children
    assert_eq!(find(&a)["Folder"],true);assert_eq!(find(&child)["Folder"],true);
    let union=json!([original_members[0],original_members[1]]);
    assert_eq!(find(&a)["Playlist Items"],union);assert_eq!(find(&child)["Playlist Items"],union);
    let renamed=edit_native_candidate(&owned,&revision,NativeEdit::RenamePlaylist{pid:a.clone(),name:"Folder renamed".into()}).unwrap();
    revision=renamed["sha256"].as_str().unwrap().into();
    assert!(edit_native_candidate(&owned,&revision,NativeEdit::MovePlaylist{pid:list.clone(),expected_parent:None,parent:None}).is_err());
    let out=edit_native_candidate(&owned,&revision,NativeEdit::MovePlaylist{pid:list.clone(),expected_parent:Some(child.clone()),parent:None}).unwrap();
    revision=out["sha256"].as_str().unwrap().into();
    let after=rockdock::itl::import_experimental(&owned).unwrap();
    let find=|pid:&str|after["Playlists"].as_array().unwrap().iter().find(|p|p["Playlist Persistent ID"].as_str()==Some(pid)).unwrap();
    assert_eq!(find(&list)["Playlist Items"],original_members);
    assert!(find(&list).get("Parent Persistent ID").is_none());
    assert_eq!(find(&child)["Parent Persistent ID"],a);
    assert_eq!(find(&a)["Name"],"Folder renamed");
    assert_eq!(find(&a)["Playlist Items"],json!([]));assert_eq!(find(&child)["Playlist Items"],json!([]));
    assert_eq!(after["Tracks"],base["Tracks"]);assert_eq!(after["Library Persistent ID"],base["Library Persistent ID"]);
    assert_eq!(&after["Playlists"].as_array().unwrap()[..14],&base["Playlists"].as_array().unwrap()[..14]);
    assert_eq!(std::fs::read(&original).unwrap(),original_bytes);assert!(is_native_editable(&owned));
    assert!(edit_native_candidate(&owned,&revision,NativeEdit::DeletePlaylist{pid:a}).is_err());
}
