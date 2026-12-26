// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog,media_map::{self,Rule}};
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},sync::atomic::{AtomicBool,Ordering}};
struct Lab(PathBuf);
impl Lab{
    fn new(tag:&str)->Self{let p=std::env::temp_dir().join(format!("rockdock-mapping-{tag}-{}",std::process::id()));fs::create_dir(&p).unwrap();Self(p)}
    fn dir(&self,name:&str)->PathBuf{let p=self.0.join(name);fs::create_dir_all(&p).unwrap();p}
    fn file(&self,name:&str)->PathBuf{let p=self.0.join(name);fs::create_dir_all(p.parent().unwrap()).unwrap();fs::write(&p,b"not music: metadata presence test").unwrap();p}
}
impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn rule(source:&str,dest:&Path)->Rule{Rule{source:source.into(),destination:dest.to_path_buf()}}
fn preview(db:&Path,rules:&[Rule])->Value{catalog::preview_location_mapping(db,rules,&AtomicBool::new(false),|_,_|{}).unwrap()}
fn byid<'a>(report:&'a Value,id:&str)->&'a Value{report["samples"].as_array().unwrap().iter().find(|r|r["id"]==id).unwrap()}
fn token(report:&Value)->&str{report["token"].as_str().unwrap()}
fn apply(db:&Path,r:&[Rule],p:&Value,replace:bool)->Result<Value,String>{catalog::apply_location_mapping(db,r,token(p),replace,&AtomicBool::new(false),|_,_|{})}
fn file_uri(p:&Path)->String{format!("file://{}",p.display())}

