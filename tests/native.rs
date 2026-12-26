// SPDX-License-Identifier: AGPL-3.0-only
use serde_json::json;
use std::{fs, path::Path, process::Command};

#[test]
fn imports_fictional_library() {
    let source = Path::new("tests/fixtures/native.xml");
    let original = fs::read(source).unwrap();
    let lib = rockdock::import_xml(source).unwrap();
    assert_eq!(lib["Tracks"]["1"]["Name"], "Fictional Rock & Roll");
    assert_eq!(lib["Tracks"]["1"]["Rating"], 100);
    assert_eq!(lib["Tracks"]["1"]["Date Added"]["$type"], "date");
    assert_eq!(lib["Playlists"][1]["Parent Persistent ID"], "FOLDER");
    assert_eq!(lib["Playlists"][1]["Smart Info"]["base64"], "YWJj");
    assert_eq!(
        lib["Playlists"][1]["Playlist Items"],
        json!([{"Track ID":1},{"Track ID":2},{"Track ID":1}])
    );
    assert!(
        rockdock::summary(&lib)
            .unwrap()
            .contains("Références sans morceau : 1")
    );
    assert_eq!(fs::read(source).unwrap(), original);
}

#[test]
fn cli_reads_source_only() {
    let out = Command::new(env!("CARGO_BIN_EXE_rockdock"))
        .args(["import-xml", "tests/fixtures/native.xml", "--json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["Tracks"]["1"]["Play Count"], 12);
}

#[test]
fn malformed_or_entities_are_rejected() {
    let path =
        std::env::temp_dir().join(format!("rockdock-native-test-{}.xml", std::process::id()));
    fs::write(&path, "<plist><dict>").unwrap();
    assert!(rockdock::import_xml(&path).is_err());
    fs::write(&path, r#"<!DOCTYPE plist [<!ENTITY unwanted SYSTEM "file:///dev/null">]><plist><dict><key>Tracks</key><dict/><key>X</key><string>&unwanted;</string></dict></plist>"#).unwrap();
    assert!(rockdock::import_xml(&path).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn indexed_cache_and_no_overwrite() {
    use rockdock::catalog::{build_catalog, page};
    let source = Path::new("tests/fixtures/native.xml");
    let db =
        std::env::temp_dir().join(format!("rockdock-cache-test-{}.sqlite", std::process::id()));
    let library = rockdock::import_xml(source).unwrap();
    build_catalog(&library, &db).unwrap();
    use std::os::unix::fs::MetadataExt;
    assert_eq!(fs::metadata(&db).unwrap().mode()&0o777,0o600);
    let exported=db.with_extension("xml");
    rockdock::export::write_xml_new(&library,&exported).unwrap();
    let xml_before=fs::read(&exported).unwrap();
    assert_eq!(fs::metadata(&exported).unwrap().mode()&0o777,0o600);
    assert!(rockdock::export::write_xml_new(&library,&exported).is_err());
    assert_eq!(fs::read(&exported).unwrap(),xml_before);
    fs::remove_file(exported).unwrap();
    let original = fs::read(&db).unwrap();
    let rows = page(&db, 100, 0, "fictional").unwrap();
    assert_eq!(rows["library_count"], 1);
    assert_eq!(rows["rows"][0]["track_id"], "1");
    assert_eq!(
        page(&db, 100, 0, "unmatched").unwrap()["rows"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert!(build_catalog(&library, &db).is_err());
    assert_eq!(fs::read(&db).unwrap(), original);
    assert!(page(&db, 1001, 0, "").is_err());
    fs::remove_file(db).unwrap();
}

#[test]
fn preview_playlist_sync_non_destructive() {
    use rockdock::sync::{Decision, Playlist, plan_playlists};
    use std::collections::BTreeMap;
    let p = |id: &str, tracks: &[&str]| Playlist {
        stable_id: id.into(),
        title: id.into(),
        tracks: tracks.iter().map(|s| s.to_string()).collect(),
    };
    let before = BTreeMap::from([
        ("A".into(), p("A", &["1"])),
        ("B".into(), p("B", &["2"])),
        ("C".into(), p("C", &["3"])),
    ]);
    let mut host = before.clone();
    let mut dev = before.clone();
    dev.insert("A".into(), p("A", &["1", "2", "1"]));
    dev.insert("N".into(), p("N", &["2", "1"]));
    host.insert("B".into(), p("B", &["2", "1"]));
    dev.insert("B".into(), p("B", &["1", "2"]));
    host.remove("C");
    let plan = plan_playlists(&before, &host, &dev);
    assert_eq!(plan["A"], Decision::ImportFromDevice);
    assert_eq!(plan["N"], Decision::ImportFromDevice);
    assert_eq!(plan["B"], Decision::ConflictBothChanged);
    assert_eq!(plan["C"], Decision::ReviewDeletion);
    assert_eq!(host["B"].tracks, ["2", "1"]);
    assert_eq!(dev["A"].tracks, ["1", "2", "1"]);
}

#[test]
fn bridge_order_identity_and_existing_media() {
    use rockdock::bridge::plan_from_files;
    let result = plan_from_files(
        Path::new("tests/fixtures/bridge.xml"),
        Path::new("tests/fixtures/bridge.json"),
    )
    .unwrap();
    assert_eq!(result.report["local_import"], "import_new_playlist");
    assert_eq!(result.report["unique_host_tracks_requiring_transfer"], 1);
    assert_eq!(result.report["transfer_host_track_ids"], json!([1]));
    assert_eq!(result.report["rows"][0]["target_track_id"], "POD-987");
    assert_eq!(
        result.report["rows"][1]["target_status"],
        "would_require_media_transfer"
    );
    assert_eq!(result.report["outbound_write_available"], false);
    let lib = result.derived_library.unwrap();
    assert_eq!(lib["Tracks"].as_object().unwrap().len(), 3);
    assert_eq!(lib["Playlists"][0]["Playlist Items"][0]["Track ID"], 3);
    assert_eq!(
        lib["Playlists"][1]["Playlist Items"],
        json!([{"Track ID":2},{"Track ID":1},{"Track ID":2},{"Track ID":1}])
    );
}
#[test]
fn bridge_refuses_unknown_or_conflicting_identity() {
    let src = Path::new("tests/fixtures/bridge.xml");
    let lib = rockdock::import_xml(src).unwrap();
    let mut snap: serde_json::Value =
        serde_json::from_slice(&fs::read("tests/fixtures/bridge.json").unwrap()).unwrap();
    snap["ipad"]["playlist"]["members"]
        .as_array_mut()
        .unwrap()
        .push(json!("UNKNOWN"));
    let plan = rockdock::bridge::plan(&lib, "test", &snap).unwrap();
    assert!(plan.derived_library.is_none());
    assert_eq!(plan.report["local_import"], "blocked_unresolved_source");
    snap["ipad"]["playlist"]["members"]
        .as_array_mut()
        .unwrap()
        .pop();
    snap["ipod"]["playlists"] = json!([{"id":"OTHER","title":"Road mix","members":["POD-987"]}]);
    let plan = rockdock::bridge::plan(&lib, "test", &snap).unwrap();
    assert!(plan.derived_library.is_some());
    assert_eq!(
        plan.report["target_playlist_action"],
        "review_same_name_distinct_playlist"
    );
    assert_eq!(plan.report["outbound_preview_complete"], false);
    snap["ipod"]["playlists"] = json!([]);
    snap["ipod"]["tracks"]
        .as_array_mut()
        .unwrap()
        .push(json!("UNMAPPED-TARGET"));
    let plan = rockdock::bridge::plan(&lib, "test", &snap).unwrap();
    assert_eq!(
        plan.report["rows"][1]["target_status"],
        "target_inventory_incomplete"
    );
    assert_eq!(plan.report["unique_host_tracks_requiring_transfer"], 0);
    snap["verified_mappings"][0]
        .as_object_mut()
        .unwrap()
        .remove("host_persistent_id");
    snap["verified_mappings"][0]["host_track_id"] = json!(2);
    let plan = rockdock::bridge::plan(&lib, "test", &snap).unwrap();
    assert!(plan.derived_library.is_none());
    snap["verified_mappings"][0]["explicitly_confirmed"] = json!(true);
    snap["verified_mappings"][0]["source_sha256"] = json!("test");
    let plan = rockdock::bridge::plan(&lib, "test", &snap).unwrap();
    assert!(plan.derived_library.is_some());
}
#[test]
fn bridge_cli_creates_new_catalog_only() {
    let out = std::env::temp_dir().join(format!(
        "rockdock-bridge-test-{}.sqlite",
        std::process::id()
    ));
    let input = Path::new("tests/fixtures/bridge.xml");
    let before = fs::read(input).unwrap();
    let proc = Command::new(env!("CARGO_BIN_EXE_rockdock"))
        .args([
            "bridge-import",
            input.to_str().unwrap(),
            "tests/fixtures/bridge.json",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        proc.status.success(),
        "{}",
        String::from_utf8_lossy(&proc.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&proc.stdout).unwrap();
    assert_eq!(report["member_count"], 4);
    assert_eq!(
        rockdock::catalog::page(&out, 100, 0, "").unwrap()["library_count"],
        3
    );
    let playlists = rockdock::catalog::playlists(&out).unwrap();
    assert_eq!(playlists.as_array().unwrap().len(), 2);
    assert_eq!(playlists[1]["name"], "Road mix");
    let imported = rockdock::catalog::playlist_page(&out, 1, 100, 0, "").unwrap();
    let rows = imported["rows"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["track_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["2", "1", "2", "1"]
    );
    assert_eq!(fs::read(input).unwrap(), before);
    fs::remove_file(out).unwrap();
}
