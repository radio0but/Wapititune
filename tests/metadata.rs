// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::catalog::*;
use serde_json::json;
use std::fs;
#[test]
fn metadata_batch_is_catalog_only_and_reversible() {
    let dir = std::env::temp_dir().join(format!("rockdock-metadata-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let db = dir.join("catalog.sqlite");
    let media = dir.join("untouched.wav");
    fs::write(&media, [0; 128]).unwrap();
    let lib = json!({"Tracks":{"1":{"Track ID":1,"Name":"Original","Artist":"A","Persistent ID":"PID1","Location":format!("file://{}",media.display())},"2":{"Track ID":2,"Name":"Two","Artist":"B"}}});
    build_catalog(&lib, &db).unwrap();
    let patch = json!({"Artist":"New band","Album Artist":"New band","Genre":"Rock","Year":1980});
    assert_eq!(
        edit_track_metadata(&db, &["1".into(), "2".into(), "1".into()], &patch).unwrap(),
        2
    );
    assert_eq!(track_metadata(&db, "1").unwrap()["Artist"], "New band");
    assert_eq!(track_metadata(&db, "1").unwrap()["Persistent ID"], "PID1");
    assert_eq!(
        page(&db, 100, 0, "new band").unwrap()["rows"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        edit_track_metadata(
            &db,
            &["1".into(), "missing".into()],
            &json!({"Artist":"Oops"})
        )
        .is_err()
    );
    assert_eq!(track_metadata(&db, "1").unwrap()["Artist"], "New band");
    assert!(edit_track_metadata(&db, &["1".into()], &json!({"Persistent ID":"FORGED"})).is_err());
    assert!(edit_track_metadata(&db, &["1".into()], &json!({"Year":-1})).is_err());
    undo_track_metadata(&db, "1").unwrap();
    assert_eq!(track_metadata(&db, "1").unwrap(), lib["Tracks"]["1"]);
    assert_eq!(track_metadata(&db, "2").unwrap()["Artist"], "New band");
    assert_eq!(fs::read(&media).unwrap(), vec![0; 128]);
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn artwork_local_dedup_export_hide_source_intact() {
    let dir = std::env::temp_dir().join(format!("rockdock-art-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let db = dir.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Silent"},"2":{"Track ID":2,"Name":"Silent two"}}}),&db).unwrap();
    let png = dir.join("local.png");
    let hex = "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360606060000000050001a5f645400000000049454e44ae426082";
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect::<Vec<_>>();
    fs::write(&png, &bytes).unwrap();
    set_artwork(&db, "1", &png).unwrap();
    set_artwork(&db, "2", &png).unwrap();
    assert!(
        artwork_data_uri(&db, "1")
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    assert_eq!(
        artwork_data_uri(&db, "1").unwrap(),
        artwork_data_uri(&db, "2").unwrap()
    );
    let dest = dir.join("export.png");
    export_artwork(&db, "1", &dest).unwrap();
    assert_eq!(fs::read(dest).unwrap(), bytes);
    assert!(export_artwork(&db, "1", &png).is_err());
    remove_artwork(&db, "1").unwrap();
    assert!(artwork_data_uri(&db, "1").unwrap().is_empty());
    assert!(!artwork_data_uri(&db, "2").unwrap().is_empty());
    assert_eq!(fs::read(png).unwrap(), bytes);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn advanced_local_info_fields_sort_and_validate_ranges_transactionally() {
    let d = std::env::temp_dir().join(format!("rockdock-advanced-info-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    let lib = json!({"Tracks":{"1":{"Track ID":1,"Name":"A","Total Time":3000},"2":{"Track ID":2,"Name":"B","Total Time":1000}}});
    build_catalog(&lib, &db).unwrap();
    edit_track_metadata(&db,&["1".into()],&json!({"Sort Name":"Z","Lyrics":"Fictional original words","Compilation":true,"BPM":120,"Start Time":800,"Stop Time":1600,"Volume Adjustment":-50,"Play Count":0})).unwrap();
    let advanced = track_metadata(&db, "1").unwrap();
    assert_eq!(advanced["Volume Adjustment"], -50);
    assert_eq!(advanced["Lyrics"], "Fictional original words");
    assert_eq!(
        sorted_tracks(
            &db,
            None,
            None,
            false,
            &ColumnFilters::default(),
            "title",
            false,
            10,
            0,
            ""
        )
        .unwrap()["rows"][0]["track_id"],
        "2"
    );
    assert!(
        edit_track_metadata(&db, &["1".into(), "2".into()], &json!({"Stop Time":2000})).is_err()
    );
    assert_eq!(track_metadata(&db, "1").unwrap(), advanced);
    assert!(edit_track_metadata(&db, &["1".into()], &json!({"Start Time":1700})).is_err());
    assert!(edit_track_metadata(&db, &["1".into()], &json!({"Volume Adjustment":101})).is_err());
    undo_track_metadata(&db, "1").unwrap();
    assert_eq!(track_metadata(&db, "1").unwrap(), lib["Tracks"]["1"]);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn common_mixed_metadata_and_grouped_undo_fail_closed(){
    let d=std::env::temp_dir().join(format!("rockdock-meta-group-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    let lib=json!({"Tracks":{
        "1":{"Track ID":1,"Name":"A","Artist":"Band","Album":"First","Genre":"Rock","Rating":80},
        "2":{"Track ID":2,"Name":"B","Artist":"Band","Album":"Second","Genre":"Rock"},
        "3":{"Track ID":3,"Name":"C","Artist":"Other","Genre":"Jazz"}
    }});
    build_catalog(&lib,&db).unwrap();
    let ids=vec!["1".into(),"2".into(),"1".into()];
    let summary=metadata_batch_summary(&db,&ids).unwrap();
    assert_eq!(summary["count"],2);assert_eq!(summary["common"]["Artist"],"Band");assert_eq!(summary["common"]["Genre"],"Rock");
    assert!(summary["mixed"].as_array().unwrap().contains(&json!("Album")));
    assert!(summary["mixed"].as_array().unwrap().contains(&json!("Rating")));
    assert!(!summary["common"].as_object().unwrap().contains_key("Album"));
    edit_track_metadata(&db,&ids,&json!({"Genre":"Blues","Album":"Together","Rating":null})).unwrap();
    assert_eq!(track_metadata(&db,"3").unwrap(),lib["Tracks"]["3"]);
    edit_track_metadata(&db,&["1".into()],&json!({"Artist":"Edited later"})).unwrap();
    let snapshot=export_library(&db).unwrap();
    assert!(undo_track_metadata_batch(&db,&ids).is_err());
    assert_eq!(export_library(&db).unwrap(),snapshot);
    undo_track_metadata(&db,"1").unwrap();
    assert_eq!(undo_track_metadata_batch(&db,&["2".into(),"1".into()]).unwrap(),2);
    assert_eq!(export_library(&db).unwrap()["Tracks"],lib["Tracks"]);
    assert!(metadata_batch_summary(&db,&["1".into(),"unknown".into()]).is_err());
    // Individually undo a batch member, then insert a different edit. Old
    // revision IDs must never be reused to make a stale batch appear valid.
    edit_track_metadata(&db,&ids,&json!({"Genre":"Blues"})).unwrap();
    undo_track_metadata(&db,"2").unwrap();
    edit_track_metadata(&db,&["3".into()],&json!({"Genre":"Soul"})).unwrap();
    let snapshot=export_library(&db).unwrap();
    assert!(undo_track_metadata_batch(&db,&ids).is_err());
    assert_eq!(export_library(&db).unwrap(),snapshot);
    fs::remove_dir_all(d).unwrap();
}

fn tiny_png(rgb:[u8;3])->Vec<u8>{
    use flate2::{write::ZlibEncoder,Compression};
    use std::io::Write;
    fn chunk(out:&mut Vec<u8>,name:&[u8;4],body:&[u8]){
        out.extend((body.len() as u32).to_be_bytes());out.extend(name);out.extend(body);
        let mut crc=0xffffffffu32;
        for b in name.iter().chain(body){
            crc^=*b as u32;
            for _ in 0..8{crc=(crc>>1)^if crc&1!=0{0xedb88320}else{0};}
        }
        out.extend((!crc).to_be_bytes());
    }
    let mut image=b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header=Vec::new();header.extend(1u32.to_be_bytes());header.extend(1u32.to_be_bytes());header.extend([8,2,0,0,0]);chunk(&mut image,b"IHDR",&header);
    let mut z=ZlibEncoder::new(Vec::new(),Compression::default());z.write_all(&[0,rgb[0],rgb[1],rgb[2]]).unwrap();
    chunk(&mut image,b"IDAT",&z.finish().unwrap());chunk(&mut image,b"IEND",&[]);image
}
#[test]
fn local_album_artwork_sidecars_are_bounded_nofollow_and_revalidated(){
    let d=std::env::temp_dir().join(format!("rockdock-sidecars-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let album=d.join("album");fs::create_dir(&album).unwrap();
    let media=album.join("track.flac");let silent=include_bytes!("fixtures/synthetic-silence.flac");fs::write(&media,silent).unwrap();
    let red=tiny_png([200,10,10]);let green=tiny_png([10,200,10]);let blue=tiny_png([10,10,200]);
    let manual=d.join("manual.png");fs::write(&manual,&blue).unwrap();
    fs::write(album.join("Folder.PNG"),&red).unwrap();fs::write(album.join("album.png"),&green).unwrap();
    std::os::unix::fs::symlink(&manual,album.join("cover.jpg")).unwrap();
    let oversized=album.join("cover.png");fs::File::create(&oversized).unwrap().set_len(8*1024*1024+1).unwrap();
    let alias=d.join("linked-album");std::os::unix::fs::symlink(&album,&alias).unwrap();
    let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"Silent","Location":format!("file://{}",media.display())},
        "2":{"Track ID":2,"Name":"Alias","Location":format!("file://{}/track.flac",alias.display())},
        "3":{"Track ID":3,"Name":"Not local","Location":"file://server/music/silent.flac"},
        "4":{"Track ID":4,"Name":"Missing","Location":format!("file://{}/missing.flac",album.display())}
    }}),&db).unwrap();
    let mut cache=SidecarCache::default();
    let first=artwork_data_uri_cached(&db,"1",&mut cache).unwrap();
    assert!(first.starts_with("data:image/png;base64,"));
    let exported=d.join("sidecar-export.png");export_artwork(&db,"1",&exported).unwrap();assert_eq!(fs::read(exported).unwrap(),red);
    assert!(artwork_data_uri(&db,"2").unwrap().is_empty());
    assert!(artwork_data_uri(&db,"3").unwrap().is_empty());
    assert!(artwork_data_uri(&db,"4").unwrap().is_empty());
    std::thread::sleep(std::time::Duration::from_millis(2));fs::write(album.join("Folder.PNG"),&blue).unwrap();
    assert_ne!(artwork_data_uri_cached(&db,"1",&mut cache).unwrap(),first);
    fs::remove_file(album.join("Folder.PNG")).unwrap();
    let automatic=artwork_data_uri_cached(&db,"1",&mut cache).unwrap();
    let exported=d.join("album-export.png");export_artwork(&db,"1",&exported).unwrap();assert_eq!(fs::read(exported).unwrap(),green);
    set_artwork(&db,"1",&manual).unwrap();let custom=artwork_data_uri_cached(&db,"1",&mut cache).unwrap();assert_ne!(custom,automatic);
    // A generated tagged copy carries the explicit embedded picture, even
    // with a different valid sidecar in its surrounding album directory.
    let embedded=album.join("embedded.flac");rockdock::tags::export_copy_with_art(&db,"1",&embedded,true).unwrap();
    let embedded_db=d.join("embedded.sqlite");build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Location":format!("file://{}",embedded.display())}}}),&embedded_db).unwrap();
    assert_eq!(artwork_data_uri(&embedded_db,"1").unwrap(),custom);
    remove_artwork(&db,"1").unwrap();assert!(artwork_data_uri_cached(&db,"1",&mut cache).unwrap().is_empty());
    restore_artwork_default(&db,"1").unwrap();assert_eq!(artwork_data_uri_cached(&db,"1",&mut cache).unwrap(),automatic);
    assert_eq!(fs::read(&media).unwrap(),silent);assert_eq!(fs::read(&manual).unwrap(),blue);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn album_cover_fallback_uses_same_album_only_and_preserves_track_semantics(){
    let d=std::env::temp_dir().join(format!("wapititune-album-fallback-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let a=d.join("disc1");let b=d.join("disc2");fs::create_dir(&a).unwrap();fs::create_dir(&b).unwrap();
    let silent=include_bytes!("fixtures/synthetic-silence.flac");
    let first=a.join("one.flac");let second=b.join("two.flac");
    fs::write(&first,silent).unwrap();fs::write(&second,silent).unwrap();
    fs::write(b.join("folder.png"),tiny_png([20,140,230])).unwrap();
    let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"First","Artist":"A","Album":"Fictional Album","Album Artist":"A","Location":format!("file://{}",first.display())},
        "2":{"Track ID":2,"Name":"Second","Artist":"B","Album":"Fictional Album","Album Artist":"A","Location":format!("file://{}",second.display())},
        "3":{"Track ID":3,"Name":"Other","Artist":"C","Album":"Fictional Album","Album Artist":"C","Location":format!("file://{}",first.display())},
        "4":{"Track ID":4,"Name":"Unknown","Album":"","Location":format!("file://{}",first.display())},
        "5":{"Track ID":5,"Name":"Unrelated unknown","Album":"","Location":format!("file://{}",second.display())}
    }}),&db).unwrap();
    let mut cache=SidecarCache::default();
    assert!(artwork_data_uri_cached(&db,"1",&mut cache).unwrap().is_empty());
    let cover=album_artwork_data_uri_cached(&db,"1",&mut cache).unwrap();
    assert!(cover.starts_with("data:image/png;base64,"));
    assert_eq!(cover,artwork_data_uri_cached(&db,"2",&mut cache).unwrap());
    assert!(artwork_data_uri_cached(&db,"1",&mut cache).unwrap().is_empty());
    assert!(album_artwork_data_uri_cached(&db,"3",&mut cache).unwrap().is_empty());
    assert!(album_artwork_data_uri_cached(&db,"4",&mut cache).unwrap().is_empty());
    assert_eq!(fs::read(&first).unwrap(),silent);
    assert_eq!(fs::read(&second).unwrap(),silent);
    fs::remove_dir_all(d).unwrap();
}