#[test]
fn multi_drive_accent_paths_missing_protected_and_longest_match(){
    let lab=Lab::new("drives");
    let c=lab.dir("C-media");let d=lab.dir("D-media");let special=lab.dir("D-special");
    let a=lab.file("C-media/André/Chanson A.mp3");let b=lab.file("D-special/B.mp3");
    let local=lab.file("Existing.wav");let managed=lab.file("Managed/retained.wav");
    let symlink=c.join("link.wav");std::os::unix::fs::symlink(&local,&symlink).unwrap();
    let db=lab.0.join("catalog.sqlite");
    let lib=json!({"Library Persistent ID":"1234567890ABCDEF","Tracks":{
        "1":{"Track ID":1,"Name":"Fictional A","Location":"file://localhost/C:/Musique/Andr%C3%A9/Chanson%20A.mp3","RockDock Source Fingerprint":{"size":9}},
        "2":{"Track ID":2,"Name":"Intentional same source","Location":"c:\\MUSIQUE\\andré\\Chanson A.mp3"},
        "3":{"Track ID":3,"Name":"B","Location":"D:\\Collection\\Special\\B.mp3"},
        "4":{"Track ID":4,"Name":"Missing","Location":"D:\\Collection\\Missing.wav"},
        "5":{"Track ID":5,"Name":"Already local","Location":file_uri(&local)},
        "6":{"Track ID":6,"Name":"Unknown drive","Location":"E:/Elsewhere.wav"},
        "7":{"Track ID":7,"Name":"Protected copy","Location":file_uri(&managed),"RockDock Managed Copy":true,"RockDock Original Location":"C:/Musique/André/Chanson A.mp3"},
        "8":{"Track ID":8,"Name":"Symbolic link","Location":"C:/Musique/link.wav"},
        "9":{"Track ID":9,"Name":"Remote","Location":"https://example.invalid/media.wav"},
        "10":{"Track ID":10,"Name":"No location"}
    },"Playlists":[{"Name":"Road","Playlist Persistent ID":"000000000000A001","Playlist Items":[{"Track ID":1},{"Track ID":3},{"Track ID":1}]}]});
    catalog::build_catalog(&lib,&db).unwrap();
    let baseline=catalog::export_library(&db).unwrap();let original=fs::read(&db).unwrap();
    // Linux preserves filename case; source *prefix* comparison is Windows
    // case-insensitive, relative path case remains literal. The second row
    // uses a differently cased directory and is deliberately missing.
    let rules=vec![rule("C:/Musique",&c),rule("D:/Collection",&d),rule("d:/collection/SPECIAL",&special)];
    let p=preview(&db,&rules);assert_eq!(p["counts"]["mapped_exists"],2);assert_eq!(p["counts"]["mapped_missing"],2);
    assert_eq!(p["counts"]["local_exists"],1);assert_eq!(p["counts"]["unmapped_legacy"],1);
    assert_eq!(p["counts"]["protected_managed_copy"],1);assert_eq!(p["counts"]["mapped_not_regular"],1);
    assert_eq!(p["counts"]["invalid_or_remote"],1);assert_eq!(p["counts"]["no_location"],1);
    assert_eq!(p["groups"]["C:/"],4);assert_eq!(p["groups"]["D:/"],2);assert_eq!(p["blocked"],0);
    assert_eq!(p["read_media"],false);assert_eq!(p["content_verified"],false);
    assert_eq!(byid(&p,"1")["proposed"].as_str().unwrap().contains("Andr%C3%A9/Chanson%20A.mp3"),true);
    assert_eq!(byid(&p,"3")["status"],"mapped_exists");
    assert_eq!(fs::read(&db).unwrap(),original);
    // Complete local report and no overwrite.
    let report=lab.0.join("report.json");
    assert_eq!(catalog::export_location_report(&db,&rules,token(&p),&report,&AtomicBool::new(false),|_,_|{}).unwrap(),10);
    let exported:Value=serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();assert_eq!(exported["rows"].as_array().unwrap().len(),10);
    assert!(catalog::export_location_report(&db,&rules,token(&p),&report,&AtomicBool::new(false),|_,_|{}).is_err());
    let res=apply(&db,&rules,&p,false).unwrap();assert_eq!(res["updated"],2);assert_eq!(res["untouched"],8);
    let updated=catalog::export_library(&db).unwrap();assert_eq!(updated["Playlists"],baseline["Playlists"]);
    assert_eq!(updated["Tracks"]["1"]["RockDock Original Location"],baseline["Tracks"]["1"]["Location"]);
    assert!(updated["Tracks"]["1"].get("RockDock Source Fingerprint").is_none());
    assert_eq!(catalog::decode_local_file_uri(updated["Tracks"]["1"]["Location"].as_str().unwrap()).unwrap(),a);
    assert_eq!(catalog::decode_local_file_uri(updated["Tracks"]["3"]["Location"].as_str().unwrap()).unwrap(),b);
    for id in ["2","4","5","6","7","8","9","10"]{assert_eq!(updated["Tracks"][id],baseline["Tracks"][id]);}
    assert_eq!(fs::read(a).unwrap(),b"not music: metadata presence test");
    assert_eq!(fs::read(b).unwrap(),b"not music: metadata presence test");
    let repeat=preview(&db,&rules);assert_eq!(repeat["eligible"],0);assert_eq!(repeat["counts"]["already_associated"],2);
    assert!(apply(&db,&rules,&p,false).is_err());
}

