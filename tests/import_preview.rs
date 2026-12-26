// SPDX-License-Identifier: AGPL-3.0-only
//! Synthetic silent PCM only. No personal collection or physical playback.
use rockdock::{folder,import_preview::PreviewSession};
use std::{fs,path::{Path,PathBuf},sync::{Arc,atomic::{AtomicBool,Ordering},mpsc},time::{Duration,Instant}};
use std::os::unix::fs::PermissionsExt;
struct Lab(PathBuf);
impl Lab{
    fn new(label:&str)->Self{
        let p=std::env::temp_dir().join(format!("rockdock-preview-{}-{label}",std::process::id()));
        fs::create_dir(&p).unwrap();Self(p)
    }
}
impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn chunk(name:&[u8;4],body:&[u8])->Vec<u8>{
    let mut x=name.to_vec();x.extend((body.len() as u32).to_le_bytes());x.extend(body);if body.len()%2!=0{x.push(0)}x
}
fn silent_wav(path:&Path,album:&str,artist:&str,title:&str){
    let mut fmt=Vec::new();
    for value in [1u16,1] {fmt.extend(value.to_le_bytes());}
    fmt.extend(8000u32.to_le_bytes());fmt.extend(16000u32.to_le_bytes());fmt.extend(2u16.to_le_bytes());fmt.extend(16u16.to_le_bytes());
    let mut info=b"INFO".to_vec();
    for (key,value) in [(b"INAM",title),(b"IART",artist),(b"IPRD",album)]{
        let mut bytes=value.as_bytes().to_vec();bytes.push(0);info.extend(chunk(key,&bytes));
    }
    let mut body=b"WAVE".to_vec();body.extend(chunk(b"fmt ",&fmt));body.extend(chunk(b"LIST",&info));body.extend(chunk(b"data",&[0;16000]));
    let mut riff=b"RIFF".to_vec();riff.extend((body.len() as u32).to_le_bytes());riff.extend(body);fs::write(path,riff).unwrap()
}
fn tiny_png(rgb:[u8;3])->Vec<u8>{
    use flate2::{write::ZlibEncoder,Compression};
    use std::io::Write;
    fn chunk(out:&mut Vec<u8>,name:&[u8;4],body:&[u8]){
        out.extend((body.len() as u32).to_be_bytes());out.extend(name);out.extend(body);
        let mut crc=0xffffffffu32;
        for b in name.iter().chain(body){
            crc^=*b as u32;
            for _ in 0..8{crc=(crc>>1)^if crc&1!=0{0xedb88320}else{0};}
        }
        out.extend((!crc).to_be_bytes());
    }
    let mut image=b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header=Vec::new();header.extend(1u32.to_be_bytes());header.extend(1u32.to_be_bytes());header.extend([8,2,0,0,0]);chunk(&mut image,b"IHDR",&header);
    let mut z=ZlibEncoder::new(Vec::new(),Compression::default());z.write_all(&[0,rgb[0],rgb[1],rgb[2]]).unwrap();
    chunk(&mut image,b"IDAT",&z.finish().unwrap());chunk(&mut image,b"IEND",&[]);image
}
#[test]
fn progressive_first_track_album_and_uri_before_completion(){
    let lab=Lab::new("first");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    for n in 0..300{silent_wav(&source.join(format!("{n:03}.wav")),if n<200{"Album A"}else{"Album B"},if n<200{"Artist A"}else{"Artist B"},&format!("Track {n:03}"));}
    fs::write(source.join("cover.png"),tiny_png([20,100,200])).unwrap();
    let baseline_start=Instant::now();
    let baseline=folder::scan(&source,&AtomicBool::new(false),|_,_|{}).unwrap();
    let baseline_elapsed=baseline_start.elapsed();
    assert_eq!(baseline.imported,300);
    let cancel=Arc::new(AtomicBool::new(false));let (tx,rx)=mpsc::channel();
    let mut preview=PreviewSession::start(cancel.clone(),move|index,n|{tx.send((index,n)).unwrap()}).unwrap();
    let start=Instant::now();let mut first=None;let mut art_time=None;let mut seen_first=false;let mut row_count_at_first=0;let mut first_path=None;
    let scan=folder::scan_observed(&source,&cancel,|_,n|{
        if !seen_first&&n==1{
            let (index,count)=rx.recv_timeout(Duration::from_secs(3)).unwrap();assert_eq!(count,1);
            let tracks=index.page("tracks","","",0).unwrap();let albums=index.page("albums","","",0).unwrap();let artists=index.page("artists","","",0).unwrap();
            assert_eq!(tracks["count"],1);assert_eq!(albums["count"],1);assert_eq!(artists["count"],1);
            assert_eq!(tracks["rows"][0]["title"],"Track 000");assert_eq!(albums["rows"][0]["title"],"Album A");
            assert!(index.media_uri("1").unwrap().starts_with("file:///"));
            assert_eq!(fs::metadata(index.path()).unwrap().permissions().mode()&0o777,0o600);
            assert_eq!(fs::metadata(index.path().parent().unwrap()).unwrap().permissions().mode()&0o777,0o700);
            first_path=Some(index.path().to_owned());first=Some(start.elapsed());
            let representative=albums["rows"][0]["id"].as_str().unwrap();
            assert!(rockdock::catalog::artwork_data_uri(index.path(),representative).unwrap().starts_with("data:image/png;base64,"));
            art_time=Some(start.elapsed());row_count_at_first=count;seen_first=true;
        }
    },|row|preview.observe(row)).unwrap();
    assert!(seen_first);assert_eq!(row_count_at_first,1);assert_eq!(scan.imported,300);
    let mut last=None;while let Ok((i,n))=rx.try_recv(){last=Some((i,n));}
    let (index,n)=last.unwrap();assert_eq!(n,300);
    let page=index.page("tracks","","",100).unwrap();assert_eq!(page["rows"][0]["title"],"Track 100");
    assert_eq!(page["rows"][0]["persistent_id"],scan.library["Tracks"]["101"]["Persistent ID"]);
    let album=index.page("album-tracks","Album A","Artist A",100).unwrap();assert_eq!(album["count"],200);
    let artist=index.page("artist-tracks","Artist B","",0).unwrap();assert_eq!(artist["count"],100);
    // Explicit playback rejects a source changed after its recognition.
    fs::write(source.join("000.wav"),b"changed synthetic data").unwrap();assert!(index.media_uri("1").is_err());
    eprintln!("time to first playable/album {:?}; first lazy artwork {:?}; complete scan/preview {:?}; no-preview baseline {:?}",first.unwrap(),art_time.unwrap(),start.elapsed(),baseline_elapsed);
    drop(index);drop(preview);assert!(!first_path.unwrap().exists());
}
#[test]
fn cancelled_preview_never_publishes_itl_or_leaves_index(){
    let lab=Lab::new("cancel");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    for n in 0..40{silent_wav(&source.join(format!("{n:03}.wav")),"Album","Artist",&format!("Track {n}"));}
    let management=lab.0.join("management");fs::create_dir(&management).unwrap();let dest=management.join("new.itl");let cancel=Arc::new(AtomicBool::new(false));let (tx,rx)=mpsc::channel();
    let mut preview=PreviewSession::start(cancel.clone(),move|index,n|{let _=tx.send((index,n));}).unwrap();
    let mut first_path=None;
    let result=rockdock::itl_constructor::scan_to_new_itl_observed(&source,&dest,&cancel,|_,n|{
        if n==1{let (index,_)=rx.recv_timeout(Duration::from_secs(3)).unwrap();first_path=Some(index.path().to_owned());cancel.store(true,Ordering::Relaxed)}
    },|row|preview.observe(row));
    assert!(result.is_err());assert!(!dest.exists());drop(preview);
    while rx.try_recv().is_ok(){}
    assert!(!first_path.unwrap().exists());
}

