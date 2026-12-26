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
