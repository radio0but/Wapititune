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

#[test]
fn native_managed_copy_ledger_preserves_authority_and_duplicate_identity(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,append_native_managed,append_native_references,is_native_editable,is_native_editable_revision,edit_native_candidate,create_native_editable_copy,NativeEdit};
    use sha2::{Digest,Sha256};use std::os::unix::fs::PermissionsExt;
    fn digest(p:&std::path::Path)->String{format!("{:x}",Sha256::digest(std::fs::read(p).unwrap()))}
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Wapititune Library.itl");let source=d.path().join("originals");std::fs::create_dir(&source).unwrap();
    let a=source.join("original.flac");let b=source.join("song.mp3");let alias=source.join("identical-other-name.mp3");let c=source.join("song.m4a");let dref=source.join("new-reference.flac");
    std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();create_empty_at(&dest).unwrap();fill_owned_default(&source,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();
    let initial=std::fs::read(&dest).unwrap();let init_sha=digest(&dest);let baseline=rockdock::itl::import_experimental(&dest).unwrap();let marker=lib.join(".Wapititune Library.itl.wapititune-edit-owner.json");let marker1=std::fs::read(&marker).unwrap();
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&marker1).unwrap()["schema"],1);
    std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&alias,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&c,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    let before=[(&a,digest(&a)),(&b,digest(&b)),(&alias,digest(&alias)),(&c,digest(&c))];
    // Genuine iTunes re-locates references under the recorded management URI.
    let inside=lib.join("Wapititune Media");
    assert!(append_native_managed(&dest,&init_sha,&[b.clone()],false,&inside,&AtomicBool::new(false),|_,_,_|{}).unwrap_err().contains("outside"));
    assert!(!inside.exists()); assert_eq!(std::fs::read(&dest).unwrap(),initial);assert_eq!(std::fs::read(&marker).unwrap(),marker1);
    // Dedicated sibling media root retains absolute generated references.
    let media=d.path().join("Wapititune Media");
    let result=append_native_managed(&dest,&init_sha,&[b.clone(),alias.clone(),c.clone()],false,&media,&AtomicBool::new(false),|_,_,_|{}).unwrap();
    assert_eq!(result["added"],2);assert_eq!(result["managed_duplicates_verified"],1);assert_eq!(result["media_copied"],true);assert_eq!(result["library_count"],3);
    assert_eq!(std::fs::read(result["backup"].as_str().unwrap()).unwrap(),initial);assert_eq!(std::fs::read(result["previous_marker_backup"].as_str().unwrap()).unwrap(),marker1);
    let rev=result["sha256"].as_str().unwrap().to_owned();let ld=result["managed_copy_ledger_sha256"].as_str().unwrap().to_owned();let ledger_path=lib.join(format!(".Wapititune Library.itl.wapititune-copy-{ld}.json"));assert_eq!(digest(&ledger_path),ld);assert_eq!(std::fs::metadata(&ledger_path).unwrap().permissions().mode()&0o777,0o600);
    let marker2:serde_json::Value=serde_json::from_slice(&std::fs::read(&marker).unwrap()).unwrap();assert_eq!(marker2["schema"],2);assert_eq!(marker2["sha256"],rev);assert_eq!(marker2["managed_copy_ledger_sha256"],ld);
    let ledger:serde_json::Value=serde_json::from_slice(&std::fs::read(&ledger_path).unwrap()).unwrap();let entries=ledger["entries"].as_array().unwrap();assert_eq!(entries.len(),2);
    let projection=rockdock::itl::import_experimental(&dest).unwrap();let library_pid=projection["Library Persistent ID"].as_str().unwrap();assert_eq!(library_pid,baseline["Library Persistent ID"].as_str().unwrap());assert!(is_native_editable_revision(&dest,&rev,library_pid));assert!(is_native_editable(&dest));
    for (id,row) in baseline["Tracks"].as_object().unwrap(){assert_eq!(&projection["Tracks"][id],row)}
    for entry in entries{
        let original=rockdock::catalog::decode_local_file_uri(entry["original_uri"].as_str().unwrap()).unwrap();let copied=rockdock::catalog::decode_local_file_uri(entry["copy_uri"].as_str().unwrap()).unwrap();
        assert!(copied.starts_with(media.join("Ajouts-ITL").join(library_pid)));assert_eq!(std::fs::read(&copied).unwrap(),std::fs::read(&original).unwrap());assert_eq!(digest(&copied),entry["sha256"].as_str().unwrap());
        assert!(projection["Tracks"].as_object().unwrap().values().any(|row|row["Persistent ID"]==entry["track_pid"]&&rockdock::catalog::decode_local_file_uri(row["Location"].as_str().unwrap()).unwrap()==copied));
    }
    let backups=std::fs::read_dir(&lib).unwrap().filter(|e|e.as_ref().unwrap().file_name().to_string_lossy().starts_with(".wapititune-edit-backup-")).count();
    let no_op=append_native_managed(&dest,&rev,&[b.clone(),alias.clone(),c.clone()],false,&media,&AtomicBool::new(false),|_,_,_|{}).unwrap();assert_eq!(no_op["added"],0);assert_eq!(no_op["no_op"],true);assert_eq!(no_op["managed_duplicates_verified"],3);assert_eq!(digest(&dest),rev);
    assert_eq!(std::fs::read_dir(&lib).unwrap().filter(|e|e.as_ref().unwrap().file_name().to_string_lossy().starts_with(".wapititune-edit-backup-")).count(),backups);
    // Ordinary playlist and selected metadata edits preserve immutable ledger.
    let track_id=projection["Tracks"].as_object().unwrap().keys().next().unwrap().parse::<u32>().unwrap();
    let edit=edit_native_candidate(&dest,&rev,NativeEdit::CreatePlaylist{name:"Fictional list".into(),members:vec![track_id,track_id]}).unwrap();let rev2=edit["sha256"].as_str().unwrap();
    let edit2=edit_native_candidate(&dest,rev2,NativeEdit::TrackMetadata{ids:vec![track_id],patch:serde_json::json!({"Name":"Fictional edited reference"})}).unwrap();let rev3=edit2["sha256"].as_str().unwrap();
    // Integration: the new native playlist-folder graph preserves schema2 copy
    // provenance across create/move and a subsequent reference append.
    let folder=edit_native_candidate(&dest,rev3,NativeEdit::CreatePlaylistFolder{name:"Fictional folder".into(),parent:None}).unwrap();
    let folder_pid=folder["playlist_pid"].as_str().unwrap().to_owned();let list_pid=edit["playlist_pid"].as_str().unwrap().to_owned();
    let moved=edit_native_candidate(&dest,folder["sha256"].as_str().unwrap(),NativeEdit::MovePlaylist{pid:list_pid.clone(),expected_parent:None,parent:Some(folder_pid.clone())}).unwrap();
    let frozen=edit_native_candidate(&dest,moved["sha256"].as_str().unwrap(),NativeEdit::CreateStaticSmartPlaylist{name:"Frozen managed snapshot".into(),rule:rockdock::itl_constructor::StaticSmartRule::YearGreaterThan{value:1990},accept_frozen:true}).unwrap();
    assert_eq!(frozen["live_updating"],false);
    let rev3=frozen["sha256"].as_str().unwrap();
    let combined=rockdock::itl::import_experimental(&dest).unwrap();let lists=combined["Playlists"].as_array().unwrap();
    let nested=lists.iter().find(|p|p["Playlist Persistent ID"]==list_pid).unwrap();
    assert_eq!(nested["Parent Persistent ID"],folder_pid);assert_eq!(nested["Playlist Items"],serde_json::json!([{"Track ID":track_id},{"Track ID":track_id}]));
    let owner:serde_json::Value=serde_json::from_slice(&std::fs::read(&marker).unwrap()).unwrap();assert_eq!(owner["managed_copy_ledger_sha256"],ld);assert_eq!(digest(&ledger_path),ld);
    std::fs::write(&dref,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    // Selecting an already managed original in reference mode is verified
    // and skipped, while one new reference is still appended natively.
    let original_managed=rockdock::catalog::decode_local_file_uri(entries[0]["original_uri"].as_str().unwrap()).unwrap();
    let add_ref=append_native_references(&dest,rev3,&[original_managed.clone(),dref.clone()],false,&AtomicBool::new(false),|_,_|{}).unwrap();assert_eq!(add_ref["added"],1);assert_eq!(add_ref["managed_duplicates_verified"],1);assert_eq!(add_ref["media_copied"],false);
    let current=add_ref["sha256"].as_str().unwrap().to_owned();assert_eq!(digest(&ledger_path),ld);
    let owner_after:serde_json::Value=serde_json::from_slice(&std::fs::read(&marker).unwrap()).unwrap();assert_eq!(owner_after["managed_copy_ledger_sha256"],ld);assert_eq!(owner_after["sha256"],current);
    // Explicit newly owned copy preserves proof; a naked ITL with managed
    // paths cannot acquire ownership without its separate provenance.
    let copy=lib.join("editable-copy.itl");create_native_editable_copy(&dest,&copy).unwrap();assert!(is_native_editable(&copy));assert_eq!(digest(&lib.join(format!(".editable-copy.itl.wapititune-copy-{ld}.json"))),ld);
    let naked=lib.join("bare.itl");std::fs::copy(&dest,&naked).unwrap();assert!(create_native_editable_copy(&naked,&lib.join("must-not-adopt.itl")).is_err());
    // Changed original or target bytes must refuse duplicate rather than
    // adding a second managed reference. Test files only, restore afterward.
    let bytes=std::fs::read(&original_managed).unwrap();let mut changed=bytes.clone();changed[0]^=1;std::fs::write(&original_managed,&changed).unwrap();
    assert!(append_native_managed(&dest,&current,&[original_managed.clone()],false,&media,&AtomicBool::new(false),|_,_,_|{}).is_err());assert_eq!(digest(&dest),current);std::fs::write(&original_managed,&bytes).unwrap();
    let target=rockdock::catalog::decode_local_file_uri(entries[0]["copy_uri"].as_str().unwrap()).unwrap();std::fs::write(&target,&changed).unwrap();assert!(append_native_managed(&dest,&current,&[original_managed.clone()],false,&media,&AtomicBool::new(false),|_,_,_|{}).is_err());assert_eq!(digest(&dest),current);std::fs::write(&target,&bytes).unwrap();
    for (p,h) in before{assert_eq!(digest(p),h)}
    let mut corrupted=std::fs::read(&ledger_path).unwrap();corrupted.push(b' ');std::fs::write(&ledger_path,corrupted).unwrap();assert!(!is_native_editable(&dest));assert!(!is_native_editable_revision(&dest,&current,library_pid));assert!(edit_native_candidate(&dest,&current,NativeEdit::CreatePlaylist{name:"No".into(),members:vec![]}).is_err());assert_eq!(digest(&dest),current);
}

