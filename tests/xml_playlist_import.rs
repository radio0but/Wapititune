// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog,export};
use serde_json::{json,Value};
use std::{fs,path::Path};
fn track(id:u64,pid:&str,title:&str)->Value{json!({"Track ID":id,"Persistent ID":pid,"Name":title,"Artist":"Fictif","Album":"Album","Total Time":12345,"Track Number":1})}
const LIB:&str="1122334455667788";
const PID_A:&str="000000000000000A";
const PID_B:&str="000000000000000B";
fn fixture()->(Value,Value){
    let host=json!({"Library Persistent ID":LIB,"Tracks":{"10":track(10,PID_A,"Étoile"),"20":track(20,PID_B,"Deux")},
        "Playlists":[{"Name":"Voyage","Playlist Persistent ID":"00000000000000F1","Playlist Items":[{"Track ID":20}]}]});
    let source=json!({"Library Persistent ID":LIB,"Tracks":{"100":track(100,PID_A,"Étoile"),"200":track(200,PID_B,"Deux")},
        "Playlists":[{"Name":"Voyage","Playlist Persistent ID":"00000000000000F2","Playlist Items":[{"Track ID":100,"Original Note":"first"},{"Track ID":200},{"Track ID":100,"Original Note":"repeat"}]}]});
    (host,source)
}
fn token(v:&Value)->&str{v["review_token"].as_str().unwrap()}
#[test]
fn xml_import_preview_apply_replay_and_provenance(){
    let d=std::env::temp_dir().join(format!("rockdock-xml-transfer-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let db=d.join("host.db");let src=d.join("source.xml");let (host,source)=fixture();
    catalog::build_catalog(&host,&db).unwrap();export::write_xml_new(&source,&src).unwrap();
    let before=fs::read(&src).unwrap();let db_before=fs::read(&db).unwrap();
    let report=catalog::preview_playlist_import(&db,&src).unwrap();assert_eq!(report["eligible"],true);assert_eq!(report["matching"],3);assert_eq!(report["duplicate_names"],1);
    assert_eq!(fs::read(&db).unwrap(),db_before);
    assert!(catalog::apply_playlist_import(&db,&src,token(&report),false).is_err());
    let ordinal=catalog::apply_playlist_import(&db,&src,token(&report),true).unwrap();
    assert_eq!(ordinal,1);assert_eq!(catalog::apply_playlist_import(&db,&src,token(&report),true).unwrap(),ordinal);
    let result=catalog::export_library(&db).unwrap();
    assert_eq!(result["Tracks"],host["Tracks"]);assert_eq!(result["Playlists"][0],host["Playlists"][0]);
    assert_ne!(result["Playlists"][1]["Playlist Persistent ID"],source["Playlists"][0]["Playlist Persistent ID"]);
    assert_eq!(result["Playlists"][1]["Name"],"Voyage");
    assert_eq!(result["Playlists"][1]["Playlist Items"],json!([{"Track ID":10,"Original Note":"first"},{"Track ID":20},{"Track ID":10,"Original Note":"repeat"}]));
    catalog::edit_playlist(&db,ordinal,catalog::PlaylistEdit::Move{from:2,to:0,expected_track:"10".into()}).unwrap();
    assert_eq!(catalog::export_playlist(&db,ordinal).unwrap()["Playlists"][0]["Playlist Items"][0]["Original Note"],"repeat");
    assert_eq!(fs::read(&src).unwrap(),before);
    catalog::edit_playlist(&db,ordinal,catalog::PlaylistEdit::Delete).unwrap();
    assert!(catalog::apply_playlist_import(&db,&src,token(&report),true).is_err());
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn xml_import_blocks_namespace_ambiguity_missing_conflicts_and_stale_preview(){
    let d=std::env::temp_dir().join(format!("rockdock-xml-conflicts-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let (host,source)=fixture();let src=d.join("source.xml");export::write_xml_new(&source,&src).unwrap();
    for (n,change) in ["namespace","missing","ambiguous","metadata"].iter().enumerate(){
        let mut h=host.clone();
        match *change{
            "namespace"=>h["Library Persistent ID"]=json!("8877665544332211"),
            "missing"=>{h["Tracks"].as_object_mut().unwrap().remove("20");},
            "ambiguous"=>h["Tracks"]["30"]=track(30,PID_A,"Étoile"),
            "metadata"=>h["Tracks"]["20"]["Name"]=json!("Wrong"),
            _=>unreachable!()
        }
        let db=d.join(format!("{n}.db"));catalog::build_catalog(&h,&db).unwrap();
        let report=catalog::preview_playlist_import(&db,&src).unwrap();
        assert_eq!(report["eligible"],false,"{change}");assert!(report["unresolved"].as_u64().unwrap()>0);
        assert!(catalog::apply_playlist_import(&db,&src,token(&report),true).is_err());
        assert_eq!(catalog::export_library(&db).unwrap()["Playlists"],h["Playlists"]);
    }
    let db=d.join("stale.db");catalog::build_catalog(&host,&db).unwrap();
    let p=catalog::preview_playlist_import(&db,&src).unwrap();
    catalog::edit_track_metadata(&db,&["10".into()],&json!({"Comments":"Changed after review"})).unwrap();
    assert!(catalog::apply_playlist_import(&db,&src,token(&p),true).unwrap_err().contains("Preview changed"));
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn actual_itunes_standalone_copy_if_provided(){
    let (Ok(host),Ok(src))=(std::env::var("ROCKDOCK_REAL_POPULATED_XML"),std::env::var("ROCKDOCK_REAL_STANDALONE_XML"))else{return};
    let d=std::env::temp_dir().join(format!("rockdock-xml-actual-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let db=d.join("host.db");let host=rockdock::import_xml(Path::new(&host)).unwrap();
    catalog::build_catalog(&host,&db).unwrap();let before=fs::read(&src).unwrap();
    let p=catalog::preview_playlist_import(&db,Path::new(&src)).unwrap();assert_eq!(p["eligible"],true);assert_eq!(p["matching"],3);assert_eq!(p["duplicate_names"],0);
    let ordinal=catalog::apply_playlist_import(&db,Path::new(&src),token(&p),false).unwrap();
    let result=catalog::export_playlist(&db,ordinal).unwrap();let original=rockdock::import_xml(Path::new(&src)).unwrap();
    let signature=|v:&Value|v["Playlists"][0]["Playlist Items"].as_array().unwrap().iter().map(|m|{let id=m["Track ID"].as_u64().unwrap().to_string();v["Tracks"][&id]["Persistent ID"].as_str().unwrap().to_string()}).collect::<Vec<_>>();
    assert_eq!(signature(&result),signature(&original));
    for m in result["Playlists"][0]["Playlist Items"].as_array().unwrap(){let id=m["Track ID"].as_u64().unwrap().to_string();assert_eq!(result["Tracks"][&id],host["Tracks"][&id]);}
    eprintln!("Actual source numeric IDs {} -> host numeric IDs {}",original["Playlists"][0]["Playlist Items"],result["Playlists"][0]["Playlist Items"]);
    assert_eq!(catalog::export_library(&db).unwrap()["Tracks"].as_object().unwrap().len(),19);
    assert_eq!(fs::read(&src).unwrap(),before);fs::remove_dir_all(d).unwrap();
}
