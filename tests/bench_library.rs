// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit bounded metadata-only benchmark; no media files or device usage.
use rockdock::catalog::{self,ColumnFilters};
use serde_json::{json,Map,Value};
use std::{fs,time::{Instant,Duration}};
fn millis(v:Duration)->f64{v.as_secs_f64()*1000.0}
#[test]
#[ignore="explicit synthetic 40k library benchmark"]
fn benchmark_40k_library_navigation(){
    let d=std::env::temp_dir().join(format!("rockdock-bench-library-{}",std::process::id()));fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    let mut tracks=Map::new();let mut members=Vec::new();
    for i in 1..=40000u64{
        tracks.insert(i.to_string(),json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":format!("Fictional title {i:05}"),"Artist":format!("Artist {:03}",i%500),"Album":format!("Album {:04}",i%5000),"Genre":"Rock","Year":1980+i%40,"Track Number":1+i%12,"Total Time":180000+i%5000}));
        members.push(json!({"Track ID":i}));
    }
    let lib=json!({"Library Persistent ID":"1234567890123456","Tracks":Value::Object(tracks),"Playlists":[{"Name":"All 40k","Playlist Persistent ID":"1234567890123457","Playlist Items":members}]});
    let start=Instant::now();catalog::build_catalog(&lib,&db).unwrap();let build=millis(start.elapsed());drop(lib);
    let f=ColumnFilters::default();
    for (label,ord,sort,q,expected) in [("first default",None,"default","",40000),("title search selective",None,"title","Title 39999",1),("quoted artist search 80 matches",None,"default","\"Artist 123\"",80),("unquoted cross-field words",None,"default","Artist 123",260),("broad title",None,"default","fictional",40000),("playlist first",Some(0),"default","",40000),("playlist search",Some(0),"default","39999",1)]{
        let mut timings=Vec::new();
        for _ in 0..7{
            let start=Instant::now();let p=catalog::sorted_tracks(&db,ord,None,false,&f,sort,false,100,0,q).unwrap();timings.push(millis(start.elapsed()));
            assert_eq!(p["library_count"],expected);assert_eq!(p["rows"].as_array().unwrap().len(),100.min(expected));
        }
        timings.sort_by(f64::total_cmp);println!("{label}: median {:.2} ms / max {:.2} ms",timings[3],timings[6]);
    }
    let now=Instant::now();let p=catalog::playlist_summary(&db,0).unwrap();assert_eq!(p["member_count"],40000);let summary=millis(now.elapsed());
    println!("metadata-only 40k build {:.2} ms, playlist summary {:.2} ms, catalog {} bytes",build,summary,fs::metadata(&db).unwrap().len());
    let start=Instant::now();let ids=catalog::playback_occurrences(&db,Some(0),None,false,&f,"default",false,"").unwrap();let capture=millis(start.elapsed());
    let start=Instant::now();let cycle=rockdock::playback::ShuffleCycle::new(ids.clone(),39999,&ids[39999],1234).unwrap();let shuffle=millis(start.elapsed());
    let start=Instant::now();let preview=catalog::playback_occurrence_rows(&db,&cycle.preview(12)).unwrap();let fetch=millis(start.elapsed());
    assert_eq!(preview.len(),12);assert_eq!(cycle.remaining(),39999);
    println!("40k occurrence snapshot {:.2} ms, shuffle {:.2} ms, 12-row preview {:.2} ms",capture,shuffle,fetch);
    fs::remove_dir_all(d).unwrap();
}

#[test]
#[ignore="explicit synthetic 40k path review benchmark; no media files"]
fn benchmark_40k_location_mapping(){
    use std::sync::atomic::AtomicBool;
    let d=std::env::temp_dir().join(format!("rockdock-bench-mapping-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let db=d.join("catalog.sqlite");let mut tracks=Map::new();
    for i in 1..=40_000u64{
        let drive=if i%2==0{"C"}else{"D"};
        tracks.insert(i.to_string(),json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":format!("Fictional {i}"),"Size":5000,"Location":format!("file://localhost/{drive}:/Musique/Artiste%20{:03}/Piste%20{i:05}.mp3",i%500)}));
    }
    catalog::build_catalog(&json!({"Library Persistent ID":"1234567890ABCF01","Tracks":tracks}),&db).unwrap();
    let cancel=AtomicBool::new(false);let start=Instant::now();
    let unassociated=catalog::preview_location_mapping(&db,&[],&cancel,|_,_|{}).unwrap();let dry=millis(start.elapsed());
    assert_eq!(unassociated["counts"]["unmapped_legacy"],40000);
    let rules=[rockdock::media_map::Rule{source:"C:/Musique".into(),destination:d.join("Absent-C")},
        rockdock::media_map::Rule{source:"D:/Musique".into(),destination:d.join("Absent-D")}];
    let start=Instant::now();let review=catalog::preview_location_mapping(&db,&rules,&cancel,|_,_|{}).unwrap();let mapped=millis(start.elapsed());
    assert_eq!(review["counts"]["mapped_missing"],40000);assert_eq!(review["eligible"],0);
    assert_eq!(review["samples"].as_array().unwrap().len(),200);
    assert!(!d.join("Absent-C").exists()&&!d.join("Absent-D").exists());
    println!("40k historical path metadata review {:.2} ms; mapped to deliberately missing local roots {:.2} ms; 200 sample rows, no media files created/read",dry,mapped);
    fs::remove_dir_all(d).unwrap();
}