#[test]
fn native_managed_cancel_and_source_changed_before_publish_keep_originals(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,append_native_managed};use sha2::{Digest,Sha256};use std::sync::atomic::Ordering;
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Wapititune Library.itl");let source=d.path().join("source");std::fs::create_dir(&source).unwrap();let a=source.join("initial.flac");std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();create_empty_at(&dest).unwrap();fill_owned_default(&source,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();
    let initial=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&initial));let marker=lib.join(".Wapititune Library.itl.wapititune-edit-owner.json");let old_marker=std::fs::read(&marker).unwrap();let media=d.path().join("Wapititune Media");let b=source.join("new.mp3");let bytes=include_bytes!("fixtures/synthetic-silence.mp3");std::fs::write(&b,bytes).unwrap();
    assert!(append_native_managed(&dest,&sha,&[b.clone()],false,&media,&AtomicBool::new(true),|_,_,_|{}).is_err());assert!(!media.exists());
    let cancel=AtomicBool::new(false);assert!(append_native_managed(&dest,&sha,&[b.clone()],false,&media,&cancel,|phase,_,_|if phase=="copy"{cancel.store(true,Ordering::Relaxed)}).is_err());assert!(!media.exists());assert_eq!(std::fs::read(&dest).unwrap(),initial);assert_eq!(std::fs::read(&marker).unwrap(),old_marker);
    let mut changed=bytes.to_vec();changed[0]^=1;assert!(append_native_managed(&dest,&sha,&[b.clone()],false,&media,&AtomicBool::new(false),|phase,_,_|if phase=="copy"{std::fs::write(&b,&changed).unwrap()}).is_err());assert!(!media.exists());assert_eq!(std::fs::read(&b).unwrap(),changed);assert_eq!(std::fs::read(&dest).unwrap(),initial);assert_eq!(std::fs::read(&marker).unwrap(),old_marker);assert_eq!(std::fs::read(&a).unwrap(),include_bytes!("fixtures/synthetic-silence.flac"));
}

#[test]
fn native_managed_stage_symlink_substitution_does_not_redirect_copy(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,append_native_managed};use sha2::{Digest,Sha256};use std::os::unix::fs::symlink;
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Wapititune Library.itl");let source=d.path().join("source");let outside=d.path().join("external-unrelated");std::fs::create_dir(&source).unwrap();std::fs::create_dir(&outside).unwrap();std::fs::write(outside.join("sentinel"),b"keep").unwrap();
    let a=source.join("initial.flac");std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();create_empty_at(&dest).unwrap();fill_owned_default(&source,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();
    let initial=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&initial));let marker=lib.join(".Wapititune Library.itl.wapititune-edit-owner.json");let old_marker=std::fs::read(&marker).unwrap();let pid=rockdock::itl::import_experimental(&dest).unwrap()["Library Persistent ID"].as_str().unwrap().to_owned();
    let media=d.path().join("Wapititune Media");let b=source.join("new.mp3");let c=source.join("new.m4a");std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&c,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    let result=append_native_managed(&dest,&sha,&[b.clone(),c.clone()],false,&media,&AtomicBool::new(false),|phase,n,_|if phase=="copy"&&n==1{
        let parent=media.join("Ajouts-ITL").join(&pid);let stage=std::fs::read_dir(&parent).unwrap().next().unwrap().unwrap().path();let artist=std::fs::read_dir(&stage).unwrap().next().unwrap().unwrap().path();
        std::fs::rename(&artist,stage.join("externally-moved-artist")).unwrap();symlink(&outside,&artist).unwrap();
    });
    assert!(result.is_err());assert_eq!(std::fs::read(&dest).unwrap(),initial);assert_eq!(std::fs::read(&marker).unwrap(),old_marker);assert_eq!(std::fs::read_dir(&outside).unwrap().count(),1);assert_eq!(std::fs::read(outside.join("sentinel")).unwrap(),b"keep");
    assert_eq!(std::fs::read(&b).unwrap(),include_bytes!("fixtures/synthetic-silence.mp3"));assert_eq!(std::fs::read(&c).unwrap(),include_bytes!("fixtures/synthetic-silence.m4a"));
    // A substituted stage is retained, not recursively deleted or reused.
    let parent=media.join("Ajouts-ITL").join(pid);assert_eq!(std::fs::read_dir(&parent).unwrap().count(),1);
    assert!(append_native_managed(&dest,&sha,&[b],false,&media,&AtomicBool::new(false),|_,_,_|{}).unwrap_err().contains("Unknown managed ITL batch"));
}

