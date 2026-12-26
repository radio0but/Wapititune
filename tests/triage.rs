// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog,triage::{self,Mode}};
use serde_json::json;
use std::{fs,path::PathBuf,sync::atomic::{AtomicBool,Ordering},os::unix::fs::MetadataExt};
struct Lab(PathBuf);
impl Lab{fn new()->Self{let p=std::env::temp_dir().join(format!("rockdock-triage-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]
fn separate_duplicate_evidence_and_read_only_reference_audit(){
    let lab=Lab::new();let local=lab.0.join("Fictif A.mp3");fs::write(&local,b"not audio, sentinel").unwrap();let lnk=lab.0.join("link.mp3");std::os::unix::fs::symlink(&local,&lnk).unwrap();let folder=lab.0.join("directory");fs::create_dir(&folder).unwrap();let linkdir=lab.0.join("linked-directory");std::os::unix::fs::symlink(&lab.0,&linkdir).unwrap();
    let original=fs::read(&local).unwrap();let db=lab.0.join("copy.sqlite");let uri=format!("file://{}",local.display()).replace(' ',"%20");let same=format!("file://localhost{}",local.display()).replace(' ',"%20");
    let mut tracks=serde_json::Map::new();
    let data=[(1,"AAAAAAAAAAAAAAAA"," Fictif A "," FICTIF band ",1000,uri.clone(),original.len()as u64),
        (2,"aaaaaaaaaaaaaaaa","fictif a","fictif band",2900,same.clone(),original.len()as u64),
        (3,"0000000000000003","Fictif A","Fictif band",7000,"C:/Music/A.mp3".into(),0),
        (4,"0000000000000004","Fictif A","Fictif band",0,"https://example.invalid/no-read".into(),0),
        (5,"0000000000000005","Other","Fictif band",9999,format!("file://{}",lnk.display()),0),
        (6,"0000000000000006","Folder","Fictif band",0,format!("file://{}",folder.display()),0),
        (7,"0000000000000007","Size","Fictif band",0,uri.clone(),9999),
        (8,"0000000000000008","Absent","Fictif band",0,format!("file://{}",lab.0.join("absent.mp3").display()),0),
        (9,"0000000000000009","No location","Fictif band",0,"".into(),0),
        (10,"invalid","Fictif A","Fictif band",1000,"".into(),0),
        (11,"0000000000000011","Through parent symlink","Fictif band",0,format!("file://{}",linkdir.join("Fictif A.mp3").display()).replace(' ',"%20"),0)];
    for (id,pid,name,artist,duration,loc,size) in data{let mut row=json!({"Track ID":id,"Persistent ID":pid,"Name":name,"Artist":artist,"Album":format!("Album {id}"),"Total Time":duration,"Location":loc,"Size":size});if id==10{row["RockDock Metadata Duration Verified"]=json!(false)}tracks.insert(id.to_string(),row);}
    let lib=json!({"Library Persistent ID":"1234567890ABCDEF","Tracks":tracks});catalog::build_catalog(&lib,&db).unwrap();let db_bytes=fs::read(&db).unwrap();let cancel=AtomicBool::new(false);
    let dup=triage::review(&db,Mode::Duplicates,&cancel,|_,_|{}).unwrap();assert_eq!(dup.summary()["checked_tracks"],11);assert_eq!(dup.summary()["categories"]["same_pid"],json!({"groups":1,"rows":2}));assert_eq!(dup.summary()["categories"]["same_path"],json!({"groups":1,"rows":3}));assert_eq!(dup.summary()["categories"]["possible"],json!({"groups":1,"rows":2}));
    let page=dup.page("same_pid",1,1).unwrap();assert_eq!(page["count"],2);assert_eq!(page["rows"][0]["id"],"2");assert!(dup.page("same_path",0,201).is_err());let filtered=dup.page_filtered("same_path",0,100,"Album 2").unwrap();assert_eq!(filtered["count"],1);assert_eq!(filtered["total_count"],3);assert_eq!(filtered["rows"][0]["id"],"2");
    let loc=triage::review(&db,Mode::Locations,&cancel,|_,_|{}).unwrap();let c=&loc.summary()["counts"];
    for (reason,n) in [("exists",2),("legacy_path",1),("unsupported_or_remote",1),("not_regular",2),("size_mismatch",1),("missing",1),("no_location",2),("symlink_or_noncanonical",1)]{assert_eq!(c[reason],n,"{reason}")}
    assert_eq!(loc.summary()["issue_rows"],9);assert_eq!(loc.page("locations",0,200).unwrap()["rows"].as_array().unwrap().len(),9);assert_eq!(fs::read(&db).unwrap(),db_bytes);assert_eq!(fs::read(&local).unwrap(),original);
    let report=lab.0.join("report.json");dup.write_new(&report,&cancel).unwrap();assert_eq!(fs::metadata(&report).unwrap().mode()&0o777,0o600);let bytes=fs::read(&report).unwrap();assert!(dup.write_new(&report,&cancel).is_err());assert_eq!(fs::read(&report).unwrap(),bytes);let out:serde_json::Value=serde_json::from_slice(&bytes).unwrap();assert_eq!(out["categories"]["same_path"].as_array().unwrap().len(),3);
    let blocked=lab.0.join("cancelled.json");cancel.store(true,Ordering::Relaxed);assert!(dup.write_new(&blocked,&cancel).is_err());assert!(!blocked.exists());assert!(triage::review(&db,Mode::Locations,&cancel,|_,_|{}).is_err());cancel.store(false,Ordering::Relaxed);
    let selected=vec!["1".into()];let p=catalog::preview_track_removal(&db,&selected).unwrap();catalog::remove_library_tracks(&db,&selected,p["token"].as_str().unwrap()).unwrap();let filtered=triage::review(&db,Mode::Duplicates,&cancel,|_,_|{}).unwrap();assert_eq!(filtered.summary()["checked_tracks"],10);assert_eq!(filtered.summary()["categories"]["same_pid"]["rows"],0);
}
#[test]
#[ignore="explicit synthetic 40k diagnostic performance; no real library scan"]
fn diagnostic_40k_synthetic(){
    let lab=Lab::new();let db=lab.0.join("40k.sqlite");let mut tracks=serde_json::Map::new();
    for i in 1u64..=40000{let pair=(i-1)/2;tracks.insert(i.to_string(),json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":format!("Title {pair}"),"Artist":format!("Artist {}",pair%1000),"Album":"Fictional","Total Time":180000+(i%2)*1000,"Location":format!("file://{}/no-such-folder/{pair}.mp3",lab.0.display())}));}
    catalog::build_catalog(&json!({"Library Persistent ID":"1234567890ABCDEF","Tracks":tracks}),&db).unwrap();let cancel=AtomicBool::new(false);
    let start=std::time::Instant::now();let duplicates=triage::review(&db,Mode::Duplicates,&cancel,|_,_|{}).unwrap();let duplicate_time=start.elapsed();assert_eq!(duplicates.summary()["categories"]["same_path"]["groups"],20000);assert_eq!(duplicates.summary()["categories"]["possible"]["groups"],20000);
    let start=std::time::Instant::now();let page=duplicates.page("same_path",19900,100).unwrap();let page_time=start.elapsed();assert_eq!(page["rows"].as_array().unwrap().len(),100);
    let start=std::time::Instant::now();let filtered=duplicates.page_filtered("same_path",0,100,"title 19999").unwrap();let filter_time=start.elapsed();assert_eq!(filtered["count"],2);drop(duplicates);let start=std::time::Instant::now();let missing=triage::review(&db,Mode::Locations,&cancel,|_,_|{}).unwrap();let location_time=start.elapsed();assert_eq!(missing.summary()["issue_rows"],40000);assert_eq!(missing.summary()["reference_checks"],20000);
    eprintln!("40,000 synthetic records: duplicate review {:.2} ms, page 100 {:.2} ms, full in-memory filter {:.2} ms, 20k deliberately absent reference keys {:.2} ms, no media read/created",duplicate_time.as_secs_f64()*1000.,page_time.as_secs_f64()*1000.,filter_time.as_secs_f64()*1000.,location_time.as_secs_f64()*1000.);
}
#[test]
fn exact_reference_normalization_budget_and_mid_review_cancel(){
    let lab=Lab::new();let db=lab.0.join("legacy.sqlite");
    catalog::build_catalog(&json!({"Library Persistent ID":"1234567890ABCDEF","Tracks":{
        "1":{"Track ID":1,"Name":"Legacy","Location":"C:\\Music\\été #1.mp3"},
        "2":{"Track ID":2,"Name":"Same reference","Location":"file://localhost/c:/MUSIC/%C3%89T%C3%89%20%231.mp3"},
        "3":{"Track ID":3,"Name":"UNC path","Location":"file://NAS/Share/Track.mp3"},
        "4":{"Track ID":4,"Name":"UNC path 2","Location":"\\\\nas\\share\\track.mp3"}
    }}),&db).unwrap();let before=fs::read(&db).unwrap();let cancelled=AtomicBool::new(false);
    let report=triage::review(&db,Mode::Duplicates,&cancelled,|_,_|{}).unwrap();assert_eq!(report.summary()["categories"]["same_path"],json!({"groups":2,"rows":4}));
    let loc=triage::review(&db,Mode::Locations,&cancelled,|_,_|{}).unwrap();assert_eq!(loc.summary()["counts"]["legacy_path"],4);
    assert!(triage::review(&db,Mode::Duplicates,&cancelled,|_,_|cancelled.store(true,Ordering::Relaxed)).is_err());assert_eq!(fs::read(&db).unwrap(),before);
    let too_big=lab.0.join("large-field.sqlite");catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"x".repeat(16385)}}}),&too_big).unwrap();
    assert!(triage::review(&too_big,Mode::Duplicates,&AtomicBool::new(false),|_,_|{}).unwrap_err().contains("field exceeds 16 KiB"));
}
