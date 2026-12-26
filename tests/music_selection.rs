// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::catalog::*;
use serde_json::json;
use std::fs;
#[test]
fn selection_unions_facets_playlists_without_duplicate_transfer_estimate() {
    let d = std::env::temp_dir().join(format!("rockdock-music-selection-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"A","Artist":"Band A","Album":"Same","Genre":"Rock","Size":100},"2":{"Track ID":2,"Name":"B","Artist":"Band B","Album":"Same","Genre":"Jazz","Size":200},"3":{"Track ID":3,"Name":"C","Artist":"Band A","Album":"Other","Genre":"Rock"}},"Playlists":[{"Name":"Mix","Playlist Items":[{"Track ID":1},{"Track ID":3},{"Track ID":1}]}]}),&db).unwrap();
    let s=serde_json::from_value(json!({"all":false,"playlists":[0],"facets":[{"kind":"albums","key":"Same","secondary":"Band B"},{"kind":"genres","key":"Rock"}]})).unwrap();
    let result = music_selection_preview(&db, &s).unwrap();
    assert_eq!(result["unique_tracks"], 3);
    assert_eq!(result["known_catalog_bytes"], 300);
    assert_eq!(result["unknown_size_tracks"], 1);
    assert_eq!(result["playlist_member_count"], 3);
    assert_eq!(result["unresolved_playlist_tracks"], 0);
    assert_eq!(result["transfer_bytes"], serde_json::Value::Null);
    let only = serde_json::from_value(
        json!({"all":false,"facets":[{"kind":"albums","key":"Same","secondary":"Band B"}]}),
    )
    .unwrap();
    assert_eq!(
        music_selection_preview(&db, &only).unwrap()["unique_tracks"],
        1
    );
    let all = serde_json::from_value(json!({"all":true})).unwrap();
    assert_eq!(
        music_selection_preview(&db, &all).unwrap()["unique_tracks"],
        3
    );
    let wrong = serde_json::from_value(json!({"all":false,"playlists":[42]})).unwrap();
    assert!(music_selection_preview(&db, &wrong).is_err());
    fs::remove_dir_all(d).unwrap();
}