#[test]
fn owned_static_smart_rules_are_frozen_version_scoped_and_transactional(){
    use rockdock::itl_constructor::{create_native_editable_copy,edit_native_candidate,is_native_editable,NativeEdit,StaticSmartRule};
    use serde_json::{json,Value};
    let d=TestDir::new();let source=d.path().join("source.itl");let owned=d.path().join("static-owned.itl");
    let mut spec=candidate();spec.tracks[0].genre="Rock".into();spec.tracks[0].year=1980;spec.tracks[1].genre="rOcK".into();spec.tracks[1].year=2005;
    let mut third=spec.tracks[1].clone();third.source_id=3;third.name="Fictional C".into();third.genre="Rock ".into();third.year=2010;third.native_path="/lab/media/c.flac".into();third.location="file://localhost/lab/media/c.flac".into();spec.tracks.push(third);
    let initial=write_new_candidate(&spec,&source).unwrap();let initial_bytes=std::fs::read(&source).unwrap();
    let base=rockdock::itl::import_experimental(&source).unwrap();let ids=initial["tracks"].as_array().unwrap().iter().map(|r|r["track_id"].as_u64().unwrap() as u32).collect::<Vec<_>>();
    let adoption=create_native_editable_copy(&source,&owned).unwrap();let rev=adoption["sha256"].as_str().unwrap();
    let genre=|accept|NativeEdit::CreateStaticSmartPlaylist{name:"Frozen Rock".into(),rule:StaticSmartRule::GenreIs{value:"Rock".into()},accept_frozen:accept};
    assert!(edit_native_candidate(&owned,rev,genre(false)).is_err());assert_eq!(std::fs::read(&owned).unwrap(),initial_bytes);
    let created=edit_native_candidate(&owned,rev,genre(true)).unwrap();assert_eq!(created["live_updating"],false);assert_eq!(created["member_count"],2);assert_eq!(std::fs::read(created["backup"].as_str().unwrap()).unwrap(),initial_bytes);
    let rock=created["playlist_pid"].as_str().unwrap().to_owned();let rev=created["sha256"].as_str().unwrap();
    let year=edit_native_candidate(&owned,rev,NativeEdit::CreateStaticSmartPlaylist{name:"Frozen Year".into(),rule:StaticSmartRule::YearGreaterThan{value:1990},accept_frozen:true}).unwrap();let year_pid=year["playlist_pid"].as_str().unwrap().to_owned();let rev=year["sha256"].as_str().unwrap();
    let after=rockdock::itl::import_experimental(&owned).unwrap();let find=|lib:&Value,pid:&str|lib["Playlists"].as_array().unwrap().iter().find(|p|p["Playlist Persistent ID"].as_str()==Some(pid)).unwrap().clone();
    let rock_before=find(&after,&rock);let year_before=find(&after,&year_pid);
    assert_eq!(rock_before["Playlist Items"],json!([{"Track ID":ids[0]},{"Track ID":ids[1]}]));assert_eq!(year_before["Playlist Items"],json!([{"Track ID":ids[1]},{"Track ID":ids[2]}]));
    assert!(rock_before["Smart Info"]["base64"].as_str().is_some());assert!(rock_before["Smart Criteria"]["base64"].as_str().is_some());
    assert_eq!(after["Tracks"],base["Tracks"]);assert_eq!(after["Library Persistent ID"],base["Library Persistent ID"]);assert_eq!(&after["Playlists"].as_array().unwrap()[..base["Playlists"].as_array().unwrap().len()],base["Playlists"].as_array().unwrap());
    let unchanged=std::fs::read(&owned).unwrap();
    for edit in [NativeEdit::RenamePlaylist{pid:rock.clone(),name:"No rename".into()},NativeEdit::DeletePlaylist{pid:rock.clone()},NativeEdit::ReplacePlaylistMembers{pid:rock.clone(),expected:vec![ids[0],ids[1]],members:vec![]},NativeEdit::MovePlaylist{pid:rock.clone(),expected_parent:None,parent:None}]{assert!(edit_native_candidate(&owned,rev,edit).is_err());assert_eq!(std::fs::read(&owned).unwrap(),unchanged);}
    // After a metadata change the same predicates no longer match the same
    // current tracks; frozen members must remain unchanged, not recalc.
    let meta=edit_native_candidate(&owned,rev,NativeEdit::TrackMetadata{ids:vec![ids[0]],patch:json!({"Genre":"Röck","Year":2020})}).unwrap();let rev=meta["sha256"].as_str().unwrap();
    let after=rockdock::itl::import_experimental(&owned).unwrap();assert_eq!(find(&after,&rock),rock_before);assert_eq!(find(&after,&year_pid),year_before);
    let unchanged=std::fs::read(&owned).unwrap();assert!(edit_native_candidate(&owned,rev,genre(true)).unwrap_err().contains("Unicode"));assert_eq!(std::fs::read(&owned).unwrap(),unchanged);
    // Year comparison still valid in a mixed-Unicode genre library.
    let next=edit_native_candidate(&owned,rev,NativeEdit::CreateStaticSmartPlaylist{name:"Frozen Year 2".into(),rule:StaticSmartRule::YearGreaterThan{value:1990},accept_frozen:true}).unwrap();assert_eq!(next["member_count"],3);
    let mut added=spec.tracks[1].clone();added.source_id=4;added.name="New qualifying track".into();added.year=2025;added.native_path="/lab/media/add-static.flac".into();added.location="file://localhost/lab/media/add-static.flac".into();
    let append=edit_native_candidate(&owned,next["sha256"].as_str().unwrap(),NativeEdit::AppendTracks{tracks:vec![added]}).unwrap();assert_eq!(append["added"],1);
    let after=rockdock::itl::import_experimental(&owned).unwrap();assert_eq!(find(&after,&rock),rock_before);assert_eq!(find(&after,&year_pid),year_before);
    assert!(is_native_editable(&owned));assert_eq!(std::fs::read(&source).unwrap(),initial_bytes);
    // A static descriptor is allowed only in its exact known representation.
    // Make a disposable unknown/live variant from owned bytes (never the
    // owned file itself), and verify fresh adoption refuses both.
    let (header,inner)=itl_rs::unwrap_1210_candidate_experimental(&std::fs::read(&owned).unwrap()).unwrap();
    let get=|b:&[u8],n:usize|u32::from_le_bytes(b[n..n+4].try_into().unwrap()) as usize;
    let mut at=0;let mut target=None;
    while at<inner.len(){let size=get(&inner,at+8);if get(&inner,at+12)==2{
        let base=at+96;let mut list=base+get(&inner,base+4);for _ in 0..get(&inner,base+8){let n=get(&inner,list+8);let pid=u64::from_le_bytes(inner[list+440..list+448].try_into().unwrap());if format!("{pid:016X}")==rock{let mut field=list+3500;for _ in 0..get(&inner,list+12){let n=get(&inner,field+8);if get(&inner,field+12)==0x66{target=Some(field+24);break}field+=n;}}list+=n;}
    }at+=size;}
    let info=target.unwrap();let mut altered=inner.clone();altered[info]=1;
    let live=d.path().join("unsupported-live.itl");std::fs::write(&live,itl_rs::wrap_1210_candidate_experimental(header,&altered).unwrap()).unwrap();let refusal=d.path().join("refused-live-copy.itl");assert!(create_native_editable_copy(&live,&refusal).is_err());assert!(!refusal.exists());
    let mut altered=inner;altered[info+24]=0x7f;let unknown=d.path().join("unsupported-info.itl");std::fs::write(&unknown,itl_rs::wrap_1210_candidate_experimental(header,&altered).unwrap()).unwrap();let refusal=d.path().join("refused-unknown-copy.itl");assert!(create_native_editable_copy(&unknown,&refusal).is_err());assert!(!refusal.exists());
    // The exact generated live/unknown copies are still browsable and
    // exportable as opaque snapshots; the editable graph remains refused.
    let cache=d.path().join("readonly-smart-cache");let cancel=AtomicBool::new(false);
    for (n,source) in [live,unknown].iter().enumerate(){
        let original=std::fs::read(source).unwrap();
        let projection=rockdock::itl::import_experimental(source).unwrap();let expected=find(&projection,&rock);
        let result=rockdock::itl::direct_index(source,&cache,&[],&cancel).unwrap();assert_eq!(result["native_editable"],false);
        let index=std::path::Path::new(result["catalog"].as_str().unwrap());
        let row=rockdock::catalog::playlists(index).unwrap().as_array().unwrap().iter().find(|r|r["persistent_id"]==rock).unwrap().clone();
        assert_eq!(row["smart_kind"],"apple_opaque");assert_eq!(row["editable"],false);
        let export=rockdock::catalog::export_playlist(index,row["ordinal"].as_str().unwrap().parse().unwrap()).unwrap();assert_eq!(rockdock::catalog::smart_xml_export_count(&export),1);
        let xml=d.path().join(format!("opaque-{n}.xml"));rockdock::export::write_xml_new(&export,&xml).unwrap();
        let decoded=rockdock::import_xml(&xml).unwrap();
        assert_eq!(decoded["Playlists"][0],expected);assert_eq!(std::fs::read(source).unwrap(),original);
    }
}