#[test]
fn collisions_ambiguous_rules_stale_cancel_and_existing_confirmation(){
    let lab=Lab::new("failure");
    let first=lab.dir("first");let second=lab.dir("second");
    let target=lab.file("first/A.wav");let alternative=lab.file("second/A.wav");
    let db=lab.0.join("catalog.sqlite");
    catalog::build_catalog(&json!({"Library Persistent ID":"ABCDEF0123456789","Tracks":{
      "1":{"Track ID":1,"Name":"A","Location":"C:/Music/A.wav"},
      "2":{"Track ID":2,"Name":"Distinct B","Location":"D:/Music/A.wav"},
      "3":{"Track ID":3,"Name":"Duplicate A","Location":"c:/music/A.wav"}
    }}),&db).unwrap();
    let baseline=fs::read(&db).unwrap();
    let ambiguous=vec![rule("C:/Music",&first),rule("c:/MUSIC",&second)];
    let p=preview(&db,&ambiguous);assert_eq!(p["counts"]["ambiguous_rule"],2);assert_eq!(p["blocked"],2);assert!(apply(&db,&ambiguous,&p,false).is_err());
    let collision=vec![rule("C:/Music",&first),rule("D:/Music",&first)];
    let p=preview(&db,&collision);assert_eq!(p["counts"]["target_collision"],3);assert!(apply(&db,&collision,&p,false).is_err());
    let good=vec![rule("C:/Music",&first),rule("D:/Music",&second)];
    let p=preview(&db,&good);assert_eq!(p["eligible"],3);
    fs::write(&target,b"changed fixture actor").unwrap();assert!(apply(&db,&good,&p,false).is_err());assert_eq!(fs::read(&db).unwrap(),baseline);
    let cancel=AtomicBool::new(false);
    assert!(catalog::preview_location_mapping(&db,&good,&cancel,|_,_|cancel.store(true,Ordering::Relaxed)).is_err());
    assert_eq!(fs::read(&db).unwrap(),baseline);
    let p=preview(&db,&good);assert_eq!(apply(&db,&good,&p,false).unwrap()["updated"],3);
    let new_targets=lab.dir("new");let _new=lab.file("new/A.wav");
    let re_map=vec![rule("C:/Music",&new_targets)];
    let p=preview(&db,&re_map);assert_eq!(p["replacing_existing"],2);
    let after=fs::read(&db).unwrap();assert!(apply(&db,&re_map,&p,false).is_err());assert_eq!(fs::read(&db).unwrap(),after);
    assert_eq!(apply(&db,&re_map,&p,true).unwrap()["updated"],2);
    assert_eq!(fs::read(&target).unwrap(),b"changed fixture actor");assert_eq!(fs::read(alternative).unwrap(),b"not music: metadata presence test");
    let mut copy=json!({"Tracks":{"1":{"Track ID":1,"Location":"C:/Music/A.wav"}}});let before=copy.clone();
    let maps=media_map::parse_rules(&ambiguous).unwrap();assert!(media_map::apply(&mut copy,&maps).is_err());assert_eq!(copy,before);
}

#[test]
fn unc_size_check_exact_folder_and_reversible_association_preserves_metadata(){
    let lab=Lab::new("undo");let dest=lab.dir("NAS copy");let next=lab.dir("New copy");
    let a=lab.file("NAS copy/Été #1.wav");let b=lab.file("New copy/Été #1.wav");
    let mismatch=lab.file("NAS copy/size-mismatch.wav");let bytes=fs::read(&a).unwrap();
    let db=lab.0.join("catalog.sqlite");
    let uri="file://server/share/%C3%89t%C3%A9%20%231.wav";
    catalog::build_catalog(&json!({"Library Persistent ID":"1234567890ABCDF0","Tracks":{
        "1":{"Track ID":1,"Name":"First","Location":uri,"Size":bytes.len(),"RockDock Source Fingerprint":{"old":true}},
        "2":{"Track ID":2,"Name":"Wrong size","Location":"file://server/share/size-mismatch.wav","Size":999},
        "3":{"Track ID":3,"Name":"Drive relative","Location":"C:relative.wav"}
    }}),&db).unwrap();
    let rules=vec![rule("//SERVER/share",&dest)];
    let p=preview(&db,&rules);assert_eq!(p["groups"]["//server/share"],2);assert_eq!(p["eligible"],1);
    assert_eq!(p["counts"]["mapped_size_mismatch"],1);assert_eq!(p["counts"]["invalid_or_remote"],1);
    assert_eq!(byid(&p,"2")["expected_size"],999);assert_eq!(byid(&p,"2")["candidate_size"],fs::metadata(&mismatch).unwrap().len());
    let first=apply(&db,&rules,&p,false).unwrap()["undo_batch"].as_str().unwrap().to_owned();
    assert_eq!(catalog::last_location_mapping(&db).unwrap()["batch"],first);
    assert_eq!(catalog::decode_local_file_uri(&catalog::local_media_directory_uri(&db,"1").unwrap()).unwrap(),dest);
    assert!(catalog::local_media_directory_uri(&db,"2").is_err());assert!(catalog::local_media_directory_uri(&db,"3").is_err());
    catalog::edit_track_metadata(&db,&["1".into()],&json!({"Name":"Edited after association","Rating":80})).unwrap();
    let rules2=vec![rule("//server/share",&next)];let p=preview(&db,&rules2);
    assert_eq!(p["replacing_existing"],1);
    let second=apply(&db,&rules2,&p,true).unwrap()["undo_batch"].as_str().unwrap().to_owned();
    assert_ne!(first,second);
    let cancel=AtomicBool::new(false);
    assert!(catalog::undo_location_mapping(&db,&first,&cancel).is_err());
    cancel.store(true,Ordering::Relaxed);assert!(catalog::undo_location_mapping(&db,&second,&cancel).is_err());cancel.store(false,Ordering::Relaxed);
    assert_eq!(catalog::undo_location_mapping(&db,&second,&cancel).unwrap()["restored"],1);
    assert_eq!(catalog::decode_local_file_uri(catalog::track_metadata(&db,"1").unwrap()["Location"].as_str().unwrap()).unwrap(),a);
    assert_eq!(catalog::undo_location_mapping(&db,&first,&cancel).unwrap()["restored"],1);
    let raw=catalog::track_metadata(&db,"1").unwrap();assert_eq!(raw["Location"],uri);assert!(raw.get("RockDock Original Location").is_none());
    assert_eq!(raw["RockDock Source Fingerprint"],json!({"old":true}));assert_eq!(raw["Name"],"Edited after association");assert_eq!(raw["Rating"],80);
    assert_eq!(catalog::last_location_mapping(&db).unwrap(),Value::Null);
    assert_eq!(fs::read(a).unwrap(),bytes);assert_eq!(fs::read(b).unwrap(),bytes);
    assert!(media_map::PathMap::new("C:relative",&dest).is_err());
    assert!(media_map::PathMap::new("file://localhost/C:/bad#fragment",&dest).is_err());
}

