// SPDX-License-Identifier: AGPL-3.0-only
//! Music view scope is independent of explicit mixed playlists and all media.
use rockdock::{catalog,media_categories,playback::{Occurrence,ShuffleCycle}};
use serde_json::json;
use std::fs;
#[test]
fn music_views_search_page_group_detail_and_queue_are_consistent(){
    let d=std::env::temp_dir().join(format!("wapititune-music-scope-{}",std::process::id()));fs::create_dir(&d).unwrap();
    struct Cleanup(std::path::PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(d.clone());let db=d.join("catalog.sqlite");let mut rows=serde_json::Map::new();
    for id in 1..=105{
        rows.insert(id.to_string(),json!({"Track ID":id,"Persistent ID":format!("{id:016X}"),"Name":format!("Music track {id:03}"),"Artist":"Shared artist","Album":if id<=100{"Shared album"}else{"Other album"},"Genre":"Shared genre","Composer":"Shared composer","Track Number":id,"Date Added":{"value":"2020-01-01T00:00:00Z","type":"date"},"Location":format!("file:///fictional-{id}.mp3")}));
    }
    for (id,flag,ext) in [(201,"Audiobook","m4b"),(202,"Movie","mp4"),(203,"TV Show","m4v"),(204,"Music Video","mov"),(205,"Podcast","mp3"),(206,"Book","pdf"),(207,"Video","avi")]{
        let mut row=json!({"Track ID":id,"Persistent ID":format!("{id:016X}"),"Name":format!("Music track unrelated {flag}"),"Artist":"Shared artist","Album":"Shared album","Genre":"Shared genre","Composer":"Shared composer","Date Added":{"value":"2020-01-01T00:00:00Z","type":"date"},"Location":format!("file:///fictional-{id}.{ext}")});row[flag]=json!(true);rows.insert(id.to_string(),row);
    }
    rows.insert("208".into(),json!({"Track ID":208,"Persistent ID":"00000000000000D0","Name":"Only audiobook author","Artist":"Book-only author","Album":"Book-only album","Genre":"Book-only genre","Composer":"Book-only composer","Audiobook":true}));
    let input=json!({"Tracks":rows,"Playlists":[{"Name":"Explicit mixed list","Playlist Persistent ID":"00000000000000AB","Playlist Items":[{"Track ID":1},{"Track ID":201},{"Track ID":1},{"Track ID":202}]}]});
    catalog::build_catalog(&input,&db).unwrap();let before=fs::read(&db).unwrap();
    let filters=catalog::ColumnFilters::default();
    let music=Some(("media","music",""));
    let page=|facet,offset,query|catalog::sorted_tracks(&db,None,facet,false,&filters,"default",false,100,offset,query).unwrap();
    assert_eq!(page(None,0,"")["library_count"],113);
    let first=page(music,0,"Music track");let second=page(music,100,"Music track");
    assert_eq!(first["library_count"],105);assert_eq!(first["rows"].as_array().unwrap().len(),100);assert_eq!(second["rows"].as_array().unwrap().len(),5);
    let ids=first["rows"].as_array().unwrap().iter().chain(second["rows"].as_array().unwrap()).map(|r|{
        assert_eq!(r["media_category"],"music");let id=r["track_id"].as_str().unwrap();assert_eq!(r["persistent_id"],rows[id]["Persistent ID"]);id.to_owned()
    }).collect::<Vec<_>>();
    assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(),105);
    assert_eq!(page(music,0,"unrelated")["library_count"],0);
    assert_eq!(page(Some(("media","audiobooks","")),0,"")["library_count"],2);
    assert_eq!(page(Some(("media","movies","")),0,"")["library_count"],1);
    assert!(catalog::sorted_tracks(&db,None,Some(("media","unrecognized","")),false,&filters,"default",false,100,0,"").is_err());
    // Existing unverified metadata-only default classification is unchanged:
    // an ambiguous unknown record is not new proof of a playable codec.
    assert_eq!(media_categories::category(&json!({"Location":"file:///unknown.mp4"})),("music","default"));
    for (kind,n) in [("artists",1),("albums",2),("genres",1),("composers",1)]{
        let scoped=format!("music-{kind}");let result=catalog::facets(&db,&scoped,100,0,"").unwrap();
        assert_eq!(result["count"],n);
        assert_eq!(catalog::facets(&db,&scoped,100,0,"Book-only").unwrap()["count"],0);
        let sum:u64=result["rows"].as_array().unwrap().iter().map(|r|r["count"].as_str().unwrap().parse::<u64>().unwrap()).sum();
        assert_eq!(sum,105);assert_ne!(catalog::facets(&db,kind,100,0,"").unwrap(),result);
    }
    assert_eq!(catalog::facets(&db,"music-albums",1,1,"").unwrap()["rows"].as_array().unwrap().len(),1);
    let scoped_album=Some(("music-albums","Shared album","Shared artist"));
    assert_eq!(page(scoped_album,0,"")["library_count"],100);
    assert_eq!(page(Some(("albums","Shared album","Shared artist")),0,"")["library_count"],107);
    let detail=catalog::artist_detail_scoped(&db,"Shared artist",0,100,true).unwrap();
    assert_eq!(detail["library_count"],105);assert_eq!(detail["album_count"],2);
    assert_eq!(detail["albums"].as_array().unwrap().iter().map(|r|r["count"].as_u64().unwrap()).sum::<u64>(),105);
    assert_eq!(catalog::artist_detail(&db,"Shared artist",0,100).unwrap()["library_count"],112);
    assert_eq!(catalog::sorted_tracks(&db,None,music,true,&filters,"default",false,100,0,"") .unwrap()["library_count"],105);
    let groups=catalog::column_groups_scoped(&db,"artist",&filters,100,0,"",Some("music")).unwrap();
    assert_eq!(groups["count"],1);assert_eq!(groups["rows"][0]["count"],"105");
    assert_eq!(catalog::column_groups(&db,"artist",&filters,100,0,"").unwrap()["count"],2);
    let playback=catalog::playback_occurrences(&db,None,music,false,&filters,"default",false,"Music track").unwrap();
    assert_eq!(playback.iter().map(|o|o.track_id.clone()).collect::<Vec<_>>(),ids);
    let artist_playback=catalog::playback_occurrences(&db,None,Some(("music-artists","Shared artist","")),false,&filters,"default",false,"").unwrap();
    assert_eq!(artist_playback,playback);
    let cycle=ShuffleCycle::new(playback.clone(),0,&playback[0],123).unwrap();
    assert!(cycle.preview(20).iter().all(|(_,o)|ids.contains(&o.track_id)));
    let playlist=catalog::playback_occurrences(&db,Some(0),None,false,&filters,"position",false,"").unwrap();
    assert_eq!(playlist,vec![Occurrence{track_id:"1".into(),position:Some(0)},Occurrence{track_id:"201".into(),position:Some(1)},Occurrence{track_id:"1".into(),position:Some(2)},Occurrence{track_id:"202".into(),position:Some(3)}]);
    assert_eq!(fs::read(&db).unwrap(),before,"Read-only scopes changed catalog bytes");
}