#[test]
fn static_smart_review_count_binds_revision_name_and_rule_without_writes(){
    use rockdock::itl_constructor::{create_native_editable_copy,edit_native_candidate,preview_native_static_smart,apply_reviewed_native_static_smart,NativeEdit,StaticSmartRule};
    let d=TestDir::new();let source=d.path().join("source.itl");let dest=d.path().join("owned.itl");let mut spec=candidate();spec.tracks[0].year=1980;spec.tracks[1].year=2000;
    let report=write_new_candidate(&spec,&source).unwrap();let id=report["tracks"][0]["track_id"].as_u64().unwrap() as u32;
    let adoption=create_native_editable_copy(&source,&dest).unwrap();let rev=adoption["sha256"].as_str().unwrap();let initial=std::fs::read(&dest).unwrap();let rule=StaticSmartRule::YearGreaterThan{value:1990};let count=std::fs::read_dir(d.path()).unwrap().count();
    let review=preview_native_static_smart(&dest,rev,"Reviewed snapshot",&rule).unwrap();assert_eq!(review["member_count"],1);assert_eq!(review["live_updating"],false);
    let token=review["review_token"].as_str().unwrap();let c=AtomicBool::new(false);
    assert!(apply_reviewed_native_static_smart(&dest,rev,"Reviewed snapshot",rule.clone(),token,false,&c).is_err());
    assert!(apply_reviewed_native_static_smart(&dest,rev,"Changed name",rule.clone(),token,true,&c).is_err());
    assert!(apply_reviewed_native_static_smart(&dest,rev,"Reviewed snapshot",StaticSmartRule::YearGreaterThan{value:1970},token,true,&c).is_err());
    assert!(preview_native_static_smart(&source,rev,"Historical",&rule).is_err());assert_eq!(std::fs::read(&dest).unwrap(),initial);assert_eq!(std::fs::read_dir(d.path()).unwrap().count(),count);
    let edit=edit_native_candidate(&dest,rev,NativeEdit::TrackMetadata{ids:vec![id],patch:serde_json::json!({"Year":2020})}).unwrap();let new_rev=edit["sha256"].as_str().unwrap();let unchanged=std::fs::read(&dest).unwrap();
    assert!(apply_reviewed_native_static_smart(&dest,rev,"Reviewed snapshot",rule.clone(),token,true,&c).is_err());assert!(apply_reviewed_native_static_smart(&dest,new_rev,"Reviewed snapshot",rule.clone(),token,true,&c).is_err());assert_eq!(std::fs::read(&dest).unwrap(),unchanged);
    let valid=preview_native_static_smart(&dest,new_rev,"Reviewed snapshot",&rule).unwrap();assert_eq!(valid["member_count"],2);
    let applied=apply_reviewed_native_static_smart(&dest,new_rev,"Reviewed snapshot",rule,valid["review_token"].as_str().unwrap(),true,&c).unwrap();assert_eq!(applied["member_count"],2);assert_eq!(std::fs::read(applied["backup"].as_str().unwrap()).unwrap(),unchanged);
}

