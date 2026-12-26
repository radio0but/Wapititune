// SPDX-License-Identifier: AGPL-3.0-only
//! Synthetic silence PCM container + fictional tags; never uses personal media.
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
};
struct Lab(PathBuf);
impl Lab {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("rockdock-folder-{}-{name}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn chunk(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = name.to_vec();
    v.extend((body.len() as u32).to_le_bytes());
    v.extend(body);
    if body.len() % 2 != 0 {
        v.push(0)
    }
    v
}
fn write_silent_wav(path: &Path, title: &str) {
    let rate = 8000u32;
    let mut fmt = Vec::new();
    fmt.extend(1u16.to_le_bytes());
    fmt.extend(1u16.to_le_bytes());
    fmt.extend(rate.to_le_bytes());
    fmt.extend((rate * 2).to_le_bytes());
    fmt.extend(2u16.to_le_bytes());
    fmt.extend(16u16.to_le_bytes());
    let mut info = b"INFO".to_vec();
    for (k, v) in [
        (b"INAM", title),
        (b"IART", "Fictional Artist"),
        (b"IPRD", "Fictional Album"),
        (b"ICRD", "2021"),
        (b"ITRK", "2"),
    ] {
        let mut bytes = v.as_bytes().to_vec();
        bytes.push(0);
        info.extend(chunk(k, &bytes));
    }
    let mut body = b"WAVE".to_vec();
    body.extend(chunk(b"fmt ", &fmt));
    body.extend(chunk(b"LIST", &info));
    body.extend(chunk(b"data", &[0; 16000]));
    let mut riff = b"RIFF".to_vec();
    riff.extend((body.len() as u32).to_le_bytes());
    riff.extend(body);
    fs::write(path, riff).unwrap();
}
#[test]
fn recursive_metadata_dedup_and_cancel() {
    let lab = Lab::new("scan");
    let source = lab.0.join("source");
    fs::create_dir(&source).unwrap();
    fs::create_dir(source.join("nested")).unwrap();
    let a = source.join("Québec A.WAV");
    let b = source.join("nested").join("B.wav");
    write_silent_wav(&a, "Same & <Title>");
    write_silent_wav(&b, "Same & <Title>");
    fs::hard_link(&a, source.join("zzz-alias.wav")).unwrap();
    std::os::unix::fs::symlink(&b, source.join("symlink.wav")).unwrap();
    std::os::unix::fs::symlink(&source, source.join("cycle")).unwrap();
    let external = lab.0.join("external");
    fs::create_dir(&external).unwrap();
    write_silent_wav(&external.join("outside.wav"), "External");
    std::os::unix::fs::symlink(&external, source.join("external-link")).unwrap();
    fs::write(source.join("broken.mp3"), b"corrupt").unwrap();
    fs::write(source.join("notes.txt"), b"not music").unwrap();
    let bytes = fs::read(&a).unwrap();
    let result = rockdock::folder::scan(&source, &AtomicBool::new(false), |_, _| {}).unwrap();
    assert_eq!(result.imported, 2);
    assert!(result.ignored >= 5);
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w["path"].as_str().unwrap().ends_with("broken.mp3"))
    );
    let tracks = result.library["Tracks"].as_object().unwrap();
    let t = &tracks["1"];
    assert_eq!(t["Name"], "Same & <Title>");
    assert_eq!(t["Artist"], "Fictional Artist");
    assert_eq!(t["Album"], "Fictional Album");
    assert_eq!(t["Total Time"], 1000);
    assert_eq!(t["Year"], 2021);
    assert_eq!(t["Track Number"], 2);
    assert!(
        t["Location"]
            .as_str()
            .unwrap()
            .contains("Qu%C3%A9bec%20A.WAV")
    );
    assert_ne!(tracks["1"]["Persistent ID"], tracks["2"]["Persistent ID"]);
    let repeat = rockdock::folder::scan(&source, &AtomicBool::new(false), |_, _| {}).unwrap();
    assert_eq!(
        repeat.library["Tracks"]["1"]["Persistent ID"],
        result.library["Tracks"]["1"]["Persistent ID"]
    );
    assert_eq!(
        repeat.library["Tracks"]["2"]["Persistent ID"],
        result.library["Tracks"]["2"]["Persistent ID"]
    );
    assert_eq!(fs::read(&a).unwrap(), bytes);
    assert!(rockdock::folder::scan(&source, &AtomicBool::new(true), |_, _| {}).is_err());
}
#[test]
fn folder_cli_catalog_and_xml_roundtrip_no_overwrite() {
    let lab = Lab::new("export");
    let source = lab.0.join("source");
    fs::create_dir(&source).unwrap();
    write_silent_wav(&source.join("a.wav"), "Synthetic & <Title>");
    let first = fs::read(source.join("a.wav")).unwrap();
    let db = lab.0.join("local.sqlite");
    let xml = lab.0.join("export.xml");
    let bin = env!("CARGO_BIN_EXE_rockdock");
    let args = [
        "import-folder",
        source.to_str().unwrap(),
        db.to_str().unwrap(),
    ];
    let out = Command::new(bin).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["imported"], 1);
    let cancelled = lab.0.join("cancelled.sqlite");
    let result = rockdock::folder::scan(&source, &AtomicBool::new(false), |_, _| {}).unwrap();
    assert!(
        rockdock::catalog::build_catalog_cancellable(
            &result.library,
            &cancelled,
            &AtomicBool::new(true)
        )
        .is_err()
    );
    assert!(!cancelled.exists());

    let uri = rockdock::catalog::media_uri(&db, "1").unwrap();
    assert!(uri.ends_with("/a.wav"));
    assert!(rockdock::catalog::media_uri(&db, "not-a-track").is_err());
    let page = rockdock::catalog::page(&db, 100, 0, "Synthetic").unwrap();
    assert_eq!(page["rows"][0]["title"], "Synthetic & <Title>");
    let db_before = fs::read(&db).unwrap();
    assert!(
        !Command::new(bin)
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read(&db).unwrap(), db_before);
    let args = ["export-xml", db.to_str().unwrap(), xml.to_str().unwrap()];
    assert!(
        Command::new(bin)
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    let export = rockdock::import_xml(&xml).unwrap();
    assert_eq!(export["Tracks"]["1"]["Name"], "Synthetic & <Title>");
    assert_eq!(export["Playlists"][0]["Playlist Items"][0]["Track ID"], 1);
    let xml_before = fs::read(&xml).unwrap();
    assert!(
        !Command::new(bin)
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read(&xml).unwrap(), xml_before);
    assert_eq!(fs::read(source.join("a.wav")).unwrap(), first);
}

