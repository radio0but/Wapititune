// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit command-line laboratory/import utility. No automatic optical
//! detection, reading or writing; only user-invoked subcommands.
use rockdock::{
    cd_rip::{Disc, Drive, Format, discover_drives},
    cd_rip_execute::{CddaReader, FfmpegEncoder, OpticalReader, Toc, execute, prepare},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
static CANCEL: AtomicBool = AtomicBool::new(false);
extern "C" fn interrupt(_: libc::c_int) {
    CANCEL.store(true, Ordering::Relaxed)
}
#[derive(Serialize, Deserialize)]
struct DiscSpec {
    toc: Toc,
    disc: Disc,
}
fn drive(path: &str) -> Result<OpticalReader, String> {
    let p = PathBuf::from(path);
    let name = p
        .file_name()
        .and_then(|p| p.to_str())
        .ok_or("Nom de lecteur invalide")?
        .to_string();
    OpticalReader::new(Drive {
        name,
        device: p,
        model: String::new(),
    })
}
fn format(s: &str) -> Result<Format, String> {
    if s == "alac" {
        return Ok(Format::Alac);
    }
    if s == "wav" {
        return Ok(Format::Wav);
    }
    if let Some(s) = s.strip_prefix("mp3:") {
        return Ok(Format::Mp3 {
            kbps: s.parse().map_err(|_| "Débit MP3 invalide")?,
        });
    }
    if let Some(s) = s.strip_prefix("flac:") {
        return Ok(Format::Flac {
            compression: s.parse().map_err(|_| "Compression FLAC invalide")?,
        });
    }
    Err("Format requis : mp3:320, flac:5, alac ou wav".into())
}
fn selected(s: &str) -> Result<Vec<u8>, String> {
    s.split(',')
        .map(|p| p.parse().map_err(|_| "Numéro de piste invalide".into()))
        .collect()
}
fn show<T: Serialize>(v: &T) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(v).map_err(|e| e.to_string())?
    );
    Ok(())
}
fn spec(p: &str) -> Result<DiscSpec, String> {
    let path = Path::new(p);
    let m = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > 1024 * 1024 {
        return Err("Fichier JSON local inférieur à 1 Mio requis".into());
    }
    serde_json::from_reader(fs::File::open(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
fn run(args: &[String]) -> Result<(), String> {
    match args{
        [cmd] if cmd=="list"=>{
            let drives=discover_drives(Path::new("/sys/class/block"),Path::new("/dev"))?;
            show(&serde_json::json!({"drives":drives,"libcdio_available":OpticalReader::available(),"encoding_available":FfmpegEncoder::available()}))
        }
        [cmd,device] if cmd=="inspect"=>{
            let mut reader=drive(device)?;let toc=reader.read_toc(&CANCEL)?;let disc=toc.placeholder_disc()?;
            show(&DiscSpec{toc,disc})
        }
        [cmd,json,fmt,destination,tracks] if cmd=="preview"=>{
            let s=spec(json)?;let p=prepare(&s.toc,&s.disc,format(fmt)?,Path::new(destination),&selected(tracks)?)?;
            show(p.summary())
        }
        [cmd,device,json,fmt,destination,tracks,token] if cmd=="apply"=>{
            // Explicitly supplied device, plan and token. The wrong
            // token is rejected by execute before any optical command.
            let s=spec(json)?;let p=prepare(&s.toc,&s.disc,format(fmt)?,Path::new(destination),&selected(tracks)?)?;
            let mut reader=drive(device)?;let mut encoder=FfmpegEncoder;
            if !FfmpegEncoder::available(){return Err("FFmpeg/ffprobe indisponible; aucune extraction".into())}
            let report=execute(p,token,&mut reader,&mut encoder,&CANCEL,|i,n|eprintln!("{i}/{n} pistes encodées"))?;
            show(&report)
        }
        _=>Err("Usage : import_cd list | inspect /dev/srN | preview SPEC.json FORMAT DOSSIER TRACKS | apply /dev/srN SPEC.json FORMAT DOSSIER TRACKS TOKEN ; TRACKS=1,2,3".into()),
    }
}
fn main() {
    // Signal handler only sets the cancellation flag. Cleanup happens in
    // normal Rust transaction code, not in the asynchronous handler.
    unsafe {
        libc::signal(libc::SIGINT, interrupt as libc::sighandler_t);
    }
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