#[test]
fn preview_owned_empty_stays_byte_identical_until_final_commit(){
    use rockdock::itl_constructor::{create_empty_at,fill_owned_default_observed,is_owned_empty};
    let lab=Lab::new("owned");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    let management=lab.0.join("management");fs::create_dir(&management).unwrap();
    let dest=management.join("Wapititune Library.itl");
    create_empty_at(&dest).unwrap();let original=fs::read(&dest).unwrap();
    for n in 0..12{silent_wav(&source.join(format!("{n:03}.wav")),"Album","Artist",&format!("Track {n}"));}
    let cancel=Arc::new(AtomicBool::new(false));let (tx,rx)=mpsc::channel();
    let mut preview=PreviewSession::start(cancel.clone(),move|index,n|{let _=tx.send((index,n));}).unwrap();
    let mut preview_path=None;
    let result=fill_owned_default_observed(&source,&dest,&cancel,|_,n|{
        if n==1{
            let (index,_)=rx.recv_timeout(Duration::from_secs(3)).unwrap();
            preview_path=Some(index.path().to_owned());assert_eq!(fs::read(&dest).unwrap(),original);
            assert!(is_owned_empty(&dest));cancel.store(true,Ordering::Relaxed);
        }
    },|row|preview.observe(row));
    assert!(result.is_err());drop(preview);while rx.try_recv().is_ok(){}
    assert_eq!(fs::read(&dest).unwrap(),original);assert!(is_owned_empty(&dest));assert!(!preview_path.unwrap().exists());
    // Repeat with the same untouched master, this time permit final commit.
    cancel.store(false,Ordering::Relaxed);let (tx,rx)=mpsc::channel();
    let mut preview=PreviewSession::start(cancel.clone(),move|index,n|{let _=tx.send((index,n));}).unwrap();
    let mut pid=None;
    let report=fill_owned_default_observed(&source,&dest,&cancel,|_,n|{
        if n==1{
            let (index,_)=rx.recv_timeout(Duration::from_secs(3)).unwrap();
            let p=index.page("tracks","","",0).unwrap();
            pid=p["rows"][0]["persistent_id"].as_str().map(str::to_owned);
            assert_eq!(fs::read(&dest).unwrap(),original);
        }
    },|row|preview.observe(row)).unwrap();
    assert_eq!(report["scan"]["imported"],12);assert_ne!(fs::read(&dest).unwrap(),original);assert!(!is_owned_empty(&dest));
    let master=rockdock::itl::import_experimental(&dest).unwrap();
    let matches=master["Tracks"].as_object().unwrap().values().any(|r|r["Persistent ID"].as_str()==pid.as_deref());
    assert!(matches,"preview persistent ID should survive authoritative commit");
}

#[test]
fn pending_partial_batch_becomes_visible_when_scanner_pauses(){
    let lab=Lab::new("timer");let source=lab.0.join("source");fs::create_dir(&source).unwrap();
    silent_wav(&source.join("a.wav"),"Album","Artist","A");
    silent_wav(&source.join("b.wav"),"Album","Artist","B");
    let cancel=Arc::new(AtomicBool::new(false));
    let data=folder::scan(&source,&cancel,|_,_|{}).unwrap();
    let (tx,rx)=mpsc::channel();
    let mut preview=PreviewSession::start(cancel,move|index,n|{tx.send((index,n)).unwrap()}).unwrap();
    preview.observe(Some(&data.library["Tracks"]["1"])).unwrap();
    let (index,n)=rx.recv_timeout(Duration::from_secs(3)).unwrap();assert_eq!(n,1);
    let tick=Instant::now();preview.observe(Some(&data.library["Tracks"]["2"])).unwrap();
    // No terminal event and no additional input: writer's timer must commit.
    let (_,n)=rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(n,2);assert_eq!(index.page("tracks","","",0).unwrap()["count"],2);
    eprintln!("partial-batch publication after {:?}",tick.elapsed());
    preview.observe(None).unwrap();
}