#[test]
fn rejects_nonlocal_or_missing_playback_locations() {
    let lab = Lab::new("playback");
    let db = lab.0.join("test.sqlite");
    let library = serde_json::json!({"Tracks":{
        "1":{"Track ID":1,"Location":"https://example.invalid/a.mp3"},
        "2":{"Track ID":2,"Location":"file://example.invalid/share/a.mp3"},
        "3":{"Track ID":3,"Location":"file:///nonexistent-rockdock-test.mp3"},
        "4":{"Track ID":4,"Location":"file:///tmp/a%00b.wav"}
    },"Playlists":[]});
    rockdock::catalog::build_catalog(&library, &db).unwrap();
    for id in ["1", "2", "3", "4"] {
        assert!(rockdock::catalog::media_uri(&db, id).is_err())
    }
}

#[test]
fn managed_copy_preflight_collision_cancel_and_originals() {
    let lab = Lab::new("managed");
    let source = lab.0.join("source");
    fs::create_dir_all(source.join("one")).unwrap();
    fs::create_dir_all(source.join("two")).unwrap();
    let a = source.join("one/a.wav");
    let b = source.join("two/a.wav");
    write_silent_wav(&a, "Same");
    write_silent_wav(&b, "Same");
    let old_a = fs::read(&a).unwrap();
    let old_b = fs::read(&b).unwrap();
    let media = lab.0.join("RockDock Media");
    let db = lab.0.join("managed.sqlite");
    let result = rockdock::folder::import_managed(
        &source,
        &media,
        &db,
        &AtomicBool::new(false),
        |_, _, _| {},
    )
    .unwrap();
    assert_eq!(result.imported, 2);
    let t = result.library["Tracks"].as_object().unwrap();
    let loc1 = t["1"]["Location"].as_str().unwrap();
    let loc2 = t["2"]["Location"].as_str().unwrap();
    assert_ne!(loc1, loc2);
    assert!(loc1.contains("RockDock%20Media/Fictional%20Artist/Fictional%20Album/"));
    assert!(
        t["1"]["RockDock Original Location"]
            .as_str()
            .unwrap()
            .contains("/source/")
    );
    let copied = fs::read_dir(media.join("Fictional Artist/Fictional Album"))
        .unwrap()
        .map(|e| fs::read(e.unwrap().path()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(copied.len(), 2);
    assert!(copied.iter().all(|bytes| bytes == &old_a));
    assert_eq!(fs::read(&a).unwrap(), old_a);
    assert_eq!(fs::read(&b).unwrap(), old_b);
    let db_before = fs::read(&db).unwrap();
    assert!(
        rockdock::folder::import_managed(
            &source,
            &media,
            &db,
            &AtomicBool::new(false),
            |_, _, _| {}
        )
        .is_err()
    );
    assert_eq!(fs::read(&db).unwrap(), db_before);
    assert!(
        rockdock::catalog::media_uri(&db, "1")
            .unwrap()
            .contains("RockDock%20Media")
    );
    let cancel = AtomicBool::new(false);
    let cancelled_media = lab.0.join("cancelled-media");
    let cancelled_db = lab.0.join("cancelled.sqlite");
    assert!(
        rockdock::folder::import_managed(
            &source,
            &cancelled_media,
            &cancelled_db,
            &cancel,
            |phase, done, _| {
                if phase == "copy" && done == 1 {
                    cancel.store(true, std::sync::atomic::Ordering::Relaxed)
                }
            }
        )
        .is_err()
    );
    assert!(!cancelled_media.exists() && !cancelled_db.exists());
    assert!(
        fs::read_dir(&lab.0).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".stage"))
    );
    assert_eq!(fs::read(&a).unwrap(), old_a);
}

