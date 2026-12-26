// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog::{build_catalog, sorted_tracks, ColumnFilters, readable_book_uri,playable_media_uri},media_categories::category};
use serde_json::json;
use std::{fs,path::PathBuf};

struct Fixture(PathBuf);
impl Fixture {fn new()->Self{let p=std::env::temp_dir().join(format!("wapititune-media-category-{}",std::process::id()));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Fixture{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

#[test]
fn categories_preserve_ids_paths_and_guard_playback(){
    let fixture=Fixture::new();let d=&fixture.0;
    let pdf=d.join("Primer.pdf");fs::write(&pdf,b"%PDF-1.4\n% synthetic test only\n").unwrap();
    let epub=d.join("Primer.epub");
    let mut header=[0u8;30];header[..4].copy_from_slice(b"PK\x03\x04");
    header[18..22].copy_from_slice(&20u32.to_le_bytes());header[22..26].copy_from_slice(&20u32.to_le_bytes());
    header[26..28].copy_from_slice(&8u16.to_le_bytes());
    let mut bytes=header.to_vec();bytes.extend_from_slice(b"mimetypeapplication/epub+zip");
    fs::write(&epub,bytes).unwrap();
    let bad=d.join("Fake.epub");fs::write(&bad,b"PK\x03\x04fake").unwrap();
    let movie=d.join("Film.m4v");fs::write(&movie,b"synthetic metadata reference, not actual video").unwrap();
    let tracks=json!({
        "1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Episode","TV Show":true,"Video":true,"Kind":"Movie","Location":"file:///fictional.mp4"},
        "2":{"Track ID":2,"Persistent ID":"0000000000000002","Name":"Book","Location":format!("file://{}",pdf.display())},
        "3":{"Track ID":3,"Persistent ID":"0000000000000003","Name":"Another book","Location":format!("file://{}",epub.display())},
        "4":{"Track ID":4,"Persistent ID":"0000000000000004","Name":"Fake book","Location":format!("file://{}",bad.display())},
        "5":{"Track ID":5,"Persistent ID":"0000000000000005","Name":"Locked","Kind":"Protected MPEG-4 video","Location":format!("file://{}",movie.display())},
        "6":{"Track ID":6,"Persistent ID":"0000000000000006","Name":"Open","Kind":"QuickTime movie","Location":format!("file://{}",movie.display())},
        "7":{"Track ID":7,"Persistent ID":"0000000000000007","Name":"Spoken","Location":"file:///recording.M4B"},
        "8":{"Track ID":8,"Persistent ID":"0000000000000008","Name":"Audio","Kind":"MPEG-4 audio file","Location":"file:///still-music.mp4"},
        "9":{"Track ID":9,"Persistent ID":"0000000000000009","Name":"Song","Kind":"MPEG audio file","Video":1,"Location":"file:///song.mp3"},
        "10":{"Track ID":10,"Persistent ID":"000000000000000A","Name":"Clip","Video":true,"Location":"file:///clip.mp4"},
        "11":{"Track ID":11,"Persistent ID":"000000000000000B","Name":"Show","Genre":"Podcast","Podcast":true,"Location":"file:///podcast.mp3"}
    });
    let db=d.join("media.sqlite");build_catalog(&json!({"Tracks":tracks,"Playlists":[]}),&db).unwrap();
    for category_name in rockdock::media_categories::CATEGORIES {
        let page=sorted_tracks(&db,None,Some(("media",category_name,"")),false,&ColumnFilters::default(),"default",false,100,0,"").unwrap();
        let expected=tracks.as_object().unwrap().values().filter(|row|category(row).0==*category_name).count();
        assert_eq!(page["library_count"].as_u64(),Some(expected as u64),"{category_name}");
        for row in page["rows"].as_array().unwrap(){
            assert_eq!(row["media_category"],*category_name);
            let src=&tracks[row["track_id"].as_str().unwrap()];
            assert_eq!(row["persistent_id"],src["Persistent ID"]);
        }
    }
    assert!(readable_book_uri(&db,"2").unwrap().ends_with("Primer.pdf"));
    assert!(readable_book_uri(&db,"3").unwrap().ends_with("Primer.epub"));
    assert!(readable_book_uri(&db,"4").is_err());
    assert!(playable_media_uri(&db,"2").is_err());
    assert!(playable_media_uri(&db,"5").is_err());
    assert!(playable_media_uri(&db,"6").unwrap().ends_with("Film.m4v"));
    assert_eq!(fs::read(pdf).unwrap(),b"%PDF-1.4\n% synthetic test only\n");
    assert_eq!(fs::read(movie).unwrap(),b"synthetic metadata reference, not actual video");
}

#[test]
fn known_m4b_scans_as_local_audiobook_when_ffmpeg_available(){
    // No downloaded audio: generate only silence. CI without the optional
    // host ffmpeg binary skips this codec-specific fixture.
    if !std::path::Path::new("/usr/bin/ffmpeg").is_file(){eprintln!("ffmpeg unavailable; skip M4B fixture");return}
    let p=std::env::temp_dir().join(format!("wapititune-m4b-{}",std::process::id()));fs::create_dir(&p).unwrap();let _fixture=Fixture(p.clone());
    let source=p.join("Fiction.m4b");
    let status=std::process::Command::new("/usr/bin/ffmpeg").args(["-nostdin","-loglevel","error","-threads","1","-f","lavfi","-i","anullsrc=channel_layout=stereo:sample_rate=44100","-t","0.3","-c:a","aac","-metadata","title=Fiction test","-metadata","artist=Example Author"]).arg(&source).status().unwrap();
    assert!(status.success());let original=fs::read(&source).unwrap();
    let scan=rockdock::folder::scan(&p,&std::sync::atomic::AtomicBool::new(false),|_,_|{}).unwrap();
    assert_eq!(scan.imported,1);let row=scan.library["Tracks"].as_object().unwrap().values().next().unwrap();
    assert_eq!(row["Name"],"Fiction test");assert_eq!(row["Artist"],"Example Author");assert_eq!(category(row).0,"audiobooks");
    assert_eq!(fs::read(&source).unwrap(),original);
}

#[test]
fn genuine_itunes_nonmusic_oracle_if_supplied(){
    let (Ok(itl),Ok(xml))=(std::env::var("WAPITITUNE_MEDIA_ORACLE_ITL"),std::env::var("WAPITITUNE_MEDIA_ORACLE_XML"))else{
        eprintln!("Genuine synthetic media oracle paths not supplied; optional proof test skipped");return
    };
    let itl=std::path::Path::new(&itl);let xml=std::path::Path::new(&xml);let original=fs::read(itl).unwrap();
    let before=rockdock::itl::import_experimental(itl).unwrap();let export=rockdock::import_xml(xml).unwrap();
    assert_eq!(before["Library Persistent ID"],export["Library Persistent ID"]);
    let native=before["Tracks"].as_object().unwrap();let exported=export["Tracks"].as_object().unwrap();
    assert_eq!(native.len(),10);assert_eq!(exported.len(),9);
    let find=|name:&str|native.values().find(|r|r["Name"]==name).unwrap();
    for (title,kind) in [("Fixture film","movies"),("Fixture tv","tv"),("Fixture clip","music-videos"),("Fixture home","videos"),("Fixture Audiobook","audiobooks"),("fixture","books"),("Fixture season","tv"),("Fixture episode","tv"),("Fixture dimensions","tv"),("Fixture AV Movie","movies")]{
        let row=find(title);assert_eq!(category(row).0,kind,"{title}");
        if title=="fixture"{assert!(exported.values().all(|r|r["Persistent ID"]!=row["Persistent ID"]));continue}
        let x=exported.values().find(|r|r["Name"]==title).unwrap();
        for key in ["Track ID","Persistent ID","Location","Name","Kind","Series","Episode","Season","Episode Order","Bit Rate","Sample Rate","Video Width","Video Height"]{assert_eq!(row[key],x[key],"{title}: {key}")}
        assert_eq!(category(x).0,kind,"{title}");
    }
    assert_eq!(find("Fixture season")["Season"],7);assert_eq!(find("Fixture episode")["Episode Order"],13);assert_eq!(find("Fixture AV Movie")["Bit Rate"],2);assert!(find("Fixture film")["Bit Rate"].is_null());
    assert_eq!(fs::read(itl).unwrap(),original);
}

#[test]
fn genuinely_accepted_generated_mixed_oracle_if_supplied(){
    let (Ok(generated),Ok(accepted),Ok(xml))=(std::env::var("WAPITITUNE_MEDIA_GENERATED_ITL"),std::env::var("WAPITITUNE_MEDIA_ACCEPTED_ITL"),std::env::var("WAPITITUNE_MEDIA_ACCEPTED_XML"))else{
        eprintln!("Optional laboratory generated mixed ITL and genuine accepted ITL/XML paths not supplied");return
    };
    let generated=std::path::Path::new(&generated);let accepted=std::path::Path::new(&accepted);let xml=std::path::Path::new(&xml);
    let before_bytes=fs::read(generated).unwrap();let after_bytes=fs::read(accepted).unwrap();
    let a=rockdock::itl::import_experimental(generated).unwrap();let b=rockdock::itl::import_experimental(accepted).unwrap();let x=rockdock::import_xml(xml).unwrap();
    assert_eq!(a["Library Persistent ID"],b["Library Persistent ID"]);assert_eq!(b["Library Persistent ID"],x["Library Persistent ID"]);
    let old_rows=a["Tracks"].as_object().unwrap();let new_rows=b["Tracks"].as_object().unwrap();let xml_rows=x["Tracks"].as_object().unwrap();assert_eq!(old_rows.len(),7);assert_eq!(new_rows.len(),7);assert_eq!(xml_rows.len(),6);
    let signature=|v:&serde_json::Value|{
        v["Playlists"].as_array().unwrap().iter().map(|p|p["Playlist Items"].as_array().unwrap().iter().map(|i|v["Tracks"][i["Track ID"].as_u64().unwrap().to_string()]["Persistent ID"].clone()).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    assert_eq!(signature(&a),signature(&b),"System memberships changed after genuine iTunes reopening");
    for row in old_rows.values(){
        let fresh=new_rows.values().find(|r|r["Persistent ID"]==row["Persistent ID"]).unwrap();
        for key in ["Name","Artist","Album","Kind","Location","Series","Episode","Season","Episode Order","Video Width","Video Height"]{
            assert_eq!(row[key],fresh[key],"{}: {key}",row["Name"]);
        }
        assert_eq!(category(row).0,category(fresh).0);
        if category(row).0=="books"{assert!(xml_rows.values().all(|r|r["Persistent ID"]!=row["Persistent ID"]));continue}
        let export=xml_rows.values().find(|r|r["Persistent ID"]==row["Persistent ID"]).unwrap();
        for key in ["Name","Artist","Album","Kind","Location","Series","Episode","Season","Episode Order","Video Width","Video Height"]{
            assert_eq!(row[key],export[key],"{} XML: {key}",row["Name"]);
        }
        assert_eq!(category(row).0,category(export).0);
    }
    assert_eq!(fs::read(generated).unwrap(),before_bytes);assert_eq!(fs::read(accepted).unwrap(),after_bytes);
}
