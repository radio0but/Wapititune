// SPDX-License-Identifier: AGPL-3.0-only
//! Synthetic, unencrypted payload built from upstream MIT format test
//! structures. No Apple-generated binary or music data is included in git.
use flate2::{Compression, write::ZlibEncoder};
use serde_json::json;
use std::{fs, io::Write};
fn mhoh(kind: u32, text: &str) -> Vec<u8> {
    let b = text.as_bytes();
    let mut v = b"mhoh".to_vec();
    v.extend(24u32.to_le_bytes());
    v.extend((40 + b.len() as u32).to_le_bytes());
    v.extend(kind.to_le_bytes());
    v.extend([0; 8]);
    v.extend((itl_rs::StringEncoding::Utf8 as u32).to_le_bytes());
    v.extend((b.len() as u32).to_le_bytes());
    v.extend([0; 8]);
    v.extend(b);
    v
}
fn track(id: u32, title: &str, pid: u64) -> Vec<u8> {
    track_at(id,title,pid,&format!("C:\\Music\\test{id}.wav"))
}
fn track_at(id: u32, title: &str, pid: u64, location:&str) -> Vec<u8> {
    let fields = [
        mhoh(2, title),
        mhoh(3, "Fictional album"),
        mhoh(4, "Fictional artist"),
        mhoh(8, "Fictional comment"),
        mhoh(0xB, location),
    ]
    .concat();
    let mut extra = vec![0; 184];
    extra[0..4].copy_from_slice(&id.to_le_bytes());
    extra[24..28].copy_from_slice(&3000u32.to_le_bytes());
    extra[112..120].copy_from_slice(&pid.to_le_bytes());
    extra[60..64].copy_from_slice(&12u32.to_le_bytes());
    extra[92] = 80;
    let mut v = b"mith".to_vec();
    v.extend(200u32.to_le_bytes());
    v.extend((200 + fields.len() as u32).to_le_bytes());
    v.extend(5u32.to_le_bytes());
    v.extend(extra);
    v.extend(fields);
    v
}
fn master(tag: &[u8; 4], count: u32) -> Vec<u8> {
    let mut v = tag.to_vec();
    v.extend(92u32.to_le_bytes());
    v.extend(count.to_le_bytes());
    v.extend([0; 80]);
    v
}
fn msdh(subtype: u32, content: Vec<u8>) -> Vec<u8> {
    let mut v = b"msdh".to_vec();
    v.extend(96u32.to_le_bytes());
    v.extend((96 + content.len() as u32).to_le_bytes());
    v.extend(subtype.to_le_bytes());
    v.extend([0; 80]);
    v.extend(content);
    v
}
fn playlist(pid: u64, parent: u64, folder: bool, title: &str, ids: &[u32]) -> Vec<u8> {
    let mut raw = vec![0u8; 536];
    raw[432..440].copy_from_slice(&pid.to_le_bytes());
    raw[457] = folder as u8;
    raw[520..528].copy_from_slice(&parent.to_le_bytes());
    let mut v = b"miph".to_vec();
    v.extend((8 + raw.len() as u32).to_le_bytes());
    v.extend(raw);
    v.extend(mhoh(0x64, title));
    for id in ids {
        v.extend(b"mtph");
        v.extend(36u32.to_le_bytes());
        v.extend([0; 16]);
        v.extend(id.to_le_bytes());
        v.extend([0; 8]);
    }
    v
}
fn fixture() -> Vec<u8> {
    let mut tracks = master(b"mlth", 2);
    tracks.extend(track(42, "Fictional A", 0xABC));
    tracks.extend(track(43, "Fictional B", 0xDEF));
    let mut lists = master(b"mlph", 2);
    lists.extend(playlist(0x111, 0, true, "Folder", &[]));
    lists.extend(playlist(0x222, 0x111, false, "Road", &[43, 42, 43]));
    let payload = [msdh(1, tracks), msdh(2, lists)].concat();
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&payload).unwrap();
    let payload = encoder.finish().unwrap();
    let mut header = vec![0u8; 144];
    header[..4].copy_from_slice(b"hdfm");
    header[4..8].copy_from_slice(&144u32.to_be_bytes());
    header[8..12].copy_from_slice(&(144 + payload.len() as u32).to_be_bytes());
    let version = b"12.10.11.2";
    header[16] = version.len() as u8;
    header[17..17 + version.len()].copy_from_slice(version);
    header[48..52].copy_from_slice(&2u32.to_be_bytes());
    header[52..60].copy_from_slice(&0x123456789u64.to_be_bytes());
    header.extend(payload);
    header
}
#[test]
fn synthetic_populated_itl_projection() {
    let d = std::env::temp_dir().join(format!("rockdock-itl-test-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let p = d.join("synthetic.itl");
    let raw = fixture();
    fs::write(&p, &raw).unwrap();
    let info = rockdock::itl::probe(&p).unwrap();
    assert_eq!(info["tracks"], 2);
    assert_eq!(info["playlists"], 2);
    assert_eq!(info["production_compatibility_verified"], false);
    let lib = rockdock::itl::import_experimental(&p).unwrap();
    assert_eq!(lib["Tracks"]["42"]["Name"], "Fictional A");
    assert_eq!(lib["Tracks"]["42"]["Persistent ID"], "0000000000000ABC");
    assert_eq!(lib["Tracks"]["42"]["Rating"], 80);
    assert_eq!(lib["Tracks"]["42"]["Play Count"], 12);
    assert_eq!(lib["Tracks"]["42"]["Total Time"], 3000);
    assert_eq!(lib["Playlists"][0]["Folder"], true);
    assert_eq!(
        lib["Playlists"][1]["Parent Persistent ID"],
        "0000000000000111"
    );
    assert_eq!(
        lib["Playlists"][1]["Playlist Items"],
        json!([{"Track ID":43},{"Track ID":42},{"Track ID":43}])
    );
    assert_eq!(fs::read(&p).unwrap(), raw);
    let db = d.join("new.sqlite");
    rockdock::catalog::build_catalog(&lib, &db).unwrap();
    assert_eq!(
        rockdock::catalog::page(&db, 100, 0, "").unwrap()["library_count"],
        2
    );
    assert!(rockdock::catalog::media_uri(&db, "42").is_err());
    let truncated = d.join("broken.itl");
    fs::write(&truncated, &raw[..80]).unwrap();
    assert!(rockdock::itl::probe(&truncated).is_err());
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn genuine_empty_fixture_if_provided() {
    if let Ok(path) = std::env::var("ROCKDOCK_REAL_EMPTY_ITL") {
        let p = std::path::Path::new(&path);
        let before = rockdock::bridge::sha256(p).unwrap();
        let info = rockdock::itl::probe(p).unwrap();
        assert_eq!(info["version"], "12.10.11.2");
        assert_eq!(info["tracks"], 0);
        assert_eq!(info["playlists"], 14);
        assert_eq!(rockdock::bridge::sha256(p).unwrap(), before);
    }
}

#[test]
fn explicit_windows_mapping_component_boundary() {
    let mut lib = json!({"Tracks":{
        "1":{"Track ID":1,"Location":"file://localhost/C:/Music/Album/A%20B.wav"},
        "2":{"Track ID":2,"RockDock Original Location":"c:\\MUSIC\\B.wav","Location":"unknown"},
        "3":{"Track ID":3,"Location":"file:///C:/Music2/C.wav"},
        "4":{"Track ID":4,"Location":"file://server/share/A.wav"}
    }});
    let maps = [
        rockdock::media_map::PathMap::new(
            "C:\\Music",
            std::path::Path::new("/home/example/Musique"),
        )
        .unwrap(),
        rockdock::media_map::PathMap::new("//server/share", std::path::Path::new("/mnt/library"))
            .unwrap(),
    ];
    assert_eq!(rockdock::media_map::apply(&mut lib, &maps).unwrap(), 3);
    assert_eq!(
        lib["Tracks"]["1"]["Location"],
        "file:///home/example/Musique/Album/A%20B.wav"
    );
    assert_eq!(
        lib["Tracks"]["2"]["Location"],
        "file:///home/example/Musique/B.wav"
    );
    assert_eq!(lib["Tracks"]["3"]["Location"], "file:///C:/Music2/C.wav");
    assert_eq!(lib["Tracks"]["4"]["Location"], "file:///mnt/library/A.wav");
}

#[test]
fn malformed_declarations_fail_closed() {
    use flate2::read::ZlibDecoder;
    use std::io::Read;
    let d = std::env::temp_dir().join(format!("rockdock-itl-malformed-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let raw = fixture();
    let mut payload = Vec::new();
    ZlibDecoder::new(&raw[144..])
        .read_to_end(&mut payload)
        .unwrap();
    for (name, offset) in [
        ("record-count", 104usize),
        ("metadata-length", 396usize),
        ("item-length", 196usize),
    ] {
        let mut bad = payload.clone();
        bad[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
        z.write_all(&bad).unwrap();
        let z = z.finish().unwrap();
        let mut file = raw[..144].to_vec();
        file[8..12].copy_from_slice(&(144 + z.len() as u32).to_be_bytes());
        file.extend(z);
        let p = d.join(format!("{name}.itl"));
        fs::write(&p, file).unwrap();
        assert!(
            rockdock::itl::probe(&p).is_err(),
            "{name} should fail closed"
        );
    }
    fs::remove_dir_all(d).unwrap();
}

/// Private real reference is supplied locally by explicit environment vars;
/// no personal track metadata, Apple binary fixture, or XML committed.
#[test]
fn genuine_populated_fixture_if_provided() {
    let (Ok(itl), Ok(xml)) = (
        std::env::var("ROCKDOCK_REAL_POPULATED_ITL"),
        std::env::var("ROCKDOCK_REAL_POPULATED_XML"),
    ) else {
        return;
    };
    let p = std::path::Path::new(&itl);
    let q = std::path::Path::new(&xml);
    let before = (fs::read(p).unwrap(), fs::read(q).unwrap());
    let a = rockdock::itl::import_experimental(p).unwrap();
    let b = rockdock::import_xml(q).unwrap();
    let at = a["Tracks"].as_object().unwrap();
    let bt = b["Tracks"].as_object().unwrap();
    assert_eq!(at.len(), bt.len());
    assert!(!at.is_empty());
    for (id, track) in bt {
        let peer = &at[id];
        for field in [
            "Persistent ID",
            "Name",
            "Artist",
            "Album",
            "Genre",
            "Year",
            "Track Number",
            "Track Count",
            "Disc Number",
            "Disc Count",
            "Total Time",
            "Bit Rate",
            "Sample Rate",
            "Size",
            "Comments",
            "Album Artist",
        ] {
            assert_eq!(peer[field], track[field], "field {field}, track ID {id}");
        }
    }
    let ap = a["Playlists"].as_array().unwrap();
    let bp = b["Playlists"].as_array().unwrap();
    for list in bp {
        let matching = ap
            .iter()
            .find(|p| p["Playlist Persistent ID"] == list["Playlist Persistent ID"])
            .unwrap();
        assert_eq!(matching["Name"], list["Name"]);
        assert_eq!(
            matching["Playlist Items"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or(&[]),
            list["Playlist Items"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or(&[])
        );
    }
    let report=rockdock::itl::compare_copies(p,q).unwrap();
    assert_eq!(report["tracks"]["shared_track_ids"],bt.len());
    assert_eq!(report["playlists"]["matched_by_pid"],bp.len());
    assert_eq!(report["physical_device_compatibility_verified"],false);
    assert_eq!(report["sync_authorized"],false);
    assert_eq!((fs::read(p).unwrap(), fs::read(q).unwrap()), before);
    assert_eq!(a["RockDock ITL Metadata Fidelity Verified"], false);
}

#[test]
fn comparison_preserves_duplicates_detects_bad_ids_and_date_offset(){
    let a=json!({"Library Persistent ID":"0011223344556677","Tracks":{
        "1":{"Track ID":1,"Persistent ID":"1111111111111111","Rating":0,"Location":"C:/Music/Hello World.wav","Date Added":{"$type":"date","value":"2026-12-25T15:52:28Z"}},
        "2":{"Track ID":2,"Persistent ID":"2222222222222222","Name":"Fictional"}
        },"Playlists":[{"Name":"Mix","Playlist Persistent ID":"AAAAAAAAAAAAAAAA","Playlist Items":[{"Track ID":2},{"Track ID":1},{"Track ID":2}]}]});
    let mut b=a.clone();
    b["Tracks"]["1"].as_object_mut().unwrap().remove("Rating");
    b["Tracks"]["1"]["Location"]=json!("file://localhost/C:/music/Hello%20World.wav");
    b["Tracks"]["1"]["Date Added"]["value"]=json!("2026-12-25T20:52:28Z");
    let r=rockdock::itl::compare_library_values(&a,&b).unwrap();
    assert_eq!(r["track_identity_candidate"],true);assert_eq!(r["playlist_identity_order_candidate"],true);
    assert_eq!(r["metadata_fields"]["Location"]["mismatched"],0);
    assert_eq!(r["metadata_fields"]["Rating"]["mismatched"],0);
    assert_eq!(r["metadata_fields"]["Date Added"]["mismatched"],1);
    assert_eq!(r["date_added_itl_minus_xml_seconds"]["-18000"],1);
    b["Playlists"][0]["Playlist Items"]=json!([{"Track ID":2},{"Track ID":2},{"Track ID":1}]);
    b["Tracks"]["2"]["Persistent ID"]=json!("1111111111111111");
    let r=rockdock::itl::compare_library_values(&a,&b).unwrap();
    assert_eq!(r["tracks"]["duplicate_xml_pid"],1);assert_eq!(r["track_identity_candidate"],false);
    assert_eq!(r["playlists"]["membership_order_mismatch"],1);assert_eq!(r["playlist_identity_order_candidate"],false);
    assert_eq!(r["sync_authorized"],false);
}

#[test]
fn xml_cache_cli_explicit_mapping_retains_authoritative_date(){
    let d=std::env::temp_dir().join(format!("rockdock-xml-authority-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let source=d.join("source.xml");let dest=d.join("new.sqlite");
    let xml=br#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>
      <key>Library Persistent ID</key><string>0011223344556677</string>
      <key>Tracks</key><dict><key>42</key><dict><key>Track ID</key><integer>42</integer>
      <key>Persistent ID</key><string>0123456789ABCDEF</string><key>Name</key><string>Fictional</string>
      <key>Location</key><string>file://localhost/C:/Music/Album/A%20B.wav</string>
      <key>Date Added</key><date>2010-07-01T12:30:00Z</date></dict></dict>
      <key>Playlists</key><array/></dict></plist>"#;
    fs::write(&source,xml).unwrap();
    let response=std::process::Command::new(env!("CARGO_BIN_EXE_rockdock"))
        .arg("cache-build").arg(&source).arg(&dest).args(["--map","C:/Music=/home/example/Music"]).output().unwrap();
    assert!(response.status.success(),"{}",String::from_utf8_lossy(&response.stderr));
    let t=rockdock::catalog::track_metadata(&dest,"42").unwrap();
    assert_eq!(t["Location"],"file:///home/example/Music/Album/A%20B.wav");
    assert_eq!(t["RockDock Original Location"],"file://localhost/C:/Music/Album/A%20B.wav");
    assert_eq!(t["Persistent ID"],"0123456789ABCDEF");
    assert_eq!(t["Date Added"]["value"],"2010-07-01T12:30:00Z");
    assert_eq!(fs::read(&source).unwrap(),xml);
    fs::remove_dir_all(d).unwrap();
}

/// Synthetic 12.10.11.2 record layout; no Apple file or private media data.
fn playlist_1210(pid:u64,title:&str,ids:&[u32],first_occurrence:u32)->Vec<u8>{
    let field=mhoh(0x64,title);
    let mut raw=vec![0u8;3492];
    raw[0..4].copy_from_slice(&(3500u32+field.len() as u32+84*ids.len() as u32).to_le_bytes());
    raw[4..8].copy_from_slice(&1u32.to_le_bytes());
    raw[8..12].copy_from_slice(&(ids.len() as u32).to_le_bytes());
    raw[432..440].copy_from_slice(&pid.to_le_bytes());
    let mut out=b"miph".to_vec();
    out.extend(3500u32.to_le_bytes());out.extend(raw);out.extend(field);
    for (i,id) in ids.iter().enumerate(){
        let occurrence=first_occurrence+i as u32;
        let mut item=vec![0u8;84];item[..4].copy_from_slice(b"mtph");
        for (offset,value) in [(4,84),(8,84),(16,occurrence),(24,*id),(32,occurrence)]{
            item[offset..offset+4].copy_from_slice(&value.to_le_bytes());
        }
        item[68..76].copy_from_slice(&(0x1000u64+occurrence as u64).to_le_bytes());
        out.extend(item);
    }
    out
}
fn fixture_1210()->Vec<u8>{fixture_1210_paths(&[r"C:\Music\test42.wav",r"C:\Music\test43.wav",r"C:\Music\test44.wav"])}
fn fixture_1210_paths(paths:&[&str;3])->Vec<u8>{
    let mut tracks=master(b"mlth",3);
    tracks.extend(track_at(42,"A",0xABC,paths[0]));tracks.extend(track_at(43,"B",0xDEF,paths[1]));tracks.extend(track_at(44,"C",0xFED,paths[2]));
    let mut lists=master(b"mlph",2);
    lists.extend(playlist_1210(0x222,"Road",&[42,43,42],100));
    lists.extend(playlist_1210(0x333,"Unrelated",&[44],200));
    let mut encoder=ZlibEncoder::new(Vec::new(),Compression::default());
    encoder.write_all(&[msdh(1,tracks),msdh(2,lists)].concat()).unwrap();
    let payload=encoder.finish().unwrap();
    let mut header=vec![0u8;144];header[..4].copy_from_slice(b"hdfm");
    header[4..8].copy_from_slice(&144u32.to_be_bytes());
    header[8..12].copy_from_slice(&(144+payload.len() as u32).to_be_bytes());
    header[16]=10;header[17..27].copy_from_slice(b"12.10.11.2");header[48..52].copy_from_slice(&2u32.to_be_bytes());
    header[52..60].copy_from_slice(&0x123456789u64.to_be_bytes());header.extend(payload);header
}
#[test]
fn experimental_1210_append_preserves_raw_shape_and_ids(){
    use std::io::Read;
    let raw=fixture_1210();
    let mut lib=itl_rs::ItlFile::from_bytes(&raw).unwrap();
    assert!(lib.append_1210_occurrence_experimental(0x222,999,0x9999).is_err());
    assert!(lib.append_1210_occurrence_experimental(0x222,44,0x1064).is_err());
    assert!(lib.append_1210_occurrence_experimental(0x222,44,0xDEF).is_err());
    lib.append_1210_occurrence_experimental(0x222,44,0x9999).unwrap();
    let edited=lib.to_bytes().unwrap();
    let parsed=itl_rs::ItlFile::from_bytes(&edited).unwrap();
    assert_eq!(parsed.playlists()[0].track_ids(),vec![42,43,42,44]);
    assert_eq!(parsed.playlists()[1].track_ids(),vec![44]);
    assert_eq!(parsed.playlists()[0].persistent_id(),0x222);
    assert_eq!(parsed.playlists()[1].persistent_id(),0x333);
    assert_eq!(parsed.tracks().len(),3);
    let mut data=Vec::new();
    flate2::read::ZlibDecoder::new(&edited[144..]).read_to_end(&mut data).unwrap();
    let start=data.windows(4).position(|w|w==b"miph").unwrap();
    let length=u32::from_le_bytes(data[start+8..start+12].try_into().unwrap()) as usize;
    assert_eq!(&data[start+length..start+length+4],b"miph");
    assert_eq!(u32::from_le_bytes(data[start+16..start+20].try_into().unwrap()),4);
    assert_eq!(u32::from_le_bytes(data[start+20..start+24].try_into().unwrap()),0);
    let end=start+length;let member=&data[end-84..end];
    assert_eq!(&member[..4],b"mtph");
    assert_eq!(u32::from_le_bytes(member[4..8].try_into().unwrap()),84);
    assert_eq!(u32::from_le_bytes(member[16..20].try_into().unwrap()),201);
    assert_eq!(u32::from_le_bytes(member[24..28].try_into().unwrap()),44);
    assert_eq!(&member[16..20],&member[32..36]);
    assert_eq!(u64::from_le_bytes(member[68..76].try_into().unwrap()),0x9999);
    assert_eq!(itl_rs::ItlFile::from_bytes(&raw).unwrap().playlists()[0].track_ids(),vec![42,43,42]);
    let mut old=itl_rs::ItlFile::from_bytes(&fixture()).unwrap();
    assert!(old.append_1210_occurrence_experimental(0x222,42,0x7777).is_err());
}

#[test]
fn direct_itl_index_reuses_fingerprint_and_never_edits_source(){
    use std::{sync::atomic::AtomicBool,os::unix::fs::PermissionsExt};
    let d=std::env::temp_dir().join(format!("wapititune-direct-test-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let src=d.join("iTunes Library.itl");let cache=d.join("private-cache");
    let data=fixture_1210();fs::write(&src,&data).unwrap();
    let cancel=AtomicBool::new(false);
    let rule=rockdock::media_map::Rule{source:"C:/Music".into(),destination:"/mnt/test-music".into()};
    let a=rockdock::itl::direct_index(&d,&cache,&[rule.clone()],&cancel).unwrap();
    assert_eq!(a["cache_hit"],false);assert_eq!(a["mapped"],3);
    let b=rockdock::itl::direct_index(&src,&cache,&[rule],&cancel).unwrap();
    assert_eq!(b["cache_hit"],true);assert_eq!(a["catalog"],b["catalog"]);
    let db=std::path::Path::new(b["catalog"].as_str().unwrap());
    assert_eq!(fs::metadata(db).unwrap().permissions().mode()&0o777,0o400);
    let query=rockdock::catalog::page(db,100,0,"").unwrap();assert_eq!(query["library_count"],3);
    let c=rockdock::itl::direct_index(&src,&cache,&[],&cancel).unwrap();
    assert_eq!(c["cache_hit"],false);assert_ne!(a["catalog"],c["catalog"]);
    assert_eq!(fs::read(&src).unwrap(),data);
    fs::set_permissions(db,fs::Permissions::from_mode(0o600)).unwrap();
    let original_rule=rockdock::media_map::Rule{source:"C:/Music".into(),destination:"/mnt/test-music".into()};
    assert!(rockdock::itl::direct_index(&src,&cache,&[original_rule],&cancel).is_err());
    let mut invalid=data.clone();invalid[17]=b'9';fs::write(&src,&invalid).unwrap();
    assert!(rockdock::itl::direct_index(&src,&cache,&[],&cancel).is_err());
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn historical_migration_review_mixed_paths_source_preserved(){
    use std::{sync::atomic::AtomicBool,os::unix::fs::PermissionsExt,path::Path};
    use rockdock::{itl,media_map::Rule,catalog};
    let d=std::env::temp_dir().join(format!("wapititune-history-review-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let src=d.join("iTunes Library.itl");let cache=d.join("private-cache");
    let data=fixture_1210_paths(&["C:/Music/song.wav","D:/Music/song.wav","//server/share/other.wav"]);
    fs::write(&src,&data).unwrap();
    let cancel=AtomicBool::new(false);
    let base=itl::direct_index(&src,&cache,&[],&cancel).unwrap();
    let index=Path::new(base["catalog"].as_str().unwrap());
    let c=d.join("c");let e=d.join("d");let u=d.join("unc");
    for p in [&c,&e,&u]{fs::create_dir(p).unwrap();}
    // Stat-only presence test, no actual WAV/audio data.
    fs::write(c.join("song.wav"),[]).unwrap();fs::write(e.join("song.wav"),[]).unwrap();
    let rules=vec![Rule{source:"C:/Music".into(),destination:c.clone()},Rule{source:"D:/Music".into(),destination:e.clone()},Rule{source:"//server/share".into(),destination:u.clone()}];
    let review=|r:&[Rule]|itl::historical_mapping_preview(index,r,&cancel,|_,_|{}).unwrap();
    let groups=review(&[]);
    assert_eq!(groups["groups"],json!({"C:/":1,"D:/":1,"//server/share":1}));
    let partial=review(&rules);assert_eq!(partial["counts"]["mapped_missing"],1);assert_eq!(partial["can_apply"],false);
    assert!(itl::historical_mapping_open(index,&cache,&rules,partial["token"].as_str().unwrap(),&cancel,|_,_|{}).is_err());
    let chosen=&rules[..2];let valid=review(chosen);assert_eq!(valid["eligible"],2);assert_eq!(valid["counts"]["unmapped_legacy"],1);assert_eq!(valid["can_apply"],true);
    let mut conflicting=chosen.to_vec();conflicting[1].destination=c.clone();let collision=review(&conflicting);assert_eq!(collision["counts"]["target_collision"],2);assert_eq!(collision["can_apply"],false);
    conflicting.push(Rule{source:"C:/Music".into(),destination:e.clone()});let ambiguity=review(&conflicting);assert_eq!(ambiguity["counts"]["ambiguous_rule"],1);assert_eq!(ambiguity["can_apply"],false);
    fs::remove_file(c.join("song.wav")).unwrap();
    std::os::unix::fs::symlink(e.join("song.wav"),c.join("song.wav")).unwrap();
    let unsafe_review=review(chosen);assert_eq!(unsafe_review["counts"]["mapped_not_regular"],1);assert_eq!(unsafe_review["can_apply"],false);
    fs::remove_file(c.join("song.wav")).unwrap();
    assert!(itl::historical_mapping_open(index,&cache,chosen,valid["token"].as_str().unwrap(),&cancel,|_,_|{}).is_err());
    fs::write(c.join("song.wav"),[]).unwrap();let valid=review(chosen);
    let mapped=itl::historical_mapping_open(index,&cache,chosen,valid["token"].as_str().unwrap(),&cancel,|_,_|{}).unwrap();
    let mapped_index=Path::new(mapped["catalog"].as_str().unwrap());
    assert_eq!(mapped["mapped"],2);assert_eq!(mapped["sha256"],base["sha256"]);assert_ne!(mapped_index,index);
    assert_eq!(fs::metadata(mapped_index).unwrap().permissions().mode()&0o777,0o400);
    let old=catalog::track_metadata(index,"44").unwrap();let new=catalog::track_metadata(mapped_index,"44").unwrap();
    assert_eq!(old["Location"],new["Location"]);assert_eq!(old["Persistent ID"],new["Persistent ID"]);
    let old=catalog::track_metadata(index,"42").unwrap();let new=catalog::track_metadata(mapped_index,"42").unwrap();
    assert_eq!(old["RockDock Original Location"],new["RockDock Original Location"]);assert!(rockdock::media_map::equivalent_source_paths(old["Location"].as_str().unwrap(),new["RockDock Original Location"].as_str().unwrap()));assert_eq!(old["Persistent ID"],new["Persistent ID"]);
    assert_eq!(catalog::playlists(index).unwrap(),catalog::playlists(mapped_index).unwrap());
    let before_lists=catalog::export_library(index).unwrap()["Playlists"].clone();
    assert_eq!(catalog::export_library(mapped_index).unwrap()["Playlists"],before_lists);
    assert!(before_lists.as_array().unwrap().iter().any(|p|p["Playlist Items"]==json!([{"Track ID":42},{"Track ID":43},{"Track ID":42}])));
    assert_eq!(fs::read(&src).unwrap(),data);
    assert!(itl::historical_mapping_preview(mapped_index,&[],&cancel,|_,_|{}).is_err());
    // Two distinct IDs sharing the exact original reference are intentional
    // library duplicates, not an accidental drive-collapse collision.
    let dup=d.join("Duplicate.itl");
    fs::write(&dup,fixture_1210_paths(&["C:/Music/song.wav","C:/Music/song.wav","D:/Music/song.wav"])).unwrap();
    let dup_base=itl::direct_index(&dup,&cache,&[],&cancel).unwrap();
    let dup_index=Path::new(dup_base["catalog"].as_str().unwrap());
    let dup_review=itl::historical_mapping_preview(dup_index,chosen,&cancel,|_,_|{}).unwrap();
    assert_eq!(dup_review["eligible"],3);assert_eq!(dup_review["can_apply"],true);
    // Original ITL source replacement invalidates even an otherwise valid
    // fresh stat preview token on the old derived index.
    fs::write(&src,fixture_1210_paths(&["D:/Music/song.wav","C:/Music/song.wav","//server/share/other.wav"])).unwrap();
    assert!(itl::historical_mapping_open(index,&cache,chosen,valid["token"].as_str().unwrap(),&cancel,|_,_|{}).is_err());
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn supported_itl_rejects_partial_structure_without_publishing_index(){
    use std::{io::Read,path::Path,sync::atomic::AtomicBool};
    let d=std::env::temp_dir().join(format!("wapititune-itl-structural-review-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let source=fixture_1210();
    let mut inner=vec![];
    flate2::read::ZlibDecoder::new(&source[144..]).read_to_end(&mut inner).unwrap();
    let cut=u32::from_le_bytes(inner[8..12].try_into().unwrap()) as usize;
    let envelope=|raw:&[u8],declared:u32|{
        let mut z=ZlibEncoder::new(Vec::new(),Compression::default());z.write_all(raw).unwrap();let payload=z.finish().unwrap();
        let mut out=source[..144].to_vec();out[8..12].copy_from_slice(&((144+payload.len())as u32).to_be_bytes());out[48..52].copy_from_slice(&declared.to_be_bytes());out.extend(payload);out
    };
    let change=|pos:usize,n:u32|{let mut raw=inner.clone();raw[pos..pos+4].copy_from_slice(&n.to_le_bytes());envelope(&raw,2)};
    let cases=[
        ("empty_zlib",envelope(&[],2)),
        ("empty_zlib_zero_declared",envelope(&[],0)),
        ("section_cut",envelope(&inner[..cut],2)),
        ("section_cut_adjusted_count",envelope(&inner[..cut],1)),
        ("outer_count_low",envelope(&inner,1)),
        ("outer_count_high",envelope(&inner,3)),
        ("track_master_count_low",change(96+8,1)),
        ("track_master_count_zero",change(96+8,0)),
        ("track_metadata_count_low",change(96+92+12,1)),
        ("track_metadata_count_zero",change(96+92+12,0)),
    ];
    let cancel=AtomicBool::new(false);
    for (name,raw) in cases{
        let p=d.join(format!("{name}.itl"));let cache=d.join(format!("{name}-cache"));let dest=d.join(format!("{name}.sqlite"));
        fs::write(&p,&raw).unwrap();
        assert!(rockdock::itl::probe(&p).is_err(),"{name} accepted by probe");
        assert!(rockdock::itl::direct_index(&p,&cache,&[],&cancel).is_err(),"{name} accepted by direct");
        assert!(rockdock::itl::import_experimental(&p).is_err(),"{name} accepted by import");
        // Actual CLI import must not publish a partial index.
        let out=std::process::Command::new(env!("CARGO_BIN_EXE_rockdock")).arg("import-itl-experimental").arg(&p).arg(&dest).output().unwrap();
        assert!(!out.status.success()&&!dest.exists(),"{name} unexpected CLI index");
        assert!(!cache.exists()||fs::read_dir(&cache).unwrap().count()==0,"{name} unexpected derived index");
        assert_eq!(fs::read(&p).unwrap(),raw);
    }
    // Structurally complete empty library remains browsable. A version
    // header is not authority by itself, and zero counts are not corruption.
    let blank=envelope(&[msdh(1,master(b"mlth",0)),msdh(2,master(b"mlph",0))].concat(),2);
    let p=d.join("valid-empty.itl");fs::write(&p,&blank).unwrap();
    let info=rockdock::itl::probe(&p).unwrap();assert_eq!(info["tracks"],0);assert_eq!(info["playlists"],0);
    let index=rockdock::itl::direct_index(&p,&d.join("valid-empty-cache"),&[],&cancel).unwrap();
    assert!(Path::new(index["catalog"].as_str().unwrap()).is_file());assert_eq!(fs::read(&p).unwrap(),blank);
    // Existing permitted padding and valid source metadata remain readable.
    let original=d.join("valid.itl");fs::write(&original,&source).unwrap();assert_eq!(rockdock::itl::probe(&original).unwrap()["tracks"],3);
    let mut padded=inner.clone();padded.extend([0;3]);let pad=envelope(&padded,2);let p=d.join("valid-padding.itl");fs::write(&p,&pad).unwrap();assert_eq!(rockdock::itl::probe(&p).unwrap()["tracks"],3);
    fs::remove_dir_all(d).unwrap();
}


#[test]
fn direct_open_diagnostic_distinguishes_version_structure_and_io(){
    use rockdock::itl::{self,DirectOpenError};
    use std::sync::atomic::AtomicBool;
    let d=std::env::temp_dir().join(format!("wapititune-itl-open-diagnostic-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let original=fixture_1210();
    let mut unknown=original.clone();
    let version=b"12.13.12.3";
    unknown[16]=version.len() as u8;unknown[17..17+version.len()].copy_from_slice(version);
    let mut invalid=original.clone();invalid[48..52].copy_from_slice(&1u32.to_be_bytes());
    let mut header=original.clone();header[8..12].copy_from_slice(&144u32.to_be_bytes());
    let cancel=AtomicBool::new(false);
    for (kind,raw) in [("version",unknown),("structure",invalid),("header",header)] {
        let p=d.join(format!("{kind}.itl"));let cache=d.join(format!("{kind}-cache"));
        fs::write(&p,&raw).unwrap();
        let error=itl::direct_index_diagnostic(&p,&cache,&[],&cancel).unwrap_err();
        match kind {
            "version"=>{assert_eq!(error,DirectOpenError::UnsupportedVersion("12.13.12.3".into()));assert!(!cache.exists());}
            "structure"=>assert!(matches!(error,DirectOpenError::InvalidStructure(_))),
            "header"=>assert!(matches!(error,DirectOpenError::InvalidHeader(_))),
            _=>unreachable!(),
        }
        assert!(!cache.exists()||fs::read_dir(&cache).unwrap().count()==0);
        assert_eq!(fs::read(&p).unwrap(),raw);
        assert!(itl::direct_index(&p,&cache,&[],&cancel).is_err());
    }
    assert!(matches!(itl::direct_index_diagnostic(&d.join("absent.itl"),&d.join("missing-cache"),&[],&cancel),Err(DirectOpenError::Other(_))));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn relative_itl_requires_explicit_original_folder_and_preserves_reference(){
    use rockdock::{itl,catalog,media_map::{Rule,PathMap}};
    use std::{path::Path,sync::atomic::AtomicBool};
    let d=std::env::temp_dir().join(format!("wapititune-relative-origin-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let original=d.join("old iTunes");let new=d.join("Wapititune");fs::create_dir(&original).unwrap();fs::create_dir(&new).unwrap();
    let rel="iTunes Media/Artiste/Été 100%.wav";
    let win="D:/Music/Été%20.wav";
    let data=fixture_1210_paths(&[rel,win,"../outside.wav"]);
    let source=original.join("iTunes Library.itl");fs::write(&source,&data).unwrap();
    let relocated=new.join("copied.itl");fs::write(&relocated,&data).unwrap();
    let cache=d.join("cache");let cancel=AtomicBool::new(false);
    let base=itl::direct_index(&relocated,&cache,&[],&cancel).unwrap();
    let idx=Path::new(base["catalog"].as_str().unwrap());
    let row=catalog::track_metadata(idx,"42").unwrap();
    assert_eq!(row["RockDock Original Location"],rel);assert_eq!(row["Location"],rel);
    assert!(catalog::media_uri(idx,"42").is_err());
    let media=original.join(rel);fs::create_dir_all(media.parent().unwrap()).unwrap();fs::write(&media,[]).unwrap();
    let wrong=new.join(rel);fs::create_dir_all(wrong.parent().unwrap()).unwrap();fs::write(&wrong,[]).unwrap();
    let disk=d.join("external");fs::create_dir(&disk).unwrap();let win_file=disk.join("Été%20.wav");fs::write(&win_file,[]).unwrap();
    let rules=vec![Rule{source:".".into(),destination:original.clone()},Rule{source:"D:/Music".into(),destination:disk.clone()}];
    let review=itl::historical_mapping_preview(idx,&rules,&cancel,|_,_|{}).unwrap();
    assert_eq!(review["groups"]["."],1);assert_eq!(review["eligible"],2);assert_eq!(review["can_apply"],true);
    let got=itl::historical_mapping_open(idx,&cache,&rules,review["token"].as_str().unwrap(),&cancel,|_,_|{}).unwrap();
    let mapped=Path::new(got["catalog"].as_str().unwrap());
    assert_eq!(catalog::decode_local_file_uri(catalog::track_metadata(mapped,"42").unwrap()["Location"].as_str().unwrap()).unwrap(),media);
    assert_eq!(catalog::decode_local_file_uri(catalog::track_metadata(mapped,"43").unwrap()["Location"].as_str().unwrap()).unwrap(),win_file);
    assert!(catalog::media_uri(mapped,"44").is_err());
    assert!(PathMap::new("D:Music",&original).is_err());
    assert!(PathMap::new("iTunes Media",&original).is_err());
    // Direct association must not follow a symlink outside explicit origin.
    let outside=d.join("outside.wav");fs::write(&outside,[]).unwrap();fs::remove_file(&media).unwrap();std::os::unix::fs::symlink(&outside,&media).unwrap();
    let fresh=d.join("fresh-cache");
    assert!(itl::direct_index(&relocated,&fresh,&rules,&cancel).is_err());
    assert_eq!(fs::read(&source).unwrap(),data);assert_eq!(fs::read(&relocated).unwrap(),data);
    fs::remove_dir_all(d).unwrap();
}