#[test]
fn optional_mp3_recovery_is_read_only_and_marks_estimated_duration() {
    if !Path::new("/usr/bin/ffprobe").exists() || !Path::new("/usr/bin/ffmpeg").exists() {
        return;
    }
    let lab = Lab::new("mp3-recovery");
    let src = lab.0.join("source");
    fs::create_dir(&src).unwrap();
    let clean = lab.0.join("clean.mp3");
    let status = Command::new("/usr/bin/ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=44100:cl=mono",
            "-t",
            "1",
            "-c:a",
            "libmp3lame",
        ])
        .arg(&clean)
        .status()
        .unwrap();
    assert!(status.success(), "silent synthetic MP3 generation");
    let mut unusual = vec![0; 16384];
    unusual.extend(fs::read(clean).unwrap());
    let recovered = src.join("Fictional padded silence.mp3");
    fs::write(&recovered, &unusual).unwrap();
    fs::write(src.join("not-an-mp3.mp3"), b"invalid media bytes").unwrap();
    fs::write(src.join("not-a-wav.wav"), b"invalid media bytes").unwrap();
    let result = rockdock::folder::scan(&src, &AtomicBool::new(false), |_, _| {}).unwrap();
    assert_eq!(result.imported, 1);
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.library["RockDock Metadata Recovery Count"], 1);
    let raw = &result.library["Tracks"]["1"];
    assert_eq!(raw["RockDock Metadata Source"], "ffprobe MP3 fallback");
    assert_eq!(raw["RockDock Metadata Duration Verified"], false);
    assert!(raw["Total Time"].as_u64().unwrap() > 0);
    assert_eq!(fs::read(recovered).unwrap(), unusual);
}

