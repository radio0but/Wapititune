// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::catalog::*;
use serde_json::{Value,json};
use std::{fs,path::PathBuf};
struct Lab(PathBuf);
impl Lab {
    fn new()->Self{let path=std::env::temp_dir().join(format!("rockdock-removal-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&path).unwrap();Self(path)}
}
impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn ids(rows:&Value)->Vec<&str>{rows["rows"].as_array().unwrap().iter().map(|r|r["track_id"].as_str().unwrap()).collect()}
fn list_ids(raw:&Value)->Vec<u64>{raw["Playlist Items"].as_array().unwrap().iter().map(|r|r["Track ID"].as_u64().unwrap()).collect()}
fn fixture(lab:&Lab)->(PathBuf,Value,PathBuf){
    let media=lab.0.join("sentinel.mp3");fs::write(&media,b"only presence sentinel, not audio").unwrap();
    let library=json!({"Library Persistent ID":"1234567890ABCDEF","Tracks":{
        "1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Copper A","Artist":"Fictif A","Album":"Album A","Genre":"Rock","Total Time":1000,"Location":format!("file://{}",media.display())},
        "2":{"Track ID":2,"Persistent ID":"0000000000000002","Name":"Tin B","Artist":"Fictif B","Album":"Album B","Genre":"Jazz","Total Time":2000},
        "3":{"Track ID":3,"Persistent ID":"0000000000000003","Name":"Zinc C","Artist":"Fictif C","Album":"Album C","Genre":"Rock","Total Time":3000}
    },"Playlists":[
      {"Name":"Parent","Playlist Persistent ID":"ABCDEF0100000000","Folder":true},
      {"Name":"Imported","Playlist Persistent ID":"ABCDEF0100000001","Parent Persistent ID":"ABCDEF0100000000","Playlist Items":[{"Track ID":1,"Extra":"first"},{"Track ID":2},{"Track ID":1,"Extra":"again"},{"Track ID":3},{"Track ID":99}]}
    ]});
    let db=lab.0.join("copy.sqlite");build_catalog(&library,&db).unwrap();(db,library,media)
}
#[test]
fn removal_hides_all_active_views_preserves_originals_and_undo(){
    let lab=Lab::new();let(db,lib,media)=fixture(&lab);
    let local=create_local_playlist(&db,"Local",&["1".into(),"2".into(),"1".into(),"3".into()]).unwrap();
    let smart=create_local_smart_playlist(&db,"Rock","",serde_json::from_value(json!({"match_all":true,"rules":[{"field":"genre","operator":"equals","value":"Rock"}]})).unwrap()).unwrap();
    let baseline=export_library(&db).unwrap();let raw_hash=fs::read(&db).unwrap();let before_media=fs::read(&media).unwrap();
    let chosen=vec!["1".into(),"1".into()];let review=preview_track_removal(&db,&chosen).unwrap();
    assert_eq!(review["count"],1);assert_eq!(review["affected_lists"],3);assert_eq!(review["affected_occurrences"],5);assert_eq!(fs::read(&db).unwrap(),raw_hash);
    assert!(remove_library_tracks(&db,&chosen,"stale").is_err());assert_eq!(fs::read(&db).unwrap(),raw_hash);
    assert_eq!(remove_library_tracks(&db,&chosen,review["token"].as_str().unwrap()).unwrap(),1);
    assert_eq!(ids(&page(&db,100,0,"").unwrap()),vec!["2","3"]);
    assert_eq!(page(&db,100,0,"Copper").unwrap()["library_count"],0);
    assert_eq!(facets(&db,"artists",100,0,"").unwrap()["count"],2);
    assert_eq!(column_groups(&db,"artist",&Default::default(),100,0,"").unwrap()["count"],2);
    assert_eq!(artist_detail(&db,"Fictif A",0,100).unwrap()["album_count"],0);
    let imported=playlist_page(&db,1,100,0,"").unwrap();assert_eq!(ids(&imported),vec!["2","3","99"]);assert_eq!(imported["rows"][0]["position"],"1");
    assert_eq!(ids(&playlist_page(&db,local,100,0,"").unwrap()),vec!["2","3"]);
    assert_eq!(ids(&playlist_page(&db,smart,100,0,"").unwrap()),vec!["3"]);
    assert_eq!(playlist_summary(&db,1).unwrap()["member_count"],3);
    let library=export_library(&db).unwrap();assert!(library["Tracks"].get("1").is_none());assert_eq!(list_ids(&library["Playlists"][1]),vec![2,3,99]);assert_eq!(library["Playlists"][1]["Parent Persistent ID"],lib["Playlists"][1]["Parent Persistent ID"]);
    assert!(export_playlist(&db,1).is_err());let out=export_playlist(&db,local).unwrap();assert_eq!(list_ids(&out["Playlists"][0]),vec![2,3]);
    assert!(media_uri(&db,"1").is_err());assert!(track_metadata(&db,"1").is_err());assert!(artwork_data_uri(&db,"1").is_err());assert!(playback_bookmark_row(&db,"1").is_err());
    assert!(edit_track_metadata(&db,&chosen,&json!({"Name":"No"})).is_err());
    assert!(edit_playlist(&db,local,PlaylistEdit::Append("1".into())).is_err());
    let occurrence=playback_occurrences(&db,Some(local),None,false,&Default::default(),"default",false,"").unwrap();assert_eq!(occurrence.iter().map(|o|o.track_id.as_str()).collect::<Vec<_>>(),vec!["2","3"]);
    let p=music_selection_preview(&db,&MusicSelection{all:true,playlists:vec![local],facets:vec![]}).unwrap();assert_eq!(p["unique_tracks"],2);assert_eq!(p["playlist_member_count"],6);let selected=music_selection_preview(&db,&MusicSelection{all:false,playlists:vec![local],facets:vec![]}).unwrap();assert_eq!(selected["playlist_member_count"],2);
    assert_eq!(last_track_removal(&db).unwrap().unwrap().1,1);let batch=last_track_removal(&db).unwrap().unwrap().0;
    assert!(undo_track_removal(&db,batch+1).is_err());assert_eq!(undo_track_removal(&db,batch).unwrap(),1);assert_eq!(last_track_removal(&db).unwrap(),None);
    assert_eq!(export_library(&db).unwrap(),baseline);assert_eq!(fs::read(&media).unwrap(),before_media);
}
#[test]
fn stale_playlist_and_metadata_review_then_multi_batch_undo(){
    let lab=Lab::new();let(db,_,_)=fixture(&lab);
    let choose=vec!["1".into()];let first=preview_track_removal(&db,&choose).unwrap();
    edit_playlist(&db,1,PlaylistEdit::Rename("Changed".into())).unwrap();assert!(remove_library_tracks(&db,&choose,first["token"].as_str().unwrap()).is_err());
    let second=preview_track_removal(&db,&choose).unwrap();edit_track_metadata(&db,&choose,&json!({"Name":"Copper edited"})).unwrap();assert!(remove_library_tracks(&db,&choose,second["token"].as_str().unwrap()).is_err());
    let fresh=preview_track_removal(&db,&choose).unwrap();remove_library_tracks(&db,&choose,fresh["token"].as_str().unwrap()).unwrap();let batch1=last_track_removal(&db).unwrap().unwrap().0;
    edit_playlist(&db,1,PlaylistEdit::MoveMany{members:vec![PlaylistOccurrence{position:3,expected_track:"3".into()}],direction:-1,expected_revision:1}).unwrap();
    assert_eq!(ids(&playlist_page(&db,1,100,0,"").unwrap()),vec!["3","2","99"]);
    let other=vec!["2".into()];let fresh=preview_track_removal(&db,&other).unwrap();remove_library_tracks(&db,&other,fresh["token"].as_str().unwrap()).unwrap();let batch2=last_track_removal(&db).unwrap().unwrap().0;assert!(batch2>batch1);
    assert!(undo_track_removal(&db,batch1).is_err());undo_track_removal(&db,batch2).unwrap();undo_track_removal(&db,batch1).unwrap();
    let exported=export_library(&db).unwrap();assert_eq!(exported["Tracks"]["1"]["Name"],"Copper edited");assert_eq!(list_ids(&exported["Playlists"][1]),vec![1,3,1,2,99]);assert_eq!(exported["Playlists"][1]["Playlist Items"][2]["Extra"],"again");assert_eq!(exported["Playlists"][1]["Name"],"Changed");
    assert!(preview_track_removal(&db,&["99".into()]).is_err());
}
#[test]
fn cancelled_removal_duplicate_append_and_reserved_hidden_path(){
    use std::sync::atomic::AtomicBool;
    let lab=Lab::new();let(db,lib,media)=fixture(&lab);let before=fs::read(&db).unwrap();
    let ids=vec!["1".into()];let report=preview_track_removal(&db,&ids).unwrap();let token=report["token"].as_str().unwrap();let cancelled=AtomicBool::new(true);
    assert!(preview_track_removal_cancellable(&db,&ids,&cancelled).is_err());assert!(remove_library_tracks_cancellable(&db,&ids,token,&cancelled).is_err());assert_eq!(fs::read(&db).unwrap(),before);
    remove_library_tracks(&db,&ids,token).unwrap();let batch=last_track_removal(&db).unwrap().unwrap().0;let removed=fs::read(&db).unwrap();
    assert!(undo_track_removal_cancellable(&db,batch,&cancelled).is_err());assert_eq!(fs::read(&db).unwrap(),removed);
    let imported=json!({"Tracks":{"1":lib["Tracks"]["1"]}});let add=append_media_references(&db,&imported,&AtomicBool::new(false)).unwrap();assert_eq!(add["added"],0);assert_eq!(add["duplicates"],1);assert_eq!(add["library_count"],2);
    assert_eq!(ids_from_catalog(&db),vec!["2","3"]);
    // A different legacy reference must not steal the path reserved by the withdrawn title.
    let path_db=lab.0.join("path-reserved.sqlite");let mut path_lib=lib.clone();path_lib["Tracks"]["2"]["Location"]=json!("C:/Old/sentinel.mp3");build_catalog(&path_lib,&path_db).unwrap();
    let report=preview_track_removal(&path_db,&ids).unwrap();remove_library_tracks(&path_db,&ids,report["token"].as_str().unwrap()).unwrap();
    let rule=rockdock::media_map::Rule{source:"C:/Old".into(),destination:lab.0.clone()};let rules=[rule];let cancel=AtomicBool::new(false);
    let location=preview_location_mapping(&path_db,&rules,&cancel,|_,_|{}).unwrap();
    assert_eq!(location["counts"]["protected_removed_track"],1);assert_eq!(location["counts"]["target_collision"],1);assert_eq!(location["can_apply"],false);
    assert!(apply_location_mapping(&path_db,&rules,location["token"].as_str().unwrap(),false,&cancel,|_,_|{}).is_err());
    assert_eq!(fs::read(media).unwrap(),b"only presence sentinel, not audio");
}
fn ids_from_catalog(db:&std::path::Path)->Vec<String>{ids(&page(db,100,0,"").unwrap()).into_iter().map(str::to_owned).collect()}
#[test]
fn standalone_xml_does_not_resurrect_withdrawn_or_disambiguate_duplicate_pid(){
    let lab=Lab::new();let(db,lib,_)=fixture(&lab);let source=lab.0.join("standalone.xml");
    let payload=json!({"Library Persistent ID":lib["Library Persistent ID"],"Tracks":{"1":lib["Tracks"]["1"]},"Playlists":[{"Name":"External","Playlist Persistent ID":"ABCDEF010000000A","Playlist Items":[{"Track ID":1}]}]});
    rockdock::export::write_xml_new(&payload,&source).unwrap();let bytes=fs::read(&source).unwrap();let fresh=preview_playlist_import(&db,&source).unwrap();assert_eq!(fresh["eligible"],true);
    let choice=vec!["1".into()];let preview=preview_track_removal(&db,&choice).unwrap();remove_library_tracks(&db,&choice,preview["token"].as_str().unwrap()).unwrap();
    let blocked=preview_playlist_import(&db,&source).unwrap();assert_eq!(blocked["eligible"],false);assert_eq!(blocked["rows"][0]["status"],"host_track_removed");assert!(apply_playlist_import(&db,&source,fresh["review_token"].as_str().unwrap(),false).is_err());
    let duplicate=lab.0.join("duplicate.sqlite");let mut dup=lib.clone();dup["Tracks"]["3"]["Persistent ID"]=lib["Tracks"]["1"]["Persistent ID"].clone();build_catalog(&dup,&duplicate).unwrap();
    let p=preview_track_removal(&duplicate,&["3".into()]).unwrap();remove_library_tracks(&duplicate,&["3".into()],p["token"].as_str().unwrap()).unwrap();
    let blocked=preview_playlist_import(&duplicate,&source).unwrap();assert_eq!(blocked["rows"][0]["status"],"ambiguous_host_pid");assert_eq!(blocked["eligible"],false);assert_eq!(fs::read(source).unwrap(),bytes);
}
