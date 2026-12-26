// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::catalog::*;
use serde_json::json;
use std::fs;
#[test]
fn sort_full_catalog_and_playlist_preserve_position_and_cascade() {
    let d = std::env::temp_dir().join(format!("rockdock-sorting-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Zulu","Artist":"Band A","Album":"Same","Genre":"Rock","Year":1990},"2":{"Track ID":2,"Name":"Alpha","Artist":"Band B","Album":"Same","Genre":"Jazz","Year":2000},"3":{"Track ID":3,"Name":"Beta","Artist":"Band A","Album":"Other","Genre":"Rock","Year":1980}},"Playlists":[{"Name":"Mix","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1},{"Track ID":3}]}]}),&db).unwrap();
    let f = ColumnFilters::default();
    let p = sorted_tracks(&db, None, None, false, &f, "title", false, 1, 1, "").unwrap();
    assert_eq!(p["rows"][0]["title"], "Beta");
    assert_eq!(p["library_count"], 3);
    let p = sorted_tracks(&db, Some(0), None, false, &f, "title", true, 10, 0, "").unwrap();
    assert_eq!(p["rows"][0]["position"], "0");
    assert_eq!(p["rows"][1]["position"], "2");
    let p = sorted_tracks(&db, Some(0), None, false, &f, "position", false, 10, 0, "").unwrap();
    assert_eq!(p["rows"][1]["track_id"], "2");
    let f = ColumnFilters {
        genre: Some("Rock".into()),
        ..Default::default()
    };
    let g = column_groups(&db, "artist", &f, 100, 0, "").unwrap();
    assert_eq!(g["count"], 1);
    assert_eq!(g["rows"][0]["key"], "Band A");
    let p = sorted_tracks(&db, None, None, false, &f, "year", false, 10, 0, "").unwrap();
    assert_eq!(p["rows"][0]["track_id"], "3");
    let p = sorted_tracks(&db, None, None, false, &f, "title", false, 10, 0, "Zulu").unwrap();
    assert_eq!(p["library_count"], 1);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn reference_artist_order_uses_disc_and_track_numbers() {
    let d = std::env::temp_dir().join(format!("rockdock-artist-order-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"Zulu","Artist":"Alpha","Album":"One","Disc Number":1,"Track Number":1},
        "2":{"Track ID":2,"Name":"Aardvark","Artist":"Alpha","Album":"One","Disc Number":1,"Track Number":2},
        "3":{"Track ID":3,"Name":"A","Artist":"12 Fictional","Album":"Two","Track Number":1}
    }}),&db).unwrap();
    let rows = sorted_tracks(
        &db,
        None,
        None,
        false,
        &ColumnFilters::default(),
        "default",
        false,
        10,
        0,
        "",
    )
    .unwrap()["rows"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        rows.iter()
            .map(|r| r["track_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["1", "2", "3"]
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn artist_detail_bounded_groups_and_track_order() {
    let d = std::env::temp_dir().join(format!("rockdock-artist-detail-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    build_catalog(
        &json!({"Tracks":{
            "1":{"Track ID":1,"Name":"Last A","Artist":"Band","Album":"A","Track Number":2},
            "2":{"Track ID":2,"Name":"First Z","Artist":"Band","Album":"A","Track Number":1},
            "3":{"Track ID":3,"Name":"Other","Artist":"Band","Album":"B","Track Number":1},
            "4":{"Track ID":4,"Name":"Unrelated","Artist":"Other","Album":"A"}
        }}),
        &db,
    )
    .unwrap();
    let p = artist_detail(&db, "Band", 0, 2).unwrap();
    assert_eq!(p["library_count"], 3);
    assert_eq!(p["album_count"], 2);
    assert_eq!(p["albums"][0]["count"], 2);
    assert_eq!(p["rows"][0]["track_id"], "2");
    assert_eq!(
        artist_detail(&db, "Band", 2, 2).unwrap()["rows"][0]["track_id"],
        "3"
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn search_actual_unicode_metadata_and_sort_aliases_across_views(){
    let d=std::env::temp_dir().join(format!("rockdock-search-unicode-{}",std::process::id()));fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"Étoile du soir","Sort Name":"Star","Artist":"Les Astres","Sort Artist":"Astres","Album":"Ciel","Album Artist":"Collectif","Composer":"Émile","Genre":"Rock","Date Added":{"$type":"date","value":"2020-01-01T00:00:00Z"}},
        "2":{"Track ID":2,"Name":"Étoile lointaine","Artist":"Autre","Album":"Ciel","Genre":"Jazz"},
        "3":{"Track ID":3,"Name":"100% réel _","Artist":"Fictif","Album":"Littéral","Genre":"Rock"}
    },"Playlists":[{"Name":"Repeats","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1}]}]}),&db).unwrap();
    let f=ColumnFilters::default();
    assert_eq!(sorted_tracks(&db,None,None,false,&f,"default",false,100,0,"ÉTOILE Les Astres").unwrap()["library_count"],1);
    assert_eq!(page(&db,100,0,"Star collectif").unwrap()["library_count"],1);
    assert_eq!(page(&db,100,0,"\"ÉTOILE du soir\"").unwrap()["library_count"],1);
    assert_eq!(playlist_page(&db,0,100,0,"ÉMILE ÉTOILE").unwrap()["library_count"],2);
    assert_eq!(facets(&db,"albums",100,0,"ÉMILE").unwrap()["count"],1);
    assert_eq!(column_groups(&db,"artist",&f,100,0,"ÉMILE").unwrap()["count"],1);
    assert_eq!(recent_page(&db,100,0,"ÉTOILE").unwrap()["library_count"],1);
    assert_eq!(page(&db,100,0,"100% _").unwrap()["library_count"],1);
    assert_eq!(page(&db,100,0,"missing").unwrap()["library_count"],0);
    assert!(page(&db,100,0,&"a".repeat(2050)).is_err());
    edit_track_metadata(&db,&["1".into()],&json!({"Name":"Comète noire","Composer":"Nouveau"})).unwrap();
    assert_eq!(page(&db,100,0,"COMÈTE nouveau").unwrap()["library_count"],1);
    assert_eq!(page(&db,100,0,"ÉMILE").unwrap()["library_count"],0);
    undo_track_metadata(&db,"1").unwrap();assert_eq!(page(&db,100,0,"ÉMILE").unwrap()["library_count"],1);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn compilation_album_artist_identity_shared_by_grid_columns_and_preview(){
    let d=std::env::temp_dir().join(format!("rockdock-album-artist-{}",std::process::id()));fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"A","Artist":"Solo Z","Album Artist":"Various","Album":"Compilation","Track Number":1,"Total Time":1000},
        "2":{"Track ID":2,"Name":"B","Artist":"Solo A","Album Artist":"Various","Album":"Compilation","Track Number":2,"Total Time":1000},
        "3":{"Track ID":3,"Name":"Other","Artist":"Unrelated","Album":"Compilation","Total Time":1000}
    },"Playlists":[{"Name":"Mixture","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":3}]}]}),&db).unwrap();
    let albums=facets(&db,"albums",100,0,"").unwrap();assert_eq!(albums["count"],2);
    assert!(albums["rows"].as_array().unwrap().iter().any(|v|v["secondary"]=="Various"&&v["count"]=="2"));
    let page=facet_tracks(&db,"albums","Compilation","Various",100,0,"").unwrap();assert_eq!(page["library_count"],2);assert_eq!(page["rows"][0]["track_id"],"1");
    let f=ColumnFilters{album:Some("Compilation".into()),album_artist:Some("Various".into()),..Default::default()};
    assert_eq!(sorted_tracks(&db,None,None,false,&f,"default",false,100,0,"").unwrap()["library_count"],2);
    assert!(column_groups(&db,"album",&ColumnFilters::default(),100,0,"").unwrap()["rows"].as_array().unwrap().iter().any(|v|v["secondary"]=="Various"&&v["count"]=="2"));
    let selection=MusicSelection{all:false,playlists:vec![],facets:vec![SelectedFacet{kind:"albums".into(),key:"Compilation".into(),secondary:"Various".into()}]};
    assert_eq!(music_selection_preview(&db,&selection).unwrap()["unique_tracks"],2);
    assert_eq!(playlist_summary(&db,0).unwrap()["cover_ids"],json!(["1","3"]));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn additional_table_columns_preserve_metadata_and_sort_numeric_dates_and_text(){
    let d=std::env::temp_dir().join(format!("rockdock-extra-columns-{}",std::process::id()));fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Tracks":{
        "1":{"Track ID":1,"Name":"A","Artist":"Band","Composer":"Zulu","Disc Number":2,"Track Number":3,"BPM":140,"Size":1000,"Bit Rate":320,"Sample Rate":44100,"Date Added":{"$type":"date","value":"2020-01-02T00:00:00Z"}},
        "2":{"Track ID":2,"Name":"B","Artist":"Band","Composer":"Alpha","Disc Number":1,"Track Number":2,"BPM":80,"Size":500,"Bit Rate":192,"Sample Rate":48000,"Date Added":{"$type":"date","value":"2010-01-02T00:00:00Z"}}
    }}),&db).unwrap();
    let f=ColumnFilters::default();
    for key in ["composer","disc","track","bpm","size","bit_rate","date_added"]{
        let p=sorted_tracks(&db,None,None,false,&f,key,false,100,0,"").unwrap();assert_eq!(p["rows"][0]["track_id"],"2","{key}");
    }
    let p=sorted_tracks(&db,None,None,false,&f,"sample_rate",false,100,0,"").unwrap();assert_eq!(p["rows"][0]["track_id"],"1");
    assert_eq!(p["rows"][0]["composer"],"Zulu");assert_eq!(p["rows"][0]["bpm"],140);assert_eq!(p["rows"][0]["date_added"],"2020-01-02T00:00:00Z");
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn captured_playback_scope_uses_exact_filters_order_and_occurrences(){
    use rockdock::playback::{Occurrence,ShuffleCycle};
    let d=std::env::temp_dir().join(format!("rockdock-playback-scope-{}",std::process::id()));fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    build_catalog(&json!({"Library Persistent ID":"000000000000A001","Tracks":{
        "1":{"Track ID":1,"Name":"Étoile B","Artist":"Band","Album":"A","Genre":"Rock"},
        "2":{"Track ID":2,"Name":"Étoile A","Artist":"Band","Album":"A","Genre":"Rock"},
        "3":{"Track ID":3,"Name":"Else","Artist":"Other","Album":"B","Genre":"Jazz"}},
        "Playlists":[{"Name":"Repeats","Playlist Persistent ID":"000000000000A002","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1},{"Track ID":3}]}]}),&db).unwrap();
    let f=ColumnFilters{genre:Some("Rock".into()),..Default::default()};
    let snap=playback_occurrences(&db,Some(0),None,false,&f,"title",false,"ÉTOILE").unwrap();
    assert_eq!(snap,vec![Occurrence{track_id:"2".into(),position:Some(1)},Occurrence{track_id:"1".into(),position:Some(0)},Occurrence{track_id:"1".into(),position:Some(2)}]);
    let page=sorted_tracks(&db,Some(0),None,false,&f,"title",false,3,0,"ÉTOILE").unwrap();
    for (i,r) in page["rows"].as_array().unwrap().iter().enumerate(){assert_eq!(snap[i].track_id,r["track_id"]);assert_eq!(snap[i].position.unwrap().to_string(),r["position"])}
    let mut shuffle=ShuffleCycle::new(snap.clone(),1,&snap[1],42).unwrap();
    // Editing the playlist after capture cannot invent/repeat another entry
    // in the already planned cycle.
    edit_playlist(&db,0,PlaylistEdit::AppendMany(vec!["3".into()])).unwrap();
    let result=shuffle.preview(12);let rows=playback_occurrence_rows(&db,&result).unwrap();
    assert_eq!(rows.len(),2);assert_eq!(rows[0]["scope_index"],result[0].0);
    assert_eq!(rows[0]["track_id"],result[0].1.track_id);
    assert_eq!(rows[1]["position"],result[1].1.position.unwrap().to_string());
    assert!(shuffle.take(false).is_some()&&shuffle.take(false).is_some()&&shuffle.take(false).is_none());
    fs::remove_dir_all(d).unwrap();
}