#[test]
fn add_existing_library_preserves_ids_and_memberships() {
    use serde_json::json;
    let lab = Lab::new("append");
    let src = lab.0.join("source");
    fs::create_dir(&src).unwrap();
    let a = src.join("a.wav");
    let b = src.join("b.wav");
    write_silent_wav(&a, "Original");
    let first_bytes = fs::read(&a).unwrap();
    let cancel = AtomicBool::new(false);
    let initial = rockdock::folder::scan(&src, &cancel, |_, _| {}).unwrap();
    let db = lab.0.join("library.sqlite");
    rockdock::catalog::build_catalog(&initial.library, &db).unwrap();
    rockdock::catalog::create_local_playlist(&db, "Fictional mix", &["1".into(), "1".into()])
        .unwrap();
    let baseline = rockdock::catalog::export_library(&db).unwrap();
    assert_eq!(baseline["Tracks"]["1"]["Name"], "Original");
    write_silent_wav(&b, "Added");
    let second_bytes = fs::read(&b).unwrap();
    let scan = rockdock::folder::scan_files(&[a.clone(), b.clone(), b.clone()], &cancel, |_, _| {})
        .unwrap();
    assert_eq!(scan.imported, 2);
    assert_eq!(scan.ignored, 1);
    let report = rockdock::catalog::append_media_references(&db, &scan.library, &cancel).unwrap();
    assert_eq!(report, json!({"added":1,"duplicates":1,"library_count":2}));
    let after = rockdock::catalog::export_library(&db).unwrap();
    assert_eq!(after["Tracks"]["1"], baseline["Tracks"]["1"]);
    assert_eq!(after["Tracks"]["2"]["Name"], "Added");
    assert_eq!(after["Playlists"][1], baseline["Playlists"][1]);
    let broken = serde_json::json!({"Tracks":{"1":{"Location":"file://localhost/tmp/fictional-test.wav","Name":"New"},"2":{"Location":"https://example.invalid/invalid.mp3"}}});
    assert!(rockdock::catalog::append_media_references(&db, &broken, &cancel).is_err());
    assert_eq!(rockdock::catalog::export_library(&db).unwrap(), after);
    assert_eq!(
        after["Playlists"][0]["Playlist Items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let report = rockdock::catalog::append_media_references(&db, &scan.library, &cancel).unwrap();
    assert_eq!(report["added"], 0);
    assert_eq!(report["duplicates"], 2);
    assert_eq!(rockdock::catalog::export_library(&db).unwrap(), after);
    assert!(
        rockdock::catalog::append_media_references(&db, &scan.library, &AtomicBool::new(true))
            .is_err()
    );
    assert_eq!(fs::read(a).unwrap(), first_bytes);
    assert_eq!(fs::read(b).unwrap(), second_bytes);
}

#[test]
fn incremental_reference_snapshot_detects_changes_and_preserves_catalog(){
    use rockdock::{catalog,folder};
    let lab=Lab::new("incremental");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let a=source.join("a.wav");let b=source.join("b.wav");let c=source.join("c.wav");
    write_silent_wav(&a,"Unchanged");write_silent_wav(&b,"Original");
    let flag=AtomicBool::new(false);
    let first=folder::scan(&source,&flag,|_,_|{}).unwrap();
    let db=lab.0.join("library.sqlite");catalog::build_catalog(&first.library,&db).unwrap();
    let initial=catalog::export_library(&db).unwrap();
    let known=catalog::reference_snapshot(&db).unwrap();
    assert_eq!(known.paths.len(),2);assert!(known.paths.values().all(|v|v.fingerprint.is_some()));
    std::thread::sleep(std::time::Duration::from_millis(2));
    let size=fs::metadata(&b).unwrap().len();write_silent_wav(&b,"Altered!");
    assert_eq!(fs::metadata(&b).unwrap().len(),size);
    write_silent_wav(&c,"Brand new");
    let source_bytes=[fs::read(&a).unwrap(),fs::read(&b).unwrap(),fs::read(&c).unwrap()];
    let scan=folder::scan_with_known(&source,&flag,&known.paths,|_,_|{}).unwrap();
    assert_eq!((scan.imported,scan.existing_unchanged,scan.existing_changed,scan.existing_unverified),(1,1,1,0));
    assert_eq!(scan.library["Tracks"]["1"]["Name"],"Brand new");
    let report=catalog::append_media_references_checked(&db,&scan.library,&flag,&known).unwrap();
    assert_eq!(report["added"],1);
    let effective=catalog::export_library(&db).unwrap();
    assert_eq!(effective["Tracks"]["1"],initial["Tracks"]["1"]);assert_eq!(effective["Tracks"]["2"],initial["Tracks"]["2"]);
    assert_eq!(effective["Tracks"]["3"]["Name"],"Brand new");
    assert_eq!(catalog::playlist_page(&db,0,10,0,"").unwrap()["rows"].as_array().unwrap().len(),3);
    assert_eq!([fs::read(&a).unwrap(),fs::read(&b).unwrap(),fs::read(&c).unwrap()],source_bytes);
    let again=catalog::reference_snapshot(&db).unwrap();
    let repeated=folder::scan_files_with_known(&[a.clone(),b.clone(),c.clone()],&flag,&again.paths,|_,_|{}).unwrap();
    assert_eq!((repeated.imported,repeated.existing_unchanged,repeated.existing_changed),(0,2,1));
    let mut legacy=first.library.clone();
    for raw in legacy["Tracks"].as_object_mut().unwrap().values_mut(){raw.as_object_mut().unwrap().remove("RockDock Source Fingerprint");}
    let legacy_db=lab.0.join("legacy.sqlite");catalog::build_catalog(&legacy,&legacy_db).unwrap();
    let legacy_snapshot=catalog::reference_snapshot(&legacy_db).unwrap();
    let legacy_scan=folder::scan_with_known(&source,&flag,&legacy_snapshot.paths,|_,_|{}).unwrap();
    assert_eq!((legacy_scan.imported,legacy_scan.existing_unverified,legacy_scan.existing_changed),(1,2,0));
    fs::write(&b,b"changed size").unwrap();
    let legacy_scan=folder::scan_with_known(&source,&flag,&legacy_snapshot.paths,|_,_|{}).unwrap();
    assert_eq!((legacy_scan.imported,legacy_scan.existing_unverified,legacy_scan.existing_changed),(1,1,1));
    assert!(folder::scan_with_known(&source,&AtomicBool::new(true),&known.paths,|_,_|{}).is_err());
    // A replacement catalog is never allowed to receive an append calculated
    // against the previous catalog's skip list.
    let replacement=lab.0.join("replacement.sqlite");catalog::build_catalog(&first.library,&replacement).unwrap();
    fs::rename(&db,lab.0.join("original-backup.sqlite")).unwrap();fs::rename(&replacement,&db).unwrap();
    let before=fs::read(&db).unwrap();
    assert!(catalog::append_media_references_checked(&db,&scan.library,&flag,&known).is_err());
    assert_eq!(fs::read(&db).unwrap(),before);
}

#[test]
#[ignore="explicit synthetic warm-cache benchmark; no real collection"]
fn benchmark_incremental_reference_scan(){
    let lab=Lab::new("incremental-bench");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let count=4000usize;
    for n in 0..count{write_silent_wav(&source.join(format!("{n:05}.wav")),"Fictional metadata");}
    let flag=AtomicBool::new(false);
    let first=rockdock::folder::scan(&source,&flag,|_,_|{}).unwrap();
    let db=lab.0.join("catalog.sqlite");rockdock::catalog::build_catalog(&first.library,&db).unwrap();drop(first);
    let t=std::time::Instant::now();
    let full=rockdock::folder::scan(&source,&flag,|_,_|{}).unwrap();
    let full_time=t.elapsed();assert_eq!(full.imported,count);drop(full);
    let t=std::time::Instant::now();
    let known=rockdock::catalog::reference_snapshot(&db).unwrap();
    let incremental=rockdock::folder::scan_with_known(&source,&flag,&known.paths,|_,_|{}).unwrap();
    let incremental_time=t.elapsed();
    assert_eq!(incremental.imported,0);assert_eq!(incremental.existing_unchanged,count);
    println!("Synthetic warm repeated scan: {count} files, full {:.3}s, reference snapshot+skip {:.3}s ({:.2}x)",full_time.as_secs_f64(),incremental_time.as_secs_f64(),full_time.as_secs_f64()/incremental_time.as_secs_f64());
}

#[test]
fn empty_libraries_have_distinct_ids_and_accept_append(){
    use rockdock::{catalog,folder};
    let lab=Lab::new("empty");let a=lab.0.join("a.sqlite");let b=lab.0.join("b.sqlite");
    catalog::create_empty_library(&a,"Rock").unwrap();catalog::create_empty_library(&b,"Jazz").unwrap();
    let x=catalog::export_library(&a).unwrap();let y=catalog::export_library(&b).unwrap();
    assert_eq!(x["RockDock Library Name"],"Rock");assert_eq!(y["RockDock Library Name"],"Jazz");
    assert_ne!(x["Library Persistent ID"],y["Library Persistent ID"]);assert!(x["Tracks"].as_object().unwrap().is_empty());
    let before=fs::read(&a).unwrap();assert!(catalog::create_empty_library(&a,"Overwrite").is_err());assert_eq!(fs::read(&a).unwrap(),before);
    let source=lab.0.join("source");fs::create_dir(&source).unwrap();write_silent_wav(&source.join("song.wav"),"Fictional");
    let flag=AtomicBool::new(false);let snapshot=catalog::reference_snapshot(&a).unwrap();
    let scan=folder::scan_with_known(&source,&flag,&snapshot.paths,|_,_|{}).unwrap();
    assert_eq!(catalog::append_media_references_checked(&a,&scan.library,&flag,&snapshot).unwrap()["added"],1);
    assert_eq!(catalog::playlist_page(&a,0,10,0,"").unwrap()["rows"].as_array().unwrap().len(),1);
    assert!(catalog::export_library(&b).unwrap()["Tracks"].as_object().unwrap().is_empty());
}

#[test]
fn incremental_managed_copy_organizes_duplicates_and_preserves_catalog(){
    use rockdock::{catalog,folder};
    use serde_json::json;
    use sha2::{Digest,Sha256};
    let lab=Lab::new("managed-incremental");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let a=source.join("original.wav");write_silent_wav(&a,"Original");
    let db=lab.0.join("catalog.sqlite");let media=lab.0.join("Managed");
    let cancel=AtomicBool::new(false);
    folder::import_managed(&source,&media,&db,&cancel,|_,_,_|{}).unwrap();
    let first_copy=media.join("Fictional Artist/Fictional Album/original.wav");let current=fs::read(&first_copy).unwrap();
    // Keep an existing sequence unchanged while master gains only new tracks.
    catalog::create_local_playlist(&db,"Repeat old",&["1".into(),"1".into()]).unwrap();
    let baseline=catalog::export_library(&db).unwrap();
    let left=source.join("left");let right=source.join("right");fs::create_dir(&left).unwrap();fs::create_dir(&right).unwrap();
    let b=left.join("same.wav");let c=right.join("same.wav");write_silent_wav(&b,"New B");write_silent_wav(&c,"New C");
    let bbytes=fs::read(&b).unwrap();let cbytes=fs::read(&c).unwrap();
    let r=folder::append_managed_folder(&db,&source,&media,&cancel,|_,_,_|{}).unwrap();
    assert_eq!(r["added"],2);assert_eq!(r["unchanged"],1);assert_eq!(r["library_count"],3);
    assert_eq!(r["copied_bytes"],bbytes.len()+cbytes.len());
    let batch=PathBuf::from(r["batch"].as_str().unwrap());assert!(batch.starts_with(media.join("Ajouts")));
    let copies=batch.join("Fictional Artist/Fictional Album");
    assert_eq!(fs::read_dir(&copies).unwrap().count(),2);
    assert!(copies.join("same.wav").exists());assert_eq!(fs::read_dir(&media.join("Ajouts")).unwrap().count(),1);
    let result=catalog::export_library(&db).unwrap();
    assert_eq!(result["Tracks"]["1"],baseline["Tracks"]["1"]);assert_eq!(result["Playlists"][1],baseline["Playlists"][1]);
    assert_eq!(result["Playlists"][0]["Playlist Items"],json!([{"Track ID":1},{"Track ID":2},{"Track ID":3}]));
    for id in ["2","3"]{
        let t=&result["Tracks"][id];
        assert_eq!(t["RockDock Managed Copy"],true);
        let original=catalog::media_uri(&db,id).unwrap();assert!(original.contains("/Ajouts/"));
        let copied=catalog::decode_local_file_uri(t["Location"].as_str().unwrap()).unwrap();
        let old=catalog::decode_local_file_uri(t["RockDock Original Location"].as_str().unwrap()).unwrap();
        let bytes=fs::read(&copied).unwrap();assert_eq!(bytes,fs::read(&old).unwrap());
        assert_eq!(t["RockDock Copy SHA256"],format!("{:x}",Sha256::digest(&bytes)));
    }
    assert_eq!(fs::read(&a).unwrap(),current);assert_eq!(fs::read(&first_copy).unwrap(),current);
    assert_eq!(fs::read(&b).unwrap(),bbytes);assert_eq!(fs::read(&c).unwrap(),cbytes);
    let rpt=folder::append_managed_files(&db,&[b.clone(),c.clone(),a.clone()],&media,&cancel,|_,_,_|{}).unwrap();
    assert_eq!(rpt["added"],0);assert_eq!(rpt["unchanged"],3);assert!(rpt["batch"].is_null());
    assert_eq!(fs::read_dir(&media.join("Ajouts")).unwrap().count(),1);
    assert_eq!(catalog::export_library(&db).unwrap(),result);
    // Repeating in reference mode must also skip original paths of copies.
    let s=catalog::reference_snapshot(&db).unwrap();
    assert_eq!(folder::scan_with_known(&source,&cancel,&s.paths,|_,_|{}).unwrap().imported,0);
}

#[test]
fn incremental_copy_cancel_destination_race_symlink_and_source_change(){
    use rockdock::{catalog,folder};
    use std::sync::atomic::Ordering;
    let lab=Lab::new("managed-fail");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let a=source.join("song.wav");write_silent_wav(&a,"Silence");let bytes=fs::read(&a).unwrap();
    let db=lab.0.join("catalog.sqlite");catalog::create_empty_library(&db,"Managed").unwrap();let before=fs::read(&db).unwrap();
    let cancel=AtomicBool::new(false);let media=lab.0.join("Cancel root");
    assert!(folder::append_managed_folder(&db,&source,&media,&cancel,|phase,done,_|if phase=="copy"&&done==1{cancel.store(true,Ordering::Relaxed)}).is_err());
    assert!(!media.exists());assert_eq!(fs::read(&db).unwrap(),before);assert_eq!(fs::read(&a).unwrap(),bytes);
    cancel.store(false,Ordering::Relaxed);
    let raced=lab.0.join("Race root");
    let result=folder::append_managed_folder(&db,&source,&raced,&cancel,|phase,done,_|{
        if phase=="copy"&&done==1{
            let additions=raced.join("Ajouts");
            let stage=fs::read_dir(&additions).unwrap().map(|e|e.unwrap().file_name().into_string().unwrap()).find(|s|s.starts_with(".rockdock-")).unwrap();
            let name=stage.strip_prefix(".rockdock-").unwrap().strip_suffix(".stage").unwrap();
            let collision=additions.join(name);fs::create_dir(&collision).unwrap();fs::write(collision.join("unrelated.txt"),b"do not touch").unwrap();
        }
    });
    assert!(result.is_err());assert_eq!(fs::read(&db).unwrap(),before);
    let dirs=fs::read_dir(raced.join("Ajouts")).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();
    assert_eq!(dirs.len(),1);assert_eq!(fs::read(dirs[0].join("unrelated.txt")).unwrap(),b"do not touch");assert!(!dirs[0].file_name().unwrap().to_string_lossy().starts_with(".rockdock-"));
    let outside=lab.0.join("Outside");fs::create_dir(&outside).unwrap();fs::write(outside.join("keep"),b"sentinel").unwrap();
    let symlink=lab.0.join("Symlink root");std::os::unix::fs::symlink(&outside,&symlink).unwrap();
    assert!(folder::append_managed_folder(&db,&source,&symlink,&cancel,|_,_,_|{}).is_err());
    let aroot=lab.0.join("Unsafe additions");fs::create_dir(&aroot).unwrap();std::os::unix::fs::symlink(&outside,aroot.join("Ajouts")).unwrap();
    assert!(folder::append_managed_folder(&db,&source,&aroot,&cancel,|_,_,_|{}).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(),1);assert_eq!(fs::read(outside.join("keep")).unwrap(),b"sentinel");
    let changed=lab.0.join("Changed root");
    assert!(folder::append_managed_files(&db,&[a.clone()],&changed,&cancel,|phase,done,_|{
        if phase=="copy"&&done==1{write_silent_wav(&a,"Externally changed after copy")}
    }).is_err());
    assert!(!changed.exists());assert_eq!(fs::read(&db).unwrap(),before);
    assert_ne!(fs::read(&a).unwrap(),bytes); // only test actor changed it
}

#[test]
fn concurrent_reference_append_aborts_managed_publish_without_overwriting(){
    use rockdock::{catalog,folder};
    let lab=Lab::new("managed-race-db");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let file=source.join("song.wav");write_silent_wav(&file,"Fictional");
    let db=lab.0.join("catalog.sqlite");catalog::create_empty_library(&db,"Safe").unwrap();let media=lab.0.join("Managed");
    let cancel=AtomicBool::new(false);
    let result=folder::append_managed_files(&db,&[file.clone()],&media,&cancel,|phase,done,_|{
        if phase=="copy"&&done==1{
            let scan=folder::scan_files(&[file.clone()],&cancel,|_,_|{}).unwrap();
            assert_eq!(catalog::append_media_references(&db,&scan.library,&cancel).unwrap()["added"],1);
        }
    });
    assert!(result.is_err());assert!(!media.exists());
    let library=catalog::export_library(&db).unwrap();
    assert_eq!(library["Tracks"].as_object().unwrap().len(),1);assert!(library["Tracks"]["1"].get("RockDock Managed Copy").is_none());
    assert_eq!(catalog::decode_local_file_uri(library["Tracks"]["1"]["Location"].as_str().unwrap()).unwrap(),file);
}

#[test]
fn recording_mbid_is_not_release_track_mbid(){
    use lofty::{tag::{ItemKey,Tag,TagExt,TagType},config::WriteOptions};
    let lab=Lab::new("recording-mbid");
    let p=lab.0.join("tagged.flac");
    fs::copy("tests/fixtures/synthetic-silence.flac",&p).unwrap();
    let mut tag=Tag::new(TagType::VorbisComments);
    let recording="11111111-1111-1111-1111-111111111111";
    let release_track="22222222-2222-2222-2222-222222222222";
    assert!(tag.insert_text(ItemKey::MusicBrainzRecordingId,recording.into()));
    assert!(tag.insert_text(ItemKey::MusicBrainzTrackId,release_track.into()));
    tag.save_to_path(&p,WriteOptions::default()).unwrap();
    let before=fs::read(&p).unwrap();
    let scan=rockdock::folder::scan(&lab.0,&AtomicBool::new(false),|_,_|{}).unwrap();
    let raw=&scan.library["Tracks"]["1"];
    assert_eq!(raw["MusicBrainz Recording ID"],recording);
    assert_ne!(raw["MusicBrainz Recording ID"],release_track);
    assert_eq!(before,fs::read(&p).unwrap());
}

#[test]
fn batched_scan_preserves_order_and_incremental_semantics() {
    use std::sync::atomic::Ordering;
    let lab=Lab::new("ordered-batches");
    let source=lab.0.join("source");
    fs::create_dir(&source).unwrap();
    for i in 0..71 {
        let path=source.join(format!("{i:03}.wav"));
        if i%13==0 { fs::write(path,b"invalid media").unwrap(); }
        else { write_silent_wav(&path,&format!("Test {i:03}")); }
    }
    // Interleave another warning type; don't reorder the warning list around
    // a deferred metadata batch.
    std::os::unix::fs::symlink(source.join("001.wav"),source.join("005a.wav")).unwrap();
    let cancel=AtomicBool::new(false);
    let mut progress=Vec::new();
    let scan=rockdock::folder::scan(&source,&cancel,|a,b|progress.push((a,b))).unwrap();
    assert_eq!(scan.imported,65);
    assert_eq!(scan.warnings.len(),7);
    assert!(scan.warnings[0]["path"].as_str().unwrap().ends_with("000.wav"));
    assert!(scan.warnings[1]["path"].as_str().unwrap().ends_with("005a.wav"));
    assert!(progress.windows(2).all(|w|w[0].0<=w[1].0&&w[0].1<=w[1].1));
    assert_eq!(progress.last(),Some(&(71,65)));
    let mut expected=1;
    for i in 0..71 {
        if i%13==0 {continue}
        assert_eq!(scan.library["Tracks"][expected.to_string()]["Name"],format!("Test {i:03}"));
        expected+=1;
    }
    let db=lab.0.join("ordered.sqlite");
    rockdock::catalog::build_catalog(&scan.library,&db).unwrap();
    let snapshot=rockdock::catalog::reference_snapshot(&db).unwrap();
    let second=rockdock::folder::scan_with_known(&source,&cancel,&snapshot.paths,|_,_|{}).unwrap();
    assert_eq!(second.imported,0);
    assert_eq!(second.existing_unchanged,65);
    let cancelled=rockdock::folder::scan(&source,&cancel,|_,_|cancel.store(true,Ordering::Relaxed));
    assert!(cancelled.is_err());
}