#[test]
fn new_reference_in_old_managed_catalog_stays_relocatable_and_not_copy_provenance(){
    let lab=Lab::new("legacy-managed");
    let original=lab.file("original-managed.wav");let managed=lab.file("managed.wav");
    let old_reference=lab.file("original-reference.wav");let first=lab.dir("first");let second=lab.dir("second");
    let copy1=lab.file("first/original-reference.wav");let copy2=lab.file("second/original-reference.wav");
    let db=lab.0.join("catalog.sqlite");
    catalog::build_catalog(&json!({"Library Persistent ID":"1234567890ABCF00","RockDock File Mode":"copy-organized","Tracks":{
       "1":{"Track ID":1,"Name":"Old managed","Location":file_uri(&managed),"RockDock Original Location":file_uri(&original)},
       "2":{"Track ID":2,"Name":"Ordinary appended reference","Location":file_uri(&old_reference)}
    }}),&db).unwrap();
    let rules=vec![rule(lab.0.to_str().unwrap(),&first)];
    let p=preview(&db,&rules);assert_eq!(p["counts"]["protected_managed_copy"],1);assert_eq!(p["eligible"],1);
    assert_eq!(apply(&db,&rules,&p,true).unwrap()["updated"],1);
    let raw=catalog::track_metadata(&db,"2").unwrap();assert_eq!(raw["RockDock Managed Copy"],false);
    assert_eq!(catalog::decode_local_file_uri(raw["Location"].as_str().unwrap()).unwrap(),copy1);
    let snapshot=catalog::reference_snapshot(&db).unwrap();
    assert!(snapshot.paths.contains_key(&original));assert!(!snapshot.paths.contains_key(&old_reference));
    let rules2=vec![rule(lab.0.to_str().unwrap(),&second)];
    let p=preview(&db,&rules2);assert_eq!(p["counts"]["protected_managed_copy"],1);assert_eq!(p["eligible"],1);
    assert_eq!(apply(&db,&rules2,&p,true).unwrap()["updated"],1);
    assert_eq!(catalog::decode_local_file_uri(catalog::track_metadata(&db,"2").unwrap()["Location"].as_str().unwrap()).unwrap(),copy2);
    assert_eq!(catalog::track_metadata(&db,"1").unwrap()["Location"],file_uri(&managed));
}