#[test]
fn first_native_managed_preserves_empty_pid_provenance_and_single_progressive_scan(){
    use rockdock::itl_constructor::{create_empty_at,preview_owned_managed_default,fill_owned_managed_default_observed,append_native_references,is_native_editable,is_owned_empty};
    use sha2::{Sha256,Digest};
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Music.itl");let src=d.path().join("source");let media=d.path().join("Wapititune Media");
    std::fs::create_dir(&src).unwrap();
    let a=src.join("A.mp3");let alias=src.join("A-copy.mp3");let b=src.join("B.m4a");
    std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&alias,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    let hashes=[(&a,std::fs::read(&a).unwrap()),(&alias,std::fs::read(&alias).unwrap()),(&b,std::fs::read(&b).unwrap())];
    create_empty_at(&dest).unwrap();let empty=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&empty));let old=rockdock::itl::import_experimental(&dest).unwrap();
    let empty_marker=lib.join(".wapititune-empty-owner.json");let owner=lib.join(".Music.itl.wapititune-edit-owner.json");let before_marker=std::fs::read(&empty_marker).unwrap();
    preview_owned_managed_default(&src,&dest,&sha,&media).unwrap();assert!(!media.exists());assert!(!owner.exists());
    let mut seen=vec![];let mut barriers=0;let mut phases=vec![];
    let r=fill_owned_managed_default_observed(&src,&dest,&sha,&media,&AtomicBool::new(false),|phase,_,_|{assert!(!owner.exists());phases.push(phase.to_owned())},|row|{
        assert!(!owner.exists());assert_eq!(std::fs::read(&dest).unwrap(),empty);
        if let Some(row)=row{seen.push(row["Location"].clone())}else{barriers+=1}Ok(())
    }).unwrap();
    assert_eq!(seen.len(),3);assert_eq!(barriers,1);assert!(phases.contains(&"copy".into()));
    assert_eq!(r["first_fill"],true);assert_eq!(r["added"],2);assert_eq!(r["managed_duplicates_verified"],1);assert_eq!(std::fs::read(r["backup"].as_str().unwrap()).unwrap(),empty);assert_eq!(std::fs::read(r["previous_marker_backup"].as_str().unwrap()).unwrap(),before_marker);
    assert!(is_native_editable(&dest));assert!(!is_owned_empty(&dest));assert!(!empty_marker.exists());
    let owner_json:serde_json::Value=serde_json::from_slice(&std::fs::read(&owner).unwrap()).unwrap();assert_eq!(owner_json["schema"],2);
    let ledger=lib.join(format!(".Music.itl.wapititune-copy-{}.json",owner_json["managed_copy_ledger_sha256"].as_str().unwrap()));
    let proofs:serde_json::Value=serde_json::from_slice(&std::fs::read(&ledger).unwrap()).unwrap();assert_eq!(proofs["entries"].as_array().unwrap().len(),2);
    let now=rockdock::itl::import_experimental(&dest).unwrap();assert_eq!(now["Library Persistent ID"],old["Library Persistent ID"]);
    for proof in proofs["entries"].as_array().unwrap(){
        let copy=rockdock::catalog::decode_local_file_uri(proof["copy_uri"].as_str().unwrap()).unwrap();let orig=rockdock::catalog::decode_local_file_uri(proof["original_uri"].as_str().unwrap()).unwrap();
        assert!(copy.starts_with(&media));assert_eq!(std::fs::read(&copy).unwrap(),std::fs::read(&orig).unwrap());
        assert!(now["Tracks"].as_object().unwrap().values().any(|v|v["Persistent ID"]==proof["track_pid"]&&rockdock::catalog::decode_local_file_uri(v["Location"].as_str().unwrap()).unwrap()==copy));
    }
    for (p,bytes) in hashes{assert_eq!(std::fs::read(p).unwrap(),bytes);}
    let ref_file=d.path().join("reference.flac");std::fs::write(&ref_file,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    let next=append_native_references(&dest,r["sha256"].as_str().unwrap(),&[ref_file],false,&AtomicBool::new(false),|_,_|{}).unwrap();
    assert_eq!(next["added"],1);assert_eq!(next["library_count"],3);assert_eq!(serde_json::from_slice::<serde_json::Value>(&std::fs::read(&owner).unwrap()).unwrap()["managed_copy_ledger_sha256"],owner_json["managed_copy_ledger_sha256"]);
}
#[test]
fn first_native_managed_preview_refuses_invalid_roots_stale_or_foreign_authority(){
    use rockdock::itl_constructor::{create_empty_at,preview_owned_managed_default,fill_owned_managed_default_observed,is_native_editable};
    use sha2::{Sha256,Digest};
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Music.itl");let src=d.path().join("source");let media=d.path().join("media");
    std::fs::create_dir(&src).unwrap();std::fs::write(src.join("A.mp3"),include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
    create_empty_at(&dest).unwrap();let empty=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&empty));let root=rockdock::itl::import_experimental(&dest).unwrap();
    for invalid in [&lib.join("media"),&src.join("media"),d.path()]{assert!(preview_owned_managed_default(&src,&dest,&sha,invalid).is_err());assert!(!lib.join("media").exists());assert!(!src.join("media").exists());}
    assert!(preview_owned_managed_default(&src,&dest,"stale",&media).is_err());
    let orphan=media.join("Ajouts-ITL").join(root["Library Persistent ID"].as_str().unwrap()).join("Lot-unknown");std::fs::create_dir_all(&orphan).unwrap();std::fs::write(orphan.join("sentinel"),b"unrelated").unwrap();
    assert!(preview_owned_managed_default(&src,&dest,&sha,&media).is_err());
    let owner=lib.join(".Music.itl.wapititune-edit-owner.json");std::fs::write(&owner,b"foreign owner").unwrap();
    assert!(fill_owned_managed_default_observed(&src,&dest,&sha,&d.path().join("another"),&AtomicBool::new(false),|_,_,_|panic!("scan cannot begin"),|_|panic!("no preview")).is_err());
    assert!(!is_native_editable(&dest));assert_eq!(std::fs::read(&dest).unwrap(),empty);assert_eq!(std::fs::read(&owner).unwrap(),b"foreign owner");assert_eq!(std::fs::read(orphan.join("sentinel")).unwrap(),b"unrelated");
}
#[test]
fn first_native_managed_cancel_scan_and_copy_preserve_exact_empty_artifacts(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_managed_default_observed};
    use sha2::{Sha256,Digest};
    use std::sync::atomic::Ordering;
    let d=TestDir::new();let lib=d.path().join("library");let dest=lib.join("Music.itl");let src=d.path().join("source");let media=d.path().join("media");
    std::fs::create_dir(&src).unwrap();std::fs::write(src.join("A.mp3"),include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(src.join("B.m4a"),include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    create_empty_at(&dest).unwrap();let empty=std::fs::read(&dest).unwrap();let sha=format!("{:x}",Sha256::digest(&empty));let mark=std::fs::read(lib.join(".wapititune-empty-owner.json")).unwrap();
    let names=||{let mut p=std::fs::read_dir(&lib).unwrap().map(|e|e.unwrap().file_name()).collect::<Vec<_>>();p.sort();p};let before=names();
    for phase in ["scan","copy"] {
        let cancel=AtomicBool::new(false);
        assert!(fill_owned_managed_default_observed(&src,&dest,&sha,&media,&cancel,|p,_,_|{if p==phase{cancel.store(true,Ordering::Relaxed)}},|_|Ok(())).is_err());
        assert_eq!(std::fs::read(&dest).unwrap(),empty);assert_eq!(std::fs::read(lib.join(".wapititune-empty-owner.json")).unwrap(),mark);assert_eq!(names(),before);assert!(!media.exists());
    }
}

#[test]
fn native_nonmusic_mp4_guard_preserves_source_and_owned_library(){
    use lofty::{config::WriteOptions,mp4::{Atom,AtomData,AtomIdent,Ilst},tag::TagExt};
    use rockdock::itl_constructor::{append_native_references,append_native_managed,create_empty_at,fill_owned_default,fill_owned_managed_default_observed,scan_to_new_itl};
    use std::fs;
    let d=TestDir::new();let good=d.path().join("music");let bad=d.path().join("nonmusic");fs::create_dir(&good).unwrap();fs::create_dir(&bad).unwrap();
    let fixture=include_bytes!("fixtures/synthetic-silence.m4a");
    let plain=good.join("ordinary.m4a");fs::write(&plain,fixture).unwrap();
    fn write_kind(path:&std::path::Path,data:Vec<AtomData>){
        fs::write(path,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
        let mut ilst=Ilst::new();ilst.replace_atom(Atom::from_collection(AtomIdent::Fourcc(*b"stik"),data).unwrap());
        ilst.save_to_path(path,WriteOptions::default()).unwrap();
    }
    let explicit_music=good.join("music-kind.m4a");write_kind(&explicit_music,vec![AtomData::SignedInteger(1)]);
    let suffix=bad.join("suffix-only.m4b");fs::write(&suffix,fixture).unwrap();
    let book=bad.join("explicit-book.m4a");write_kind(&book,vec![AtomData::SignedInteger(2)]);
    let video=bad.join("explicit-video.m4a");write_kind(&video,vec![AtomData::SignedInteger(9)]);
    let unknown=bad.join("unknown-kind.m4a");write_kind(&unknown,vec![AtomData::SignedInteger(127)]);
    let ambiguous=bad.join("ambiguous-kind.m4a");write_kind(&ambiguous,vec![AtomData::SignedInteger(1),AtomData::SignedInteger(2)]);
    let cancel=AtomicBool::new(false);
    let scan=rockdock::folder::scan_files(&[plain.clone(),explicit_music.clone(),suffix.clone(),book.clone(),video.clone(),unknown.clone(),ambiguous.clone()],&cancel,|_,_|{}).unwrap();
    assert_eq!(scan.imported,7);
    let row=|file:&str|scan.library["Tracks"].as_object().unwrap().values().find(|v|v["Location"].as_str().is_some_and(|s|s.ends_with(file))).unwrap();
    assert_eq!(row("ordinary.m4a")["RockDock MP4 Media Kind"],"absent");
    assert_eq!(row("music-kind.m4a")["RockDock MP4 Media Kind"],1);
    assert_eq!(row("suffix-only.m4b")["RockDock MP4 Media Kind"],"absent");
    assert_eq!(row("explicit-book.m4a")["RockDock MP4 Media Kind"],2);
    assert_eq!(row("explicit-video.m4a")["RockDock MP4 Media Kind"],9);
    assert_eq!(row("unknown-kind.m4a")["RockDock MP4 Media Kind"],127);
    assert_eq!(row("ambiguous-kind.m4a")["RockDock MP4 Media Kind"],"invalid");
    // Read-only scanner continues to recognize every fixture. Native writer
    // refuses the whole unsupported batch; no partial wrong category.
    let management=d.path().join("management");fs::create_dir(&management).unwrap();
    let bad_out=management.join("never-created.itl");
    let err=scan_to_new_itl(&bad,&bad_out,&cancel,|_,_|{}).unwrap_err();
    assert!(err.contains("catégorie MP4 non musicale"),"{err}");assert!(!bad_out.exists());
    let lib=management.join("Native.itl");create_empty_at(&lib).unwrap();
    fill_owned_default(&good,&lib,&cancel,|_,_|{}).unwrap();
    let before=fs::read(&lib).unwrap();let parsed=rockdock::itl::import_experimental(&lib).unwrap();
    assert_eq!(parsed["Tracks"].as_object().unwrap().len(),2);
    let snapshot=||fs::read_dir(&management).unwrap().map(|entry|entry.unwrap().path()).filter(|p|p.is_file()).map(|p|(p.clone(),fs::read(p).unwrap())).collect::<std::collections::BTreeMap<_,_>>();
    let saved=snapshot();let media_root=d.path().join("Wapititune Media");
    for p in [&suffix,&book,&video,&unknown,&ambiguous]{
        let sha={use sha2::{Digest,Sha256};format!("{:x}",Sha256::digest(&before))};
        let source=fs::read(p).unwrap();
        let err=append_native_references(&lib,&sha,&[p.clone()],false,&cancel,|_,_|{}).unwrap_err();
        assert!(err.contains("catégorie MP4 non musicale"),"{err}");
        assert_eq!(fs::read(&lib).unwrap(),before);assert_eq!(fs::read(p).unwrap(),source);
        let err=append_native_managed(&lib,&sha,&[p.clone()],false,&media_root,&cancel,|_,_,_|{}).unwrap_err();
        assert!(err.contains("catégorie MP4 non musicale"),"{err}");assert!(!media_root.exists());
        assert_eq!(snapshot(),saved);assert_eq!(fs::read(p).unwrap(),source);
    }
    let first=d.path().join("initial-management");fs::create_dir(&first).unwrap();
    let empty=first.join("Native.itl");create_empty_at(&empty).unwrap();
    let raw=fs::read(&empty).unwrap();let sha={use sha2::{Digest,Sha256};format!("{:x}",Sha256::digest(&raw))};
    assert!(fill_owned_default(&bad,&empty,&cancel,|_,_|{}).unwrap_err().contains("catégorie MP4 non musicale"));
    let err=fill_owned_managed_default_observed(&bad,&empty,&sha,&media_root,&cancel,|_,_,_|{},|_|Ok(())).unwrap_err();
    assert!(err.contains("catégorie MP4 non musicale"),"{err}");assert!(!media_root.exists());
    assert_eq!(fs::read(&empty).unwrap(),raw);assert!(rockdock::itl_constructor::is_owned_empty(&empty));
}

#[test]
fn ordinary_alac_m4a_remains_native_when_ffmpeg_available(){
    let d=TestDir::new();let src=d.path().join("music");let dest=d.path().join("management");std::fs::create_dir(&src).unwrap();std::fs::create_dir(&dest).unwrap();
    let file=src.join("ordinary-alac.m4a");
    let child=match std::process::Command::new("ffmpeg").args(["-nostdin","-v","error","-threads","1","-f","lavfi","-i","anullsrc=r=44100:cl=stereo","-t","0.1","-c:a","alac"]).arg(&file).status(){
        Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return,
        other=>other.unwrap(),
    };
    assert!(child.success());
    let cancel=AtomicBool::new(false);let scan=rockdock::folder::scan(&src,&cancel,|_,_|{}).unwrap();
    let row=scan.library["Tracks"].as_object().unwrap().values().next().unwrap();
    assert_eq!(row["RockDock MP4 Codec"],"ALAC");assert_eq!(row["RockDock MP4 Media Kind"],"absent");
    let original=std::fs::read(&file).unwrap();let output=dest.join("Native.itl");
    rockdock::itl_constructor::scan_to_new_itl(&src,&output,&cancel,|_,_|{}).unwrap();
    let lib=rockdock::itl::import_experimental(&output).unwrap();
    let row=lib["Tracks"].as_object().unwrap().values().next().unwrap();
    assert_eq!(row["Kind"],"Apple Lossless audio file");assert_eq!(std::fs::read(&file).unwrap(),original);
}

#[test]
fn native_undo_new_ordinary_edit_exact_one_step_and_recovery(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default,edit_native_candidate,preview_native_undo,apply_reviewed_native_undo,NativeEdit};
    use sha2::{Sha256,Digest};
    let d=TestDir::new();let src=d.path().join("source");let lib=d.path().join("library");let dest=lib.join("Music.itl");
    std::fs::create_dir(&src).unwrap();let a=src.join("A.mp3");let b=src.join("B.m4a");std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    let orig=[std::fs::read(&a).unwrap(),std::fs::read(&b).unwrap()];create_empty_at(&dest).unwrap();fill_owned_default(&src,&dest,&AtomicBool::new(false),|_,_|{}).unwrap();
    let sha=|p:&std::path::Path|format!("{:x}",Sha256::digest(std::fs::read(p).unwrap()));
    let sha0=sha(&dest);assert!(preview_native_undo(&dest,&sha0).is_err(),"old first-fill never guesses a backup");
    let p=rockdock::itl::import_experimental(&dest).unwrap();let ids=p["Tracks"].as_object().unwrap().values().map(|v|v["Track ID"].as_u64().unwrap() as u32).collect::<Vec<_>>();
    let r=edit_native_candidate(&dest,&sha0,NativeEdit::CreatePlaylist{name:"Synthetic A-B-A".into(),members:vec![ids[0],ids[1],ids[0]]}).unwrap();assert_eq!(r["undo_available"],true);
    let first=std::fs::read(&dest).unwrap();let first_sha=sha(&dest);let mark=lib.join(".Music.itl.wapititune-edit-owner.json");let first_mark=std::fs::read(&mark).unwrap();
    let next=edit_native_candidate(&dest,&first_sha,NativeEdit::TrackMetadata{ids:ids.clone(),patch:serde_json::json!({"Genre":"Fictitious","Comments":"Reviewed"})}).unwrap();
    assert_eq!(next["undo_available"],true);let current=std::fs::read(&dest).unwrap();let current_mark=std::fs::read(&mark).unwrap();let current_sha=sha(&dest);let preview=preview_native_undo(&dest,&current_sha).unwrap();
    assert_eq!(preview["action"],"track-metadata");assert_eq!(preview["previous_sha256"],first_sha);assert_eq!(preview["media_unchanged"],true);
    let token=preview["review_token"].as_str().unwrap();assert!(apply_reviewed_native_undo(&dest,&current_sha,token,false,&AtomicBool::new(false)).is_err());
    assert!(apply_reviewed_native_undo(&dest,&current_sha,token,true,&AtomicBool::new(true)).is_err());assert!(apply_reviewed_native_undo(&dest,&current_sha,"stale",true,&AtomicBool::new(false)).is_err());
    assert_eq!(std::fs::read(&dest).unwrap(),current);assert_eq!(std::fs::read(&mark).unwrap(),current_mark);
    let result=apply_reviewed_native_undo(&dest,&current_sha,token,true,&AtomicBool::new(false)).unwrap();
    assert_eq!(result["sha256"],first_sha);assert_eq!(std::fs::read(&dest).unwrap(),first);assert_eq!(std::fs::read(&mark).unwrap(),first_mark);
    assert_eq!(std::fs::read(result["redo_backup"].as_str().unwrap()).unwrap(),current);assert_eq!(std::fs::read(result["redo_marker_backup"].as_str().unwrap()).unwrap(),current_mark);
    let p=rockdock::itl::import_experimental(&dest).unwrap();let list=p["Playlists"].as_array().unwrap().iter().find(|v|v["Name"]=="Synthetic A-B-A").unwrap();assert_eq!(list["Playlist Items"][0],list["Playlist Items"][2]);assert_ne!(list["Playlist Items"][0],list["Playlist Items"][1]);
    assert!(preview_native_undo(&dest,&first_sha).is_err(),"restored SHA has new inode; not a hidden undo chain");
    assert_eq!(std::fs::read(&a).unwrap(),orig[0]);assert_eq!(std::fs::read(&b).unwrap(),orig[1]);
}

#[test]
fn native_undo_schema2_exact_provenance_and_refuses_copy_or_corrupt_receipts(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_managed_default_observed,edit_native_candidate,preview_native_undo,apply_reviewed_native_undo,NativeEdit};
    use sha2::{Sha256,Digest};
    let d=TestDir::new();let src=d.path().join("source");let lib=d.path().join("library");let dest=lib.join("Music.itl");let media=d.path().join("media");
    std::fs::create_dir(&src).unwrap();let a=src.join("A.mp3");let b=src.join("B.m4a");std::fs::write(&a,include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();std::fs::write(&b,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    create_empty_at(&dest).unwrap();let sha=|p:&std::path::Path|format!("{:x}",Sha256::digest(std::fs::read(p).unwrap()));let hash=sha(&dest);
    let filled=fill_owned_managed_default_observed(&src,&dest,&hash,&media,&AtomicBool::new(false),|_,_,_|{},|_|Ok(())).unwrap();let initial=sha(&dest);assert_eq!(filled["sha256"],initial);assert!(preview_native_undo(&dest,&initial).is_err(),"do not undo first managed fill");
    let initial_raw=std::fs::read(&dest).unwrap();let mark=lib.join(".Music.itl.wapititune-edit-owner.json");let initial_mark=std::fs::read(&mark).unwrap();let m:serde_json::Value=serde_json::from_slice(&initial_mark).unwrap();let ledger=lib.join(format!(".Music.itl.wapititune-copy-{}.json",m["managed_copy_ledger_sha256"].as_str().unwrap()));let ledger_bytes=std::fs::read(&ledger).unwrap();
    let proof:serde_json::Value=serde_json::from_slice(&ledger_bytes).unwrap();let copies=proof["entries"].as_array().unwrap().iter().map(|e|{let p=rockdock::catalog::decode_local_file_uri(e["copy_uri"].as_str().unwrap()).unwrap();let bytes=std::fs::read(&p).unwrap();(p,bytes)}).collect::<Vec<_>>();
    let p=rockdock::itl::import_experimental(&dest).unwrap();let ids=p["Tracks"].as_object().unwrap().values().map(|v|v["Track ID"].as_u64().unwrap() as u32).collect::<Vec<_>>();
    let r=edit_native_candidate(&dest,&initial,NativeEdit::CreatePlaylist{name:"Synthetic managed A-B-A".into(),members:vec![ids[0],ids[1],ids[0]]}).unwrap();assert_eq!(r["undo_available"],true);
    let cur=sha(&dest);let review=preview_native_undo(&dest,&cur).unwrap();let token=review["review_token"].as_str().unwrap();
    let cur_raw=std::fs::read(&dest).unwrap();let cur_marker=std::fs::read(&mark).unwrap();
    let receipt=lib.join(format!(".Music.itl.wapititune-undo-{cur}.json"));let previous=std::path::PathBuf::from(r["backup"].as_str().unwrap());let previous_mark=std::path::PathBuf::from(r["previous_marker_backup"].as_str().unwrap());
    for p in [&receipt,&previous,&previous_mark,&ledger,&mark]{
        let old=std::fs::read(p).unwrap();std::fs::write(p,b"corrupt").unwrap();
        assert!(preview_native_undo(&dest,&cur).is_err());assert!(apply_reviewed_native_undo(&dest,&cur,token,true,&AtomicBool::new(false)).is_err());assert_eq!(std::fs::read(&dest).unwrap(),cur_raw);
        std::fs::write(p,old).unwrap();
    }
    let moved=receipt.with_extension("hidden");std::fs::rename(&receipt,&moved).unwrap();assert!(preview_native_undo(&dest,&cur).is_err());std::fs::rename(&moved,&receipt).unwrap();
    // Syntactically valid receipt tamper cannot change the action or select
    // another backup, because the exact owner inode binds the receipt digest.
    let receipt_raw=std::fs::read(&receipt).unwrap();let mut altered:serde_json::Value=serde_json::from_slice(&receipt_raw).unwrap();altered["detail"]=serde_json::json!("A different action");
    std::fs::write(&receipt,serde_json::to_vec(&altered).unwrap()).unwrap();assert!(preview_native_undo(&dest,&cur).is_err());std::fs::write(&receipt,&receipt_raw).unwrap();
    use std::os::fd::AsRawFd;
    let fd=std::fs::File::open(&mark).unwrap();let key=b"user.wapititune.undo-receipt-sha256\0";let digest=sha(&receipt);
    assert_eq!(unsafe{libc::fremovexattr(fd.as_raw_fd(),key.as_ptr().cast())},0);
    assert!(preview_native_undo(&dest,&cur).is_err());assert!(apply_reviewed_native_undo(&dest,&cur,token,true,&AtomicBool::new(false)).is_err());
    assert_eq!(unsafe{libc::fsetxattr(fd.as_raw_fd(),key.as_ptr().cast(),digest.as_ptr().cast(),digest.len(),libc::XATTR_CREATE)},0);
    drop(fd);assert_eq!(std::fs::read(&mark).unwrap(),cur_marker);
    let refreshed=preview_native_undo(&dest,&cur).unwrap();let result=apply_reviewed_native_undo(&dest,&cur,refreshed["review_token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap();
    assert_eq!(result["sha256"],initial);assert_eq!(std::fs::read(&dest).unwrap(),initial_raw);assert_eq!(std::fs::read(&mark).unwrap(),initial_mark);assert_eq!(std::fs::read(&ledger).unwrap(),ledger_bytes);for(p,raw)in copies{assert_eq!(std::fs::read(p).unwrap(),raw)}
}

#[test]
fn verified_aac_book_actual_initial_append_and_managed_if_supplied(){
    use rockdock::itl_constructor::{append_native_references,append_native_managed,create_empty_at,fill_owned_default,fill_owned_managed_default_observed,scan_to_new_itl,edit_native_candidate,NativeEdit};
    use sha2::{Digest,Sha256};
    use std::fs;
    let Ok(dir)=std::env::var("WAPITITUNE_BOOK_ORACLE_DIR")else{return};
    let oracle=std::path::Path::new(&dir);
    let d=TestDir::new();let music=d.path().join("music");let books=d.path().join("books");let mixed=d.path().join("mixed");
    let management=d.path().join("management");let own=d.path().join("owned");let own_copy=d.path().join("owned-copy");
    for path in [&music,&books,&mixed,&management,&own,&own_copy]{fs::create_dir(path).unwrap();}
    // Only generated silent files, from our exact verified offline iTunes lab.
    for (name,bytes) in [("a.mp3",include_bytes!("fixtures/synthetic-silence.mp3").as_slice()),("b.flac",include_bytes!("fixtures/synthetic-silence.flac").as_slice())]{
        fs::write(music.join(name),bytes).unwrap();fs::write(mixed.join(name),bytes).unwrap();
    }
    for name in ["bm2.m4b","bs2.m4b"]{fs::copy(oracle.join(name),books.join(name)).unwrap();fs::copy(oracle.join(name),mixed.join(name)).unwrap();}
    let source_hashes=||[&music,&books,&mixed].into_iter().flat_map(|dir|fs::read_dir(dir).unwrap()).map(|e|e.unwrap().path()).map(|p|(p.clone(),fs::read(p).unwrap())).collect::<std::collections::BTreeMap<_,_>>();
    let originals=source_hashes();let cancel=AtomicBool::new(false);
    let verify=|path:&std::path::Path,source_book_count:usize,music_count:usize|{
        let lib=rockdock::itl::import_experimental(path).unwrap();
        let rows=lib["Tracks"].as_object().unwrap();
        let ids=|ord:usize|lib["Playlists"][ord]["Playlist Items"].as_array().unwrap().iter().map(|e|e["Track ID"].as_u64().unwrap().to_string()).collect::<Vec<_>>();
        let music_ids=ids(2);let books_ids=ids(12);
        assert_eq!(music_ids.len(),music_count);assert_eq!(books_ids.len(),source_book_count);
        assert_eq!(ids(0).len(),music_count+source_book_count);assert_eq!(ids(1),music_ids);assert!(music_ids.iter().all(|id|!books_ids.contains(id)));
        for id in books_ids{
            let row=&rows[&id];assert_eq!(row["Kind"],"AAC audio file");assert_eq!(row["RockDock ITL Inferred Category"],"audiobooks");assert_eq!(row["Artist"],"Fictional Reader");assert_eq!(row["Album"],"Fictional Volume");
            if row["Name"]=="Explicit bm Audiobook"{assert_eq!(row["Sample Rate"],22050);assert_eq!(row["Total Time"],2000);assert_eq!(row["Bit Rate"],0);assert_eq!(row["Track Number"],1);}
            else{assert_eq!(row["Name"],"Explicit bs Audiobook");assert_eq!(row["Sample Rate"],48000);assert_eq!(row["Total Time"],3000);assert_eq!(row["Bit Rate"],2);assert_eq!(row["Track Number"],2);}
        }
        lib
    };
    let initial=management.join("Initial.itl");
    scan_to_new_itl(&mixed,&initial,&cancel,|_,_|{}).unwrap();verify(&initial,2,2);
    assert!(rockdock::itl_constructor::is_native_editable(&initial));
    let lib=own.join("Native.itl");create_empty_at(&lib).unwrap();fill_owned_default(&music,&lib,&cancel,|_,_|{}).unwrap();
    let before=verify(&lib,0,2);
    let ids=before["Playlists"][2]["Playlist Items"].as_array().unwrap().iter().map(|e|e["Track ID"].as_u64().unwrap() as u32).collect::<Vec<_>>();
    let report=edit_native_candidate(&lib,&format!("{:x}",Sha256::digest(fs::read(&lib).unwrap())),NativeEdit::CreatePlaylist{name:"Preserve A B A".into(),members:vec![ids[0],ids[1],ids[0]]}).unwrap();
    let list_pid=report["playlist_pid"].clone();
    let copy_media=d.path().join("Referenced Media");
    let added=append_native_references(&lib,report["sha256"].as_str().unwrap(),&[books.join("bm2.m4b")],false,&cancel,|_,_|{}).unwrap();
    assert_eq!(added["added"],1);verify(&lib,1,2);
    let added=append_native_managed(&lib,added["sha256"].as_str().unwrap(),&[books.join("bs2.m4b")],false,&copy_media,&cancel,|_,_,_|{}).unwrap();
    assert_eq!(added["added"],1);let after=verify(&lib,2,2);
    for (id,row) in before["Tracks"].as_object().unwrap(){assert_eq!(&after["Tracks"][id],row);}
    let list=after["Playlists"].as_array().unwrap().iter().find(|v|v["Playlist Persistent ID"]==list_pid).unwrap();
    assert_eq!(list["Playlist Items"],serde_json::json!([{"Track ID":ids[0]},{"Track ID":ids[1]},{"Track ID":ids[0]}]));
    let copy=after["Tracks"].as_object().unwrap().values().find(|r|r["Name"]=="Explicit bs Audiobook").unwrap();
    let copied=rockdock::catalog::decode_local_file_uri(copy["Location"].as_str().unwrap()).unwrap();
    assert!(copied.starts_with(&copy_media));assert_eq!(fs::read(copied).unwrap(),fs::read(books.join("bs2.m4b")).unwrap());
    // Mixed graph association changes are deliberately not generalized.
    let stable=fs::read(&lib).unwrap();let sha=added["sha256"].as_str().unwrap();
    assert!(edit_native_candidate(&lib,sha,NativeEdit::TrackMetadata{ids:vec![ids[0]],patch:serde_json::json!({"Artist":"New author"})}).is_err());assert_eq!(fs::read(&lib).unwrap(),stable);
    let initial_copy=own_copy.join("Native.itl");create_empty_at(&initial_copy).unwrap();
    let copy_root=d.path().join("Initial Managed Media");let empty_sha=format!("{:x}",Sha256::digest(fs::read(&initial_copy).unwrap()));
    let result=fill_owned_managed_default_observed(&mixed,&initial_copy,&empty_sha,&copy_root,&cancel,|_,_,_|{},|_|Ok(())).unwrap();assert_eq!(result["added"],4);verify(&initial_copy,2,2);
    assert_eq!(source_hashes(),originals);
}

#[test]
fn verified_aac_book_source_race_and_unsupported_profile_if_supplied(){
    use rockdock::itl_constructor::{append_native_references,create_empty_at,fill_owned_default,fill_owned_default_observed,scan_to_new_itl};
    use sha2::{Digest,Sha256};use std::{fs,io::Write,sync::atomic::Ordering};
    let Ok(dir)=std::env::var("WAPITITUNE_BOOK_ORACLE_DIR")else{return};let oracle=std::path::Path::new(&dir);
    let d=TestDir::new();let books=d.path().join("books");let music=d.path().join("music");let management=d.path().join("management");
    for path in [&books,&music,&management]{fs::create_dir(path).unwrap();}
    fs::copy(oracle.join("bm2.m4b"),books.join("book.m4b")).unwrap();
    fs::write(music.join("song.mp3"),include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
    let file=books.join("book.m4b");let raw=fs::read(&file).unwrap();let cancel=AtomicBool::new(false);
    let empty=management.join("Native.itl");create_empty_at(&empty).unwrap();let before=fs::read(&empty).unwrap();
    let changed=AtomicBool::new(false);
    let e=fill_owned_default_observed(&books,&empty,&cancel,|_,_|{},|row|{
        if row.is_none()&&!changed.swap(true,Ordering::Relaxed){fs::OpenOptions::new().append(true).open(&file).unwrap().write_all(b"race").unwrap();}
        Ok(())
    }).unwrap_err();assert!(changed.load(Ordering::Relaxed));assert!(e.contains("Audiobook source changed"),"{e}");
    assert_eq!(fs::read(&empty).unwrap(),before);assert!(rockdock::itl_constructor::is_owned_empty(&empty));
    fs::write(&file,&raw).unwrap();fill_owned_default(&music,&empty,&cancel,|_,_|{}).unwrap();
    let before=fs::read(&empty).unwrap();let sha=format!("{:x}",Sha256::digest(&before));let changed=AtomicBool::new(false);
    let e=append_native_references(&empty,&sha,&[file.clone()],false,&cancel,|a,b|{
        if a>=1&&b>=1&&!changed.swap(true,Ordering::Relaxed){fs::OpenOptions::new().append(true).open(&file).unwrap().write_all(b"race").unwrap();}
    }).unwrap_err();assert!(changed.load(Ordering::Relaxed));assert_eq!(fs::read(&empty).unwrap(),before);assert!(e.contains("changed")||e.contains("non musicale")||e.contains("no ITL"),"{e}");
    // Suffix only, absent edit list, valid timing but absent album/author all
    // remain read-only. No output for a batch containing unsupported books.
    fs::remove_file(&file).unwrap();
    for n in ["bm.m4b","qd.m4b","qa.m4b"]{fs::copy(oracle.join(n),books.join(n)).unwrap();}
    let out=management.join("invalid.itl");
    assert!(scan_to_new_itl(&books,&out,&cancel,|_,_|{}).unwrap_err().contains("catégorie MP4 non musicale"));assert!(!out.exists());
}

#[test]
fn editable_copy_in_separate_folder_preserves_absolute_external_media(){
    use rockdock::{itl,media_map::Rule,catalog,itl_constructor::create_native_editable_copy};
    let d=TestDir::new();let source_dir=d.path().join("original library");let new_dir=d.path().join("Wapititune");let media=d.path().join("iTunes Media");
    for p in [&source_dir,&new_dir,&media]{std::fs::create_dir(p).unwrap();}
    let source=source_dir.join("old.itl");let copy=new_dir.join("new.itl");
    let f=media.join("Été 100%.mp3");let g=media.join("B.flac");
    std::fs::write(&f,[0u8;123]).unwrap();std::fs::write(&g,[0u8;456]).unwrap();
    let mut spec=candidate();
    for (t,p) in spec.tracks.iter_mut().zip([&f,&g]){
        t.native_path=p.to_str().unwrap().to_owned();
        let mut uri=String::from("file://localhost");
        use std::fmt::Write;
        for b in t.native_path.bytes(){if b.is_ascii_alphanumeric()||b"/-_.~".contains(&b){uri.push(b as char)}else{write!(&mut uri,"%{b:02X}").unwrap()}}
        t.location=uri;
    }
    write_new_candidate(&spec,&source).unwrap();
    let before=std::fs::read(&source).unwrap();
    create_native_editable_copy(&source,&copy).unwrap();
    assert_eq!(std::fs::read(&copy).unwrap(),before);
    let index=itl::direct_index(&copy,&d.path().join("cache"),&[] as &[Rule],&AtomicBool::new(false)).unwrap();
    assert_eq!(index["native_editable"],true);
    let idx=std::path::Path::new(index["catalog"].as_str().unwrap());
    let projection=itl::import_experimental(&copy).unwrap();
    for (id,row) in projection["Tracks"].as_object().unwrap(){
        let wanted=if row["Name"]=="Piste fictive é"{&f}else{&g};
        assert_eq!(&catalog::decode_local_file_uri(&catalog::media_uri(idx,id).unwrap()).unwrap(),wanted);
    }
    assert_eq!(std::fs::read(&source).unwrap(),before);
    assert_eq!(std::fs::read(&f).unwrap(),vec![0u8;123]);assert_eq!(std::fs::read(&g).unwrap(),vec![0u8;456]);
    assert_eq!(std::fs::read_dir(&media).unwrap().count(),2);
}
