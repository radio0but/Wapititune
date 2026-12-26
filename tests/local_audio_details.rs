// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog,local_audio_details};
use serde_json::json;
use std::{fs,path::{Path,PathBuf},sync::atomic::AtomicBool};
struct Fixture(PathBuf);
impl Fixture{
    fn new(label:&str)->Self{
        let p=std::env::temp_dir().join(format!("wapititune-local-audio-details-{label}-{}",std::process::id()));
        fs::create_dir(&p).unwrap();Self(p.canonicalize().unwrap())
    }
}
impl Drop for Fixture{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn wave(path:&Path){
    let rate=22050u32;let channels=2u16;let bits=16u16;let samples=rate*2;let len=samples*u32::from(channels)*(u32::from(bits)/8);
    let mut b=b"RIFF".to_vec();b.extend((36+len).to_le_bytes());b.extend(b"WAVEfmt ");b.extend(16u32.to_le_bytes());b.extend(1u16.to_le_bytes());
    b.extend(channels.to_le_bytes());b.extend(rate.to_le_bytes());b.extend((rate*u32::from(channels)*2).to_le_bytes());b.extend((channels*2).to_le_bytes());b.extend(bits.to_le_bytes());b.extend(b"data");b.extend(len.to_le_bytes());b.resize(b.len()+len as usize,0);
    fs::write(path,b).unwrap();
}
fn uri(path:&Path)->String{format!("file://{}",path.display())}
fn record(id:u64,location:&str)->serde_json::Value{
    json!({"Track ID":id,"Persistent ID":format!("{id:016X}"),"Name":"Fictional silence","Location":location,"Sample Rate":11111,"Channels":1})
}
#[test]
fn actual_properties_are_separate_from_stored_fields_and_refuse_unsafe_sources(){
    let f=Fixture::new("guard");let d=&f.0;let media=d.join("fixture.wav");wave(&media);
    let link=d.join("linked.wav");std::os::unix::fs::symlink(&media,&link).unwrap();
    let media_uri=uri(&media);
    let mut protected=record(2,&media_uri);protected["Protected"]=json!(true);
    let mut video=record(3,&media_uri);video["Movie"]=json!(true);
    let db=d.join("catalog.sqlite");
    catalog::build_catalog(&json!({"Tracks":{
        "1":record(1,&media_uri),"2":protected,"3":video,"4":record(4,&uri(&link)),
        "5":record(5,"https://example.invalid/fixture.wav"),"6":record(6,"file://remote.example/fixture.wav"),
        "7":record(7,&uri(&d.join("missing.wav")))
    },"Playlists":[]}),&db).unwrap();
    let original=fs::read(&media).unwrap();let before=fs::read(&db).unwrap();let row=catalog::track_metadata(&db,"1").unwrap();
    assert_eq!(row["Sample Rate"],11111);assert_eq!(row["Channels"],1);assert!(row["Bit Depth"].is_null());
    let stop=AtomicBool::new(false);let details=local_audio_details::inspect_track(&db,"1",&stop).unwrap();
    assert_eq!(details["codec"],"PCM");assert_eq!(details["container"],"WAV / RIFF");assert_eq!(details["sample_rate"],22050);assert_eq!(details["channels"],2);assert_eq!(details["bit_depth"],16);assert_eq!(details["duration_ms"],2000);
    for id in ["2","3","4","5","6","7","999"]{assert!(local_audio_details::inspect_track(&db,id,&stop).is_err(),"{id}");}
    assert!(local_audio_details::inspect_track(&db,"1",&AtomicBool::new(true)).is_err());
    assert_eq!(catalog::track_metadata(&db,"1").unwrap(),row);assert_eq!(fs::read(&media).unwrap(),original);assert_eq!(fs::read(&db).unwrap(),before);
}
#[test]
fn synthetic_audio_codec_matrix_when_ffmpeg_available(){
    if !Path::new("/usr/bin/ffmpeg").is_file(){eprintln!("Optional FFmpeg unavailable");return}
    let f=Fixture::new("codecs");let d=&f.0;
    let codecs=[("flac","flac","FLAC",Some(16)),("ogg","libvorbis","Vorbis",None),("m4a","alac","ALAC",Some(16))];
    for (idx,(ext,codec,expected,bits)) in codecs.iter().enumerate(){
        let media=d.join(format!("file-{idx}.{ext}"));
        let status=std::process::Command::new("/usr/bin/ffmpeg").args(["-nostdin","-loglevel","error","-threads","1","-f","lavfi","-i","anullsrc=r=44100:cl=stereo","-t","1","-c:a",codec]).arg(&media).status().unwrap();assert!(status.success());
        let db=d.join(format!("db{idx}.sqlite"));catalog::build_catalog(&json!({"Tracks":{"1":record(1,&uri(&media))},"Playlists":[]}),&db).unwrap();
        let before=fs::read(&media).unwrap();
        let details=local_audio_details::inspect_track(&db,"1",&AtomicBool::new(false)).unwrap();
        assert_eq!(details["codec"],*expected);assert_eq!(details["sample_rate"],44100);assert_eq!(details["channels"],2);
        if let Some(bits)=bits{assert_eq!(details["bit_depth"],*bits);}
        assert_eq!(fs::read(&media).unwrap(),before);
    }
}
