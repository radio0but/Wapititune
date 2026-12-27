// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog,settings::{SectionView,Settings}};
use serde_json::json;
use std::{fs,path::PathBuf};
fn temp(label:&str)->PathBuf{let p=std::env::temp_dir().join(format!("rockdock-display-{label}-{}",std::process::id()));fs::create_dir(&p).unwrap();p}
#[test]
fn validated_independent_section_preferences_roundtrip(){
    let d=temp("settings");let p=d.join("settings.json");let mut s=Settings::default();
    let mut a=SectionView::default();a.cover_size=256;a.spacing=36;a.group="year".into();a.sort="count".into();a.descending=true;a.mode="flow".into();
    let mut music=SectionView::default();music.mode="artwork-list".into();s.section_views.insert("albums".into(),a.clone());s.section_views.insert("music".into(),music.clone());
    let mut layout=s.table_layout.clone();layout.row_height=32;s.section_table_layouts.insert("music".into(),layout.clone());s.save(&p).unwrap();let r=Settings::load(&p).unwrap();
    assert_eq!(r.section_views["albums"],a);assert_eq!(r.section_views["music"],music);assert_eq!(r.section_table_layouts["music"],layout);assert_eq!(r.table_layout.row_height,22);
    assert!(SectionView{cover_size:900,..Default::default()}.validate("albums").is_err());assert!(music.validate("albums").is_err());assert!(a.validate("music").is_err());assert!(SectionView::default().validate("/tmp/private").is_err());
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn album_order_groups_same_name_compilations_and_preserves_playlists(){
    let d=temp("catalog");let db=d.join("catalog.sqlite");
    let lib=json!({"Tracks":{"1":{"Track ID":1,"Name":"T1","Artist":"Z","Album Artist":"Compilation","Album":"Same","Year":2000,"Track Number":1},"2":{"Track ID":2,"Name":"T2","Artist":"A","Album Artist":"Compilation","Album":"Same","Year":2001,"Track Number":2},"3":{"Track ID":3,"Name":"T3","Artist":"Different","Album":"Same","Year":1990,"Track Number":1},"4":{"Track ID":4,"Name":"T4","Artist":"Different","Album":"Early","Year":1980,"Track Number":1}},"Playlists":[{"Name":"Repeat","Playlist Items":[{"Track ID":3},{"Track ID":1},{"Track ID":3}]}]});catalog::build_catalog(&lib,&db).unwrap();
    let view=SectionView{group:"artist".into(),sort:"count".into(),descending:true,..Default::default()};
    let rows=catalog::facets_ordered(&db,"music-albums",100,0,"",&view).unwrap();assert_eq!(rows["count"],3);assert_eq!(rows["rows"][0]["secondary"],"Compilation");assert_eq!(rows["rows"][0]["count"],"2");
    let a=catalog::facets_ordered(&db,"music-albums",1,1,"",&view).unwrap();assert_eq!(a["rows"][0],rows["rows"][1]);
    let by_year=SectionView{group:"year".into(),..Default::default()};let y=catalog::facets_ordered(&db,"music-albums",100,0,"",&by_year).unwrap();assert_eq!(y["rows"][0]["key"],"Early");assert_eq!(y["rows"][0]["year"],"1980");
    let group=catalog::sorted_tracks(&db,None,Some(("media","music","")),false,&Default::default(),"album-group",false,4,0,"").unwrap();let ids=group["rows"].as_array().unwrap().iter().map(|r|r["track_id"].as_str().unwrap()).collect::<Vec<_>>();assert_eq!(ids,["1","2","4","3"]);
    let paged=catalog::sorted_tracks(&db,None,Some(("media","music","")),false,&Default::default(),"album-group",false,1,1,"").unwrap();assert_eq!(paged["rows"][0]["track_id"],"2");
    let playlist=catalog::sorted_tracks(&db,Some(0),None,false,&Default::default(),"default",false,10,0,"").unwrap();let ids=playlist["rows"].as_array().unwrap().iter().map(|r|r["track_id"].as_str().unwrap()).collect::<Vec<_>>();assert_eq!(ids,["3","1","3"]);
    fs::remove_dir_all(d).unwrap();
}
