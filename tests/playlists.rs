// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::catalog::{self, LOCAL_PLAYLIST_OFFSET, PlaylistEdit};
use serde_json::json;
use std::fs;
#[test]
fn local_playlist_overlay_crud_and_undo() {
    let d = std::env::temp_dir().join(format!("rockdock-playlist-overlay-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    let lib = json!({"Library Persistent ID":"FICTIONAL","Tracks":{
        "1":{"Track ID":1,"Name":"A"},"2":{"Track ID":2,"Name":"B"},"3":{"Track ID":3,"Name":"C"}
    },"Playlists":[{"Name":"Original","Playlist Persistent ID":"SOURCE-PLAYLIST","Playlist Items":[{"Track ID":2},{"Track ID":1},{"Track ID":2}]}]});
    catalog::build_catalog(&lib, &db).unwrap();
    assert!(catalog::edit_local_playlist(&db, 0, PlaylistEdit::Delete).is_err());
    let id = catalog::copy_playlist(&db, 0, "Local copy").unwrap();
    assert!(id > LOCAL_PLAYLIST_OFFSET);
    let list = catalog::playlist_page(&db, id, 100, 0, "").unwrap();
    assert_eq!(
        list["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["track_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["2", "1", "2"]
    );
    catalog::edit_local_playlist(&db, id, PlaylistEdit::Append("3".into())).unwrap();
    catalog::edit_local_playlist(
        &db,
        id,
        PlaylistEdit::Move {
            from: 3,
            to: 0,
            expected_track: "3".into(),
        },
    )
    .unwrap();
    assert!(
        catalog::edit_local_playlist(
            &db,
            id,
            PlaylistEdit::Remove {
                position: 0,
                expected_track: "2".into()
            }
        )
        .is_err()
    );
    catalog::edit_local_playlist(
        &db,
        id,
        PlaylistEdit::Remove {
            position: 2,
            expected_track: "1".into(),
        },
    )
    .unwrap();
    catalog::edit_local_playlist(&db, id, PlaylistEdit::Rename("Edited mix".into())).unwrap();
    let exported = catalog::export_library(&db).unwrap();
    assert_eq!(exported["Playlists"][0], lib["Playlists"][0]);
    assert_eq!(exported["Tracks"], lib["Tracks"]);
    assert_eq!(exported["Playlists"][1]["Name"], "Edited mix");
    assert_eq!(
        exported["Playlists"][1]["Playlist Items"],
        json!([{"Track ID":3},{"Track ID":2},{"Track ID":2}])
    );
    catalog::edit_local_playlist(&db, id, PlaylistEdit::Delete).unwrap();
    assert_eq!(
        catalog::playlists(&db).unwrap().as_array().unwrap().len(),
        1
    );
    catalog::edit_local_playlist(&db, id, PlaylistEdit::Undo).unwrap();
    assert_eq!(
        catalog::playlists(&db).unwrap().as_array().unwrap().len(),
        2
    );
    assert_eq!(
        catalog::playlist_page(&db, id, 100, 0, "C").unwrap()["rows"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn media_categories_exact_album_artist_and_genre() {
    let d = std::env::temp_dir().join(format!("rockdock-media-facets-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    let lib = json!({"Tracks":{
        "1":{"Track ID":1,"Name":"Title","Artist":"Artist A","Album":"Same Album","Genre":"Rock","Date Added":{"$type":"date","value":"2020-01-01T00:00:00Z"}},
        "2":{"Track ID":2,"Name":"Other","Artist":"Artist B","Album":"Same Album","Genre":"Jazz","Date Added":{"$type":"date","value":"2025-01-01T00:00:00Z"}},
        "3":{"Track ID":3,"Name":"Unknown"}
    },"Playlists":[]});
    catalog::build_catalog(&lib, &db).unwrap();
    let albums = catalog::facets(&db, "albums", 100, 0, "Same Album").unwrap();
    assert_eq!(albums["count"], 2);
    assert_eq!(
        catalog::facet_tracks(&db, "albums", "Same Album", "Artist A", 100, 0, "").unwrap()["rows"]
            [0]["track_id"],
        "1"
    );
    let genre = catalog::facet_tracks(&db, "genres", "Jazz", "", 100, 0, "").unwrap();
    assert_eq!(genre["library_count"], 1);
    assert_eq!(genre["rows"][0]["track_id"], "2");
    let recent = catalog::recent_page(&db, 100, 0, "").unwrap();
    assert_eq!(recent["library_count"], 2);
    assert_eq!(recent["rows"][0]["track_id"], "2");
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn batch_append_preserves_order_and_rolls_back_unknown_member() {
    let d = std::env::temp_dir().join(format!("rockdock-batch-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let db = d.join("catalog.sqlite");
    catalog::build_catalog(
        &json!({"Tracks":{"1":{"Track ID":1,"Name":"A"},"2":{"Track ID":2,"Name":"B"}}}),
        &db,
    )
    .unwrap();
    let p = catalog::create_local_playlist(&db, "Mix", &[]).unwrap();
    catalog::edit_local_playlist(
        &db,
        p,
        PlaylistEdit::AppendMany(vec!["2".into(), "1".into(), "2".into()]),
    )
    .unwrap();
    assert!(
        catalog::edit_local_playlist(
            &db,
            p,
            PlaylistEdit::AppendMany(vec!["1".into(), "missing".into()])
        )
        .is_err()
    );
    let rows = catalog::playlist_page(&db, p, 100, 0, "").unwrap()["rows"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        rows.iter()
            .map(|r| r["track_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["2", "1", "2"]
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn imported_overlay_keeps_identity_occurrence_metadata_and_effective_reads() {
    let d=std::env::temp_dir().join(format!("rockdock-imported-overlay-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let db=d.join("catalog.sqlite");
    let ordinary=json!({"Name":"Road","Playlist Persistent ID":"0011223344556677","Parent Persistent ID":"FOLDER","Extra metadata":"retain",
        "Playlist Items":[{"Track ID":2,"Unknown Item Field":"first"},{"Track ID":1},{"Track ID":2,"Unknown Item Field":"second"}]});
    let smart=json!({"Name":"Smart","Playlist Persistent ID":"SMART","Smart Criteria":{"$type":"data","base64":"AA=="}});
    let folder=json!({"Name":"Folder","Playlist Persistent ID":"FOLDER","Folder":true});
    let system=json!({"Name":"System","Playlist Persistent ID":"SYSTEM","Master":true});
    let dupe=json!({"Name":"Ambiguous","Playlist Persistent ID":"DUPE"});
    let lib=json!({"Tracks":{"1":{"Track ID":1,"Name":"A"},"2":{"Track ID":2,"Name":"B"},"3":{"Track ID":3,"Name":"C"}},
        "Playlists":[ordinary,smart,folder,system,dupe,dupe]});
    catalog::build_catalog(&lib,&db).unwrap();
    assert!(catalog::playlist_editable(&db,0).unwrap());
    for n in 1..=5{
        assert!(!catalog::playlist_editable(&db,n).unwrap());
        assert!(catalog::edit_playlist(&db,n,PlaylistEdit::Rename("No".into())).is_err());
    }
    let initial=catalog::export_library(&db).unwrap();
    catalog::edit_playlist(&db,0,PlaylistEdit::Move{from:2,to:0,expected_track:"2".into()}).unwrap();
    let moved=catalog::export_library(&db).unwrap();
    let p=&moved["Playlists"][0];assert_eq!(p["Playlist Items"][0]["Unknown Item Field"],"second");
    assert_eq!(p["Playlist Items"][1]["Unknown Item Field"],"first");
    assert_eq!(p["Extra metadata"],"retain");assert_eq!(p["Parent Persistent ID"],"FOLDER");
    assert_eq!(p["Playlist Persistent ID"],ordinary["Playlist Persistent ID"]);
    catalog::edit_playlist(&db,0,PlaylistEdit::Rename("Road edit".into())).unwrap();
    catalog::edit_playlist(&db,0,PlaylistEdit::AppendMany(vec!["3".into(),"2".into()])).unwrap();
    let effective=catalog::export_library(&db).unwrap();
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::AppendMany(vec!["1".into(),"999".into()])).is_err());
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::Remove{position:0,expected_track:"3".into()}).is_err());
    assert_eq!(catalog::export_library(&db).unwrap(),effective);
    let page=catalog::playlist_page(&db,0,100,0,"").unwrap();
    let ids=page["rows"].as_array().unwrap().iter().map(|r|r["track_id"].as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(ids,vec!["2","2","1","3","2"]);
    let sorted=catalog::sorted_tracks(&db,Some(0),None,false,&catalog::ColumnFilters::default(),"default",false,100,0,"").unwrap();
    assert_eq!(sorted["rows"],page["rows"]);
    let lists=catalog::playlists(&db).unwrap();assert_eq!(lists[0]["name"],"Road edit");assert_eq!(lists[0]["count"],"5");assert_eq!(lists[0]["ordinal"],"0");
    let selection=catalog::music_selection_preview(&db,&catalog::MusicSelection{all:false,playlists:vec![0],facets:vec![]}).unwrap();
    assert_eq!(selection["playlist_member_count"],5);assert_eq!(selection["unique_tracks"],3);
    let copied=catalog::copy_playlist(&db,0,"copy").unwrap();assert_eq!(catalog::playlist_page(&db,copied,100,0,"").unwrap()["rows"],page["rows"]);
    catalog::edit_playlist(&db,0,PlaylistEdit::Delete).unwrap();
    assert!(catalog::playlist_page(&db,0,100,0,"").is_err());assert!(!catalog::playlist_editable(&db,0).unwrap());
    assert!(catalog::music_selection_preview(&db,&catalog::MusicSelection{all:false,playlists:vec![0],facets:vec![]}).is_err());
    let full=catalog::music_selection_preview(&db,&catalog::MusicSelection{all:true,playlists:vec![],facets:vec![]}).unwrap();
    assert!(!full["selected_playlists"].as_array().unwrap().iter().any(|v|v["ordinal"]==0));
    catalog::edit_playlist(&db,0,PlaylistEdit::Undo).unwrap();
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][0],effective["Playlists"][0]);
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][1],initial["Playlists"][1]);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn group_playlist_edits_distinguish_duplicate_occurrences_and_rollback(){
    let d=std::env::temp_dir().join(format!("rockdock-occurrences-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    let original=json!({"Name":"Road","Playlist Persistent ID":"ORIGINAL","Playlist Items":[
        {"Track ID":1,"Occurrence":"a"},{"Track ID":2},{"Track ID":1,"Occurrence":"b"},{"Track ID":3},{"Track ID":1,"Occurrence":"c"}]});
    catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"A"},"2":{"Track ID":2,"Name":"B"},"3":{"Track ID":3,"Name":"C"}},"Playlists":[original]}),&db).unwrap();
    let m=|position,id:&str|catalog::PlaylistOccurrence{position,expected_track:id.into()};
    let before=catalog::export_library(&db).unwrap();
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::RemoveMany{members:vec![m(0,"1"),m(3,"1")],expected_revision:0}).is_err());
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::RemoveMany{members:vec![m(0,"1"),m(0,"1")],expected_revision:0}).is_err());
    assert_eq!(catalog::export_library(&db).unwrap(),before);
    catalog::edit_playlist(&db,0,PlaylistEdit::MoveMany{members:vec![m(2,"1"),m(4,"1")],direction:-1,expected_revision:0}).unwrap();
    let moved=catalog::export_library(&db).unwrap();
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::RemoveMany{members:vec![m(0,"1")],expected_revision:0}).is_err());
    assert_eq!(catalog::export_library(&db).unwrap(),moved);
    assert_eq!(catalog::playlist_page(&db,0,10,0,"").unwrap()["playlist_revision"],1);
    assert_eq!(moved["Playlists"][0]["Playlist Items"],json!([{"Track ID":1,"Occurrence":"a"},{"Track ID":1,"Occurrence":"b"},{"Track ID":2},{"Track ID":1,"Occurrence":"c"},{"Track ID":3}]));
    catalog::edit_playlist(&db,0,PlaylistEdit::RemoveMany{members:vec![m(1,"1"),m(3,"1")],expected_revision:1}).unwrap();
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][0]["Playlist Items"],json!([{"Track ID":1,"Occurrence":"a"},{"Track ID":2},{"Track ID":3}]));
    catalog::edit_playlist(&db,0,PlaylistEdit::Undo).unwrap();
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][0],moved["Playlists"][0]);
    let local=catalog::create_local_playlist(&db,"Local",&["1".into(),"2".into(),"1".into()]).unwrap();
    catalog::edit_playlist(&db,local,PlaylistEdit::RemoveMany{members:vec![m(0,"1"),m(2,"1")],expected_revision:1}).unwrap();
    assert_eq!(catalog::playlist_page(&db,local,10,0,"").unwrap()["rows"][0]["track_id"],"2");
    catalog::edit_playlist(&db,local,PlaylistEdit::Undo).unwrap();
    assert_eq!(catalog::playlist_page(&db,local,10,0,"").unwrap()["rows"].as_array().unwrap().len(),3);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn local_folders_create_move_export_undo_without_cycles_or_dangling_children(){
    let d=std::env::temp_dir().join(format!("rockdock-local-folders-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let db=d.join("catalog.sqlite");
    let imported=json!({"Name":"Imported list","Playlist Persistent ID":"IMP-LIST","Parent Persistent ID":"IMP-FOLDER","Playlist Items":[{"Track ID":1},{"Track ID":1}]});
    catalog::build_catalog(&json!({"Library Persistent ID":"FOLDERS","Tracks":{"1":{"Track ID":1,"Name":"A"}},
        "Playlists":[imported,{"Name":"Imported folder","Playlist Persistent ID":"IMP-FOLDER","Folder":true},
            {"Name":"Hidden folder","Playlist Persistent ID":"HIDDEN","Folder":true,"Visible":false}]}),&db).unwrap();
    let root=catalog::create_local_folder(&db,"Local root","").unwrap();
    let pid=|n:usize|catalog::playlists(&db).unwrap().as_array().unwrap().iter().find(|p|p["ordinal"]==n.to_string()).unwrap()["persistent_id"].as_str().unwrap().to_owned();
    let root_pid=pid(root);
    let child=catalog::create_local_folder(&db,"Child",&root_pid).unwrap();let child_pid=pid(child);
    let list=catalog::create_local_playlist_in_folder(&db,"Local mix",&child_pid,&["1".into(),"1".into()]).unwrap();let list_pid=pid(list);
    let snapshot=catalog::export_library(&db).unwrap();
    assert!(catalog::edit_playlist(&db,root,PlaylistEdit::MoveInto(child_pid.clone())).is_err());
    assert!(catalog::edit_playlist(&db,child,PlaylistEdit::MoveInto(child_pid.clone())).is_err());
    assert!(catalog::edit_playlist(&db,list,PlaylistEdit::MoveInto("IMP-LIST".into())).is_err());
    assert!(catalog::edit_playlist(&db,root,PlaylistEdit::Delete).is_err());
    assert!(catalog::edit_playlist(&db,root,PlaylistEdit::Append("1".into())).is_err());
    assert!(catalog::create_local_folder(&db,"No","HIDDEN").is_err());
    assert_eq!(catalog::export_library(&db).unwrap(),snapshot);
    catalog::edit_playlist(&db,0,PlaylistEdit::MoveInto(child_pid.clone())).unwrap();
    catalog::edit_playlist(&db,list,PlaylistEdit::MoveInto("imp-folder".into())).unwrap();
    let exported=catalog::export_library(&db).unwrap();let lists=exported["Playlists"].as_array().unwrap();
    let root_record=lists.iter().find(|p|p["Playlist Persistent ID"]==root_pid).unwrap();assert_eq!(root_record["Folder"],true);assert!(root_record.get("Playlist Items").is_none());
    let child_record=lists.iter().find(|p|p["Playlist Persistent ID"]==child_pid).unwrap();assert_eq!(child_record["Parent Persistent ID"],root_pid);
    let list_record=lists.iter().find(|p|p["Playlist Persistent ID"]==list_pid).unwrap();assert_eq!(list_record["Parent Persistent ID"],"IMP-FOLDER");
    assert_eq!(lists[0]["Playlist Persistent ID"],"IMP-LIST");assert_eq!(lists[0]["Parent Persistent ID"],child_pid);
    assert_eq!(lists[0]["Playlist Items"],imported["Playlist Items"]);
    assert_eq!(catalog::playlists(&db).unwrap()[0]["parent_id"],child_pid);
    catalog::edit_playlist(&db,list,PlaylistEdit::Undo).unwrap();
    catalog::edit_playlist(&db,root,PlaylistEdit::Rename("Root renamed".into())).unwrap();
    assert_eq!(pid(root),root_pid);catalog::edit_playlist(&db,root,PlaylistEdit::Undo).unwrap();
    // A folder cannot be played, copied as a playable list, or selected as a transfer list.
    assert!(catalog::playlist_page(&db,root,10,0,"").is_err());assert!(catalog::copy_playlist(&db,root,"Copy").is_err());
    assert!(catalog::music_selection_preview(&db,&catalog::MusicSelection{all:false,playlists:vec![root],facets:vec![]}).is_err());
    let all=catalog::music_selection_preview(&db,&catalog::MusicSelection{all:true,playlists:vec![],facets:vec![]}).unwrap();
    assert!(!all["selected_playlists"].as_array().unwrap().iter().any(|p|p["ordinal"]==root||p["ordinal"]==child||p["ordinal"]==1));
    catalog::edit_playlist(&db,child,PlaylistEdit::MoveInto("".into())).unwrap();
    catalog::edit_playlist(&db,root,PlaylistEdit::Delete).unwrap();
    let before=catalog::export_library(&db).unwrap();
    assert!(catalog::edit_playlist(&db,child,PlaylistEdit::Undo).is_err());assert_eq!(catalog::export_library(&db).unwrap(),before);
    catalog::edit_playlist(&db,root,PlaylistEdit::Undo).unwrap();
    catalog::edit_playlist(&db,child,PlaylistEdit::Undo).unwrap();
    catalog::edit_playlist(&db,0,PlaylistEdit::Undo).unwrap();
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][0],imported);
    let empty=catalog::create_local_folder(&db,"Temporary","").unwrap();
    catalog::edit_playlist(&db,empty,PlaylistEdit::Undo).unwrap();
    assert!(!catalog::playlists(&db).unwrap().as_array().unwrap().iter().any(|p|p["ordinal"]==empty.to_string()));
    catalog::edit_playlist(&db,empty,PlaylistEdit::Undo).unwrap();
    assert!(catalog::playlists(&db).unwrap().as_array().unwrap().iter().any(|p|p["ordinal"]==empty.to_string()));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn smart_playlists_dynamic_local_rules_export_and_undo() {
    use rockdock::catalog::{SmartRules,MusicSelection,ColumnFilters};
    let d=std::env::temp_dir().join(format!("rockdock-smart-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    let source=json!({"Library Persistent ID":"SMARTTEST","Tracks":{
        "1":{"Track ID":1,"Name":"One","Artist":"Copper","Genre":"Rock","Year":1999,"Rating":80,"Size":10},
        "2":{"Track ID":2,"Name":"Two","Artist":"COPPER","Genre":"Rock","Year":2010,"Rating":100,"Play Count":5,"Size":20},
        "3":{"Track ID":3,"Name":"Three","Artist":"Jazz","Genre":"Jazz","Year":1990,"Size":40},
        "4":{"Track ID":4,"Name":"Unknown","Artist":"Copper","Genre":"Rock"}
    },"Playlists":[{"Name":"Opaque","Playlist Persistent ID":"OPAQUE","RockDock Smart Rules":{"future":true},"Playlist Items":[{"Track ID":3}]}]});
    catalog::build_catalog(&source,&db).unwrap();
    let folder=catalog::create_local_folder(&db,"Rules","").unwrap();
    let pid=catalog::playlists(&db).unwrap().as_array().unwrap().iter().find(|p|p["ordinal"]==folder.to_string()).unwrap()["persistent_id"].as_str().unwrap().to_string();
    let rules:SmartRules=serde_json::from_value(json!({"match_all":true,"rules":[{"field":"artist","operator":"contains","value":"copper"},{"field":"year","operator":"at_least","value":1980}]})).unwrap();
    let id=catalog::create_local_smart_playlist(&db,"Copper years",&pid,rules.clone()).unwrap();
    let ids=|page:serde_json::Value|page["rows"].as_array().unwrap().iter().map(|r|r["track_id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(ids(catalog::playlist_page(&db,id,100,0,"").unwrap()),vec!["1","2"]);
    assert_eq!(ids(catalog::sorted_tracks(&db,Some(id),None,false,&ColumnFilters::default(),"title",true,100,0,"").unwrap()),vec!["2","1"]);
    assert!(!catalog::playlist_editable(&db,id).unwrap());
    assert!(catalog::edit_playlist(&db,id,PlaylistEdit::Append("3".into())).is_err());
    assert!(catalog::edit_playlist(&db,0,PlaylistEdit::Delete).is_err());
    catalog::edit_track_metadata(&db,&["1".into()],&json!({"Artist":"Jazz"})).unwrap();
    assert_eq!(ids(catalog::playlist_page(&db,id,100,0,"").unwrap()),vec!["2"]);
    catalog::undo_track_metadata(&db,"1").unwrap();
    let revised:SmartRules=serde_json::from_value(json!({"match_all":false,"rules":[{"field":"genre","operator":"equals","value":"jazz"},{"field":"rating","operator":"at_least","value":100}]})).unwrap();
    catalog::edit_playlist(&db,id,PlaylistEdit::UpdateSmartRules(revised)).unwrap();
    let mut got=ids(catalog::playlist_page(&db,id,100,0,"").unwrap());got.sort();assert_eq!(got,vec!["2","3"]);
    catalog::edit_playlist(&db,id,PlaylistEdit::Undo).unwrap();
    assert_eq!(ids(catalog::playlist_page(&db,id,100,0,"").unwrap()),vec!["1","2"]);
    let copied=catalog::copy_playlist(&db,id,"Snapshot").unwrap();
    assert!(catalog::playlist_editable(&db,copied).unwrap());
    let export=catalog::export_library(&db).unwrap();let smart=&export["Playlists"][2];
    assert_eq!(smart["Parent Persistent ID"],pid);
    assert_eq!(smart["Playlist Items"],json!([{"Track ID":1},{"Track ID":2}]));
    assert_eq!(smart["RockDock Smart Rules"],json!(rules));
    assert!(smart.get("Smart Criteria").is_none());
    assert_eq!(export["Playlists"][0],source["Playlists"][0]);
    let preview=catalog::music_selection_preview(&db,&MusicSelection{all:false,playlists:vec![id],facets:vec![]}).unwrap();
    assert_eq!(preview["selected_playlists"][0]["member_count"],2);
    for (field,op,val) in [("arbitrary SQL","contains",json!("x")),("year","contains",json!(1990)),("rating","equals",json!(101)),("plays","at_most",json!(-1)),("artist","contains",json!(""))]{
        let invalid:SmartRules=serde_json::from_value(json!({"match_all":true,"rules":[{"field":field,"operator":op,"value":val}]})).unwrap();
        assert!(catalog::create_local_smart_playlist(&db,"Invalid","",invalid).is_err());
    }
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn standalone_playlist_export_preserves_identity_order_and_rejects_missing() {
    let d=std::env::temp_dir().join(format!("rockdock-standalone-list-{}",std::process::id()));
    fs::create_dir(&d).unwrap();let db=d.join("catalog.sqlite");
    let source=json!({"Major Version":1,"Minor Version":1,"Library Persistent ID":"SOURCE","Tracks":{
        "1":{"Track ID":1,"Persistent ID":"A001","Name":"Étoile","Location":"file://localhost/Z:/lab/a.wav"},
        "2":{"Track ID":2,"Persistent ID":"A002","Name":"B","Location":"file://localhost/Z:/lab/b.wav"},
        "3":{"Track ID":3,"Persistent ID":"A003","Name":"Unrelated"}
    },"Playlists":[
        {"Name":"Été","Playlist ID":100,"Playlist Persistent ID":"P001","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1}]},
        {"Name":"Missing","Playlist Persistent ID":"P002","Playlist Items":[{"Track ID":9}]},
        {"Name":"Historical smart","Playlist Persistent ID":"P003","Smart Info":{"$type":"data","base64":"AQID"},
         "Smart Criteria":{"$type":"data","base64":"AAEC/w=="},"Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1}]},
        {"Name":"Historical Genius","Playlist Persistent ID":"P004","Genius Track ID":2,"Playlist Items":[{"Track ID":2},{"Track ID":1},{"Track ID":2}]},
        {"Name":"Folder metadata","Playlist Persistent ID":"P005","Folder":true,"Smart Info":{"$type":"data","base64":"AA=="}}
    ]});
    catalog::build_catalog(&source,&db).unwrap();
    let dest=d.join("one.xml");
    let exported=catalog::export_playlist(&db,0).unwrap();
    rockdock::export::write_xml_new(&exported,&dest).unwrap();
    let reread=rockdock::import_xml(&dest).unwrap();
    assert_eq!(reread["Playlists"],json!([source["Playlists"][0]]));
    assert_eq!(reread["Tracks"].as_object().unwrap().len(),2);
    assert_eq!(reread["Tracks"]["1"],source["Tracks"]["1"]);
    assert!(catalog::export_playlist(&db,1).unwrap_err().contains("unresolved"));
    assert_eq!(catalog::smart_xml_export_count(&exported),0);
    let rows=catalog::playlists(&db).unwrap();
    for (ordinal,kind) in [(2,"apple_opaque"),(3,"genius")]{
        let row=&rows[ordinal];assert_eq!(row["smart_kind"],kind);assert_eq!(row["smart"],true);assert_eq!(row["editable"],false);
        assert!(!catalog::playlist_editable(&db,ordinal).unwrap());
        assert!(catalog::edit_playlist(&db,ordinal,PlaylistEdit::Rename("Must remain protected".into())).is_err());
        let snapshot=catalog::export_playlist(&db,ordinal).unwrap();assert_eq!(catalog::smart_xml_export_count(&snapshot),1);
        let target=d.join(format!("protected-{ordinal}.xml"));rockdock::export::write_xml_new(&snapshot,&target).unwrap();
        let roundtrip=rockdock::import_xml(&target).unwrap();
        assert_eq!(roundtrip["Playlists"],json!([source["Playlists"][ordinal]]));
        assert_eq!(roundtrip["Tracks"]["1"]["Persistent ID"],"A001");assert_eq!(roundtrip["Tracks"]["2"]["Persistent ID"],"A002");
    }
    assert_eq!(catalog::smart_xml_export_count(&catalog::export_library(&db).unwrap()),2);
    assert!(rockdock::export::write_xml_new(&exported,&dest).is_err());
    let local=catalog::copy_playlist(&db,0,"Local été").unwrap();
    let ex=catalog::export_playlist(&db,local).unwrap();
    assert_eq!(ex["Playlists"][0]["Playlist Items"],source["Playlists"][0]["Playlist Items"]);
    assert_eq!(catalog::export_library(&db).unwrap()["Playlists"][0],source["Playlists"][0]);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn playlist_totals_count_occurrences_missing_and_cover_groups(){
    let d=std::env::temp_dir().join(format!("rockdock-playlist-summary-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let db=d.join("catalog.sqlite");
    let source=json!({"Tracks":{
        "1":{"Track ID":1,"Name":"A","Artist":"Artist","Album":"One","Total Time":60000},
        "2":{"Track ID":2,"Name":"B","Artist":"Artist","Album":"One","Total Time":40000},
        "3":{"Track ID":3,"Name":"C","Artist":"Artist","Album":"Two","Total Time":100000},
        "4":{"Track ID":4,"Name":"D","Artist":"Other","Album":"Three","Total Time":72000,"RockDock Metadata Duration Verified":false}
    },"Playlists":[{"Name":"Mixed","Playlist Persistent ID":"SOURCE","Playlist Items":[{"Track ID":2},{"Track ID":1},{"Track ID":2},{"Track ID":9},{"Track ID":3},{"Track ID":4}]}]});
    catalog::build_catalog(&source,&db).unwrap();
    let p=catalog::playlist_summary(&db,0).unwrap();
    assert_eq!(p["member_count"],6);assert_eq!(p["resolved_count"],5);assert_eq!(p["missing_count"],1);
    assert_eq!(p["known_duration_ms"],240000);assert_eq!(p["unknown_duration_count"],2);assert_eq!(p["cover_ids"],json!(["2","3","4"]));
    catalog::edit_playlist(&db,0,PlaylistEdit::Remove{position:3,expected_track:"9".into()}).unwrap();
    let p=catalog::playlist_summary(&db,0).unwrap();assert_eq!(p["member_count"],5);assert_eq!(p["missing_count"],0);assert_eq!(p["revision"],1);
    let empty=catalog::create_local_playlist(&db,"Empty",&[]).unwrap();
    let p=catalog::playlist_summary(&db,empty).unwrap();assert_eq!(p["member_count"],0);assert_eq!(p["known_duration_ms"],0);assert_eq!(p["cover_ids"],json!([]));
    fs::remove_dir_all(d).unwrap();
}
