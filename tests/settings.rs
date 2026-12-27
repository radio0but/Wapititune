// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::settings::Settings;
use std::fs;
#[test]
fn preferences_default_reference_and_persist() {
    let dir = std::env::temp_dir().join(format!("rockdock-settings-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let p = dir.join("settings.json");
    let mut settings = Settings::load(&p).unwrap();
    assert!(!settings.copy_files && !p.exists());
    settings.copy_files = true;
    settings.media_parent = dir.clone();
    settings.media_name = "RockDock Media 2".into();
    settings.last_catalog = Some(dir.join("library.sqlite"));
    settings.volume = 0.35;
    settings.library_name = "Collection Rock".into();
    settings.save(&p).unwrap();
    use std::os::unix::fs::MetadataExt;
    assert_eq!(fs::metadata(&p).unwrap().mode()&0o777,0o600);
    assert_eq!(Settings::load(&p).unwrap(), settings);
    let old = fs::read(&p).unwrap();
    settings.library_name = " ".into();
    assert!(settings.save(&p).is_err());
    assert_eq!(fs::read(&p).unwrap(), old);
    settings.library_name = "Collection Rock".into();
    settings.media_name = "../unsafe".into();
    assert!(settings.save(&p).is_err());
    assert_eq!(fs::read(&p).unwrap(), old);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn table_layout_roundtrip_and_invalid_values() {
    let dir = std::env::temp_dir().join(format!("rockdock-layout-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let p = dir.join("settings.json");
    let mut s = Settings::default();
    s.table_layout.widths.insert("artist".into(), 222);
    s.table_layout.hidden.insert("year".into());
    s.table_layout.row_height = 28;
    s.save(&p).unwrap();
    assert_eq!(Settings::load(&p).unwrap(), s);
    let original = fs::read(&p).unwrap();
    s.table_layout.hidden.insert("title".into());
    assert!(s.save(&p).is_err());
    assert_eq!(fs::read(&p).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn recent_libraries_are_independent_and_bounded(){
    let d=std::env::temp_dir().join(format!("rockdock-recent-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let mut s=Settings::default();let a=d.join("first.sqlite");let b=d.join("second.sqlite");
    s.remember_catalog(a.clone(),"Rock".into()).unwrap();s.remember_catalog(b.clone(),"Jazz".into()).unwrap();
    s.remember_catalog(a.clone(),"Classic rock".into()).unwrap();
    assert_eq!(s.recent_libraries.len(),2);assert_eq!(s.recent_libraries[0].name,"Classic rock");assert_eq!(s.recent_libraries[1].name,"Jazz");
    let file=d.join("settings.json");s.save(&file).unwrap();assert_eq!(Settings::load(&file).unwrap(),s);
    for n in 0..20{s.remember_catalog(d.join(format!("{n}.sqlite")),format!("Library {n}")).unwrap();}
    assert_eq!(s.recent_libraries.len(),12);assert!(s.remember_catalog(d.join("invalid.sqlite")," ".into()).is_err());
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn playlist_view_preferences_are_bounded_and_independent(){
    let d=std::env::temp_dir().join(format!("rockdock-playlist-view-prefs-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let path=d.join("settings.json");let mut s=Settings::default();
    let a="a".repeat(64);let b="b".repeat(64);
    s.remember_playlist_view(a.clone(),true).unwrap();assert!(s.playlist_uses_song_view(&a));assert!(!s.playlist_uses_song_view(&b));
    s.save(&path).unwrap();let mut restored=Settings::load(&path).unwrap();assert!(restored.playlist_uses_song_view(&a));
    restored.remember_playlist_view(a.clone(),false).unwrap();assert!(!restored.playlist_uses_song_view(&a));
    assert!(restored.remember_playlist_view("malformed".into(),true).is_err());
    for n in 0..520 {restored.remember_playlist_view(format!("{n:064x}"),true).unwrap()}
    assert_eq!(restored.playlist_song_views.len(),512);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn old_column_preferences_upgrade_new_columns_hidden_and_keep_order(){
    let d=std::env::temp_dir().join(format!("rockdock-old-columns-{}",std::process::id()));fs::create_dir(&d).unwrap();let p=d.join("settings.json");
    let mut settings=Settings::default();settings.save(&p).unwrap();
    let mut raw:serde_json::Value=serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    raw["table_layout"]=serde_json::json!({"widths":{"title":310,"duration":55,"artist":160,"album":150,"genre":80,"year":60,"rating":75,"plays":65},"hidden":["year"],"row_height":24});
    fs::write(&p,raw.to_string()).unwrap();settings=Settings::load(&p).unwrap();
    assert_eq!(settings.table_layout.widths["title"],310);assert!(settings.table_layout.hidden.contains("year"));assert!(settings.table_layout.hidden.contains("composer"));assert_eq!(settings.table_layout.order.len(),21);
    settings.table_layout.order.swap(0,1);settings.table_layout.hidden.remove("composer");settings.save(&p).unwrap();
    let reread=Settings::load(&p).unwrap();assert_eq!(reread.table_layout.order[0],"duration");assert!(!reread.table_layout.hidden.contains("composer"));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn playback_bookmark_is_opt_in_identity_bound_and_reversible(){
    use rockdock::{settings::PlaybackBookmark,catalog};
    use serde_json::json;
    let d=std::env::temp_dir().join(format!("rockdock-resume-settings-{}",std::process::id()));fs::create_dir(&d).unwrap();
    let a=d.join("a.sqlite");let b=d.join("b.sqlite");
    for (path,pid,location) in [(&a,"000000000000000A","file:///missing-fictional-a.wav"),(&b,"000000000000000B","file:///missing-fictional-b.wav")]{
        catalog::build_catalog(&json!({"Library Persistent ID":pid,"Tracks":{"1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Fictional","Location":location,"Total Time":3000}}}),path).unwrap();
    }
    let (row,key)=catalog::playback_bookmark_row(&a,"1").unwrap();assert_eq!(row["title"],"Fictional");
    assert_ne!(catalog::playback_bookmark_row(&b,"1").unwrap().1,key);
    catalog::edit_track_metadata(&a,&["1".into()],&json!({"Name":"Renamed"})).unwrap();
    assert_eq!(catalog::playback_bookmark_row(&a,"1").unwrap().1,key);
    let p=d.join("settings.json");let mut s=Settings::default();assert!(!s.remember_playback&&s.playback_bookmark.is_none());
    s.playback_bookmark=Some(PlaybackBookmark{catalog:a.clone(),track_id:"1".into(),identity:key,position_ms:1500});
    assert!(s.save(&p).is_err());s.remember_playback=true;s.save(&p).unwrap();assert_eq!(Settings::load(&p).unwrap(),s);
    s.remember_playback=false;s.playback_bookmark=None;s.save(&p).unwrap();assert!(!Settings::load(&p).unwrap().remember_playback&&Settings::load(&p).unwrap().playback_bookmark.is_none());
    fs::remove_dir_all(d).unwrap();
}


#[test]
fn ai_opt_in_is_false_for_old_settings_and_roundtrips(){
 let d=std::env::temp_dir().join(format!("rockdock-ai-optin-{}",std::process::id()));fs::create_dir(&d).unwrap();let p=d.join("settings.json");
 let mut s=Settings::default();assert!(!s.ai_help_opt_in);s.save(&p).unwrap();
 let mut previous:serde_json::Value=serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();previous.as_object_mut().unwrap().remove("ai_help_opt_in");fs::write(&p,previous.to_string()).unwrap();
 assert!(!Settings::load(&p).unwrap().ai_help_opt_in);
 s.ai_help_opt_in=true;s.save(&p).unwrap();assert!(Settings::load(&p).unwrap().ai_help_opt_in);
 s.ai_help_opt_in=false;s.save(&p).unwrap();assert!(!Settings::load(&p).unwrap().ai_help_opt_in);fs::remove_dir_all(d).unwrap();
}
