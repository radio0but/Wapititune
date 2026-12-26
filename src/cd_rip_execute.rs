// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit CDDA extraction transaction. Optical hardware and encoding are
//! independently injectable so the full transaction is testable with silence.
use crate::cd_rip::{Disc, DiscTrack, Drive, Format};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::os::unix::{
    ffi::OsStrExt,
    fs::{DirBuilderExt, FileTypeExt, MetadataExt},
};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn check(c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Relaxed) {
        Err("Extraction annulée".into())
    } else {
        Ok(())
    }
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
const FRAME_BYTES: u64 = 2352;
const FRAMES_PER_SECOND: u64 = 75;
const MAX_SECTORS: u64 = 500_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TocTrack {
    pub number: u8,
    pub first_sector: i32,
    pub last_sector: i32,
    pub audio: bool,
}
impl TocTrack {
    pub fn sectors(&self) -> Result<u64> {
        if self.first_sector < 0 || self.last_sector < self.first_sector {
            return Err("Secteurs de piste invalides".into());
        }
        let count = (i64::from(self.last_sector) - i64::from(self.first_sector) + 1) as u64;
        if count > MAX_SECTORS {
            return Err("Piste CD trop longue".into());
        }
        Ok(count)
    }
    fn bytes(&self) -> Result<u64> {
        Ok(self.sectors()? * FRAME_BYTES)
    }
    fn seconds(&self) -> Result<u32> {
        Ok(((self.sectors()? + FRAMES_PER_SECOND / 2) / FRAMES_PER_SECOND).max(1) as u32)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Toc {
    pub source_id: String,
    pub tracks: Vec<TocTrack>,
}
impl Toc {
    fn validate(&self) -> Result<()> {
        if self.source_id.is_empty() || self.tracks.is_empty() || self.tracks.len() > 99 {
            return Err("TOC vide ou invalide".into());
        }
        let (mut previous_number, mut previous_end, mut total) = (0, -1, 0u64);
        for t in &self.tracks {
            if t.number <= previous_number || t.number > 99 || t.first_sector <= previous_end {
                return Err("Pistes désordonnées ou chevauchantes".into());
            }
            total += t.sectors()?;
            previous_end = t.last_sector;
            previous_number = t.number;
        }
        if total > MAX_SECTORS {
            return Err("TOC CD au-delà de la limite".into());
        }
        Ok(())
    }
    pub fn placeholder_disc(&self) -> Result<Disc> {
        self.validate()?;
        Ok(Disc {
            album: "Album CD".into(),
            album_artist: "".into(),
            year: None,
            genre: "".into(),
            tracks: self
                .tracks
                .iter()
                .filter(|t| t.audio)
                .map(|t| {
                    Ok(DiscTrack {
                        number: t.number,
                        title: format!("Piste {}", t.number),
                        artist: "".into(),
                        duration_seconds: t.seconds()?,
                    })
                })
                .collect::<Result<Vec<_>>>()?,
        })
    }
}
/// The implementation supplies signed little-endian stereo CDDA PCM. It
/// must not play the audio or mutate source media.
pub trait CddaReader {
    fn read_toc(&mut self, cancel: &AtomicBool) -> Result<Toc>;
    fn copy_pcm(
        &mut self,
        track: &TocTrack,
        output: &mut dyn Write,
        cancel: &AtomicBool,
    ) -> Result<()>;
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EncodeTags {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub year: Option<u16>,
    pub genre: String,
    pub track: u8,
    pub total_tracks: u8,
}
pub trait Encoder {
    fn encode(
        &mut self,
        input: &Path,
        output: &Path,
        format: &Format,
        tags: &EncodeTags,
        cancel: &AtomicBool,
    ) -> Result<()>;
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RipSelection {
    pub number: u8,
    pub destination: PathBuf,
    pub pcm_bytes: u64,
    pub tags: EncodeTags,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RipSummary {
    pub token: String,
    pub source_id: String,
    pub album_directory: PathBuf,
    pub tracks: Vec<RipSelection>,
    pub format: Format,
    pub total_pcm_bytes: u64,
}
pub struct PreparedRip {
    summary: RipSummary,
    toc: Toc,
    parent: PathBuf,
    parent_identity: (u64, u64),
}
impl PreparedRip {
    pub fn summary(&self) -> &RipSummary {
        &self.summary
    }
}
fn safe_dir(p: &Path) -> Result<(u64, u64)> {
    let m = fs::symlink_metadata(p).map_err(err)?;
    if !m.is_dir() || p.canonicalize().map_err(err)? != p {
        return Err("Dossier destination local, canonique et réel requis".into());
    }
    Ok((m.dev(), m.ino()))
}
fn component(raw: &str) -> String {
    let mut s = String::new();
    for c in raw.chars() {
        let c = if c.is_control()
            || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        {
            '_'
        } else {
            c
        };
        if s.len() + c.len_utf8() > 100 {
            break;
        }
        s.push(c);
    }
    let s = s.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if s.is_empty() {
        "Sans titre".into()
    } else {
        s.into()
    }
}
fn extension(fmt: &Format) -> Result<&'static str> {
    match fmt {
        Format::Mp3 { kbps } if matches!(kbps, 96 | 128 | 160 | 192 | 224 | 256 | 320) => Ok("mp3"),
        Format::Flac { compression } if *compression <= 8 => Ok("flac"),
        Format::Alac => Ok("m4a"),
        Format::Wav => Ok("wav"),
        _ => Err("Choix d’encodage invalide".into()),
    }
}
fn ensure_absent(p: &Path) -> Result<()> {
    match fs::symlink_metadata(p) {
        Ok(_) => Err(format!("La destination existe déjà : {}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(err(e)),
    }
}
fn validate_tags(t: &EncodeTags) -> Result<()> {
    for s in [&t.title, &t.artist, &t.album, &t.album_artist, &t.genre] {
        if s.len() > 4096 || s.contains('\0') {
            return Err("Métadonnée CD trop longue ou invalide".into());
        }
    }
    if t.track == 0
        || t.track > 99
        || t.total_tracks == 0
        || t.year.is_some_and(|y| y == 0 || y > 9999)
    {
        return Err("Métadonnée de piste invalide".into());
    }
    Ok(())
}
pub fn prepare(
    toc: &Toc,
    disc: &Disc,
    format: Format,
    parent: &Path,
    selected: &[u8],
) -> Result<PreparedRip> {
    toc.validate()?;
    let ident = safe_dir(parent)?;
    let ext = extension(&format)?;
    let target = parent.join(format!(
        "{} - {}",
        component(&disc.album_artist),
        component(&disc.album)
    ));
    ensure_absent(&target)?;
    let metadata = disc
        .tracks
        .iter()
        .map(|t| (t.number, t))
        .collect::<std::collections::BTreeMap<_, _>>();
    if metadata.len() != disc.tracks.len() {
        return Err("Métadonnées de pistes dupliquées".into());
    }
    let wanted = selected
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    if wanted.is_empty() || wanted.len() != selected.len() {
        return Err("Sélection vide ou répétée".into());
    }
    let mut tracks = Vec::new();
    for t in &toc.tracks {
        if !wanted.contains(&t.number) {
            continue;
        }
        if !t.audio {
            return Err("Piste de données interdite dans l’extraction audio".into());
        }
        let m = metadata
            .get(&t.number)
            .ok_or("Métadonnées de la piste manquantes")?;
        if m.duration_seconds != t.seconds()? {
            return Err("Durée des métadonnées différente de la TOC".into());
        }
        let tags = EncodeTags {
            title: m.title.clone(),
            artist: m.artist.clone(),
            album: disc.album.clone(),
            album_artist: disc.album_artist.clone(),
            year: disc.year,
            genre: disc.genre.clone(),
            track: t.number,
            total_tracks: toc.tracks.len() as u8,
        };
        validate_tags(&tags)?;
        let name = format!("{:02} - {}.{}", t.number, component(&m.title), ext);
        tracks.push(RipSelection {
            number: t.number,
            destination: target.join(name),
            pcm_bytes: t.bytes()?,
            tags,
        });
    }
    if tracks.len() != wanted.len() {
        return Err("Piste sélectionnée inconnue".into());
    }
    let total_pcm_bytes = tracks.iter().map(|t| t.pcm_bytes).sum();
    let token = hash(&serde_json::to_vec(&(toc, &target, &tracks, &format, ident)).map_err(err)?);
    Ok(PreparedRip {
        summary: RipSummary {
            token,
            source_id: toc.source_id.clone(),
            album_directory: target,
            tracks,
            format,
            total_pcm_bytes,
        },
        toc: toc.clone(),
        parent: parent.into(),
        parent_identity: ident,
    })
}
fn rename_new(from: &Path, to: &Path) -> Result<()> {
    let f = std::ffi::CString::new(from.as_os_str().as_bytes()).map_err(err)?;
    let t = std::ffi::CString::new(to.as_os_str().as_bytes()).map_err(err)?;
    // Linux no-clobber rename. If unsupported, fail without publication.
    if unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            f.as_ptr(),
            libc::AT_FDCWD,
            t.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    } != 0
    {
        return Err(format!(
            "Publication atomique refusée : {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}
fn sync_directory(dir: &Path) -> Result<()> {
    File::open(dir).map_err(err)?.sync_all().map_err(err)
}
fn file_size(p: &Path) -> Result<u64> {
    let meta = fs::symlink_metadata(p).map_err(err)?;
    if !meta.is_file() {
        return Err("Fichier régulier requis".into());
    }
    Ok(meta.len())
}
struct BoundedPcm<'a> {
    out: &'a mut File,
    remaining: u64,
}
impl Write for BoundedPcm<'_> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if data.len() as u64 > self.remaining {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "CDDA reader exceeded expected track size",
            ));
        }
        let n = self.out.write(data)?;
        self.remaining -= n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}
pub fn execute(
    plan: PreparedRip,
    confirmed_token: &str,
    reader: &mut dyn CddaReader,
    encoder: &mut dyn Encoder,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize),
) -> Result<RipSummary> {
    if plan.summary.token != confirmed_token {
        return Err("Confirmation explicite du plan d’extraction requise".into());
    }
    check(cancel)?;
    if safe_dir(&plan.parent)? != plan.parent_identity {
        return Err("Dossier cible remplacé depuis l’aperçu".into());
    }
    ensure_absent(&plan.summary.album_directory)?;
    if reader.read_toc(cancel)? != plan.toc {
        return Err("Le CD ou sa table des pistes a changé depuis l’aperçu".into());
    }
    let stage = plan.parent.join(format!(
        ".wapititune-cd-{}-{}",
        std::process::id(),
        &plan.summary.token[..16]
    ));
    DirBuilder::new().mode(0o700).create(&stage).map_err(err)?;
    let result = (|| {
        for (i, track) in plan.summary.tracks.iter().enumerate() {
            check(cancel)?;
            let toc = plan
                .toc
                .tracks
                .iter()
                .find(|t| t.number == track.number)
                .ok_or("Piste disparue du plan")?;
            let raw = stage.join(format!(".track-{}.pcm", track.number));
            let mut out = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&raw)
                .map_err(err)?;
            if reader.read_toc(cancel)? != plan.toc {
                return Err("Le CD a changé avant l’extraction d’une piste".into());
            }
            {
                let mut bounded = BoundedPcm {
                    out: &mut out,
                    remaining: track.pcm_bytes,
                };
                reader.copy_pcm(toc, &mut bounded, cancel)?;
                if bounded.remaining != 0 {
                    return Err("Lecture PCM incomplète".into());
                }
            }
            out.sync_all().map_err(err)?;
            drop(out);
            if file_size(&raw)? != track.pcm_bytes {
                return Err("Taille PCM différente de la TOC : aucune publication".into());
            }
            check(cancel)?;
            let destination = stage.join(
                track
                    .destination
                    .file_name()
                    .ok_or("Nom de piste invalide")?,
            );
            ensure_absent(&destination)?;
            encoder.encode(
                &raw,
                &destination,
                &plan.summary.format,
                &track.tags,
                cancel,
            )?;
            check(cancel)?;
            if file_size(&destination)? == 0 {
                return Err("Encodeur a produit un fichier vide".into());
            }
            File::open(&destination)
                .map_err(err)?
                .sync_all()
                .map_err(err)?;
            fs::remove_file(raw).map_err(err)?;
            progress(i + 1, plan.summary.tracks.len());
        }
        check(cancel)?;
        if reader.read_toc(cancel)? != plan.toc {
            return Err("Le CD a changé pendant l’extraction".into());
        }
        if safe_dir(&plan.parent)? != plan.parent_identity {
            return Err("Dossier cible remplacé pendant l’extraction".into());
        }
        // Only the planned regular encoded files may be published.
        let expected = plan
            .summary
            .tracks
            .iter()
            .map(|t| t.destination.file_name().unwrap().to_owned())
            .collect::<std::collections::BTreeSet<_>>();
        let mut actual = std::collections::BTreeSet::new();
        for entry in fs::read_dir(&stage).map_err(err)? {
            let e = entry.map_err(err)?;
            if !e.file_type().map_err(err)?.is_file() {
                return Err("Entrée temporaire inattendue".into());
            }
            actual.insert(e.file_name());
        }
        if actual != expected {
            return Err("Le dossier temporaire contient des entrées inattendues".into());
        }
        sync_directory(&stage)?;
        check(cancel)?;
        rename_new(&stage, &plan.summary.album_directory)?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    sync_directory(&plan.parent)
        .map_err(|e| format!("Album publié, mais confirmation disque impossible : {e}"))?;
    Ok(plan.summary)
}

/// FFmpeg is optional at runtime, no shell or PATH override accepted.
pub struct FfmpegEncoder;
fn run(cmd: &mut Command, cancel: &AtomicBool) -> Result<()> {
    check(cancel)?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(err)?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Encodage annulé".into());
        }
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("Encodeur ou analyseur a échoué : {status}")),
            Ok(None) => thread::sleep(Duration::from_millis(40)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(err(e));
            }
        }
    }
}
impl FfmpegEncoder {
    pub fn available() -> bool {
        Path::new("/usr/bin/ffmpeg").is_file() && Path::new("/usr/bin/ffprobe").is_file()
    }
}
impl Encoder for FfmpegEncoder {
    fn encode(
        &mut self,
        input: &Path,
        output: &Path,
        format: &Format,
        tags: &EncodeTags,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if !Self::available() {
            return Err("FFmpeg et ffprobe sont requis pour importer un CD".into());
        }
        extension(format)?;
        validate_tags(tags)?;
        ensure_absent(output)?;
        let mut cmd = Command::new("/usr/bin/ffmpeg");
        cmd.args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-n",
            "-f",
            "s16le",
            "-ar",
            "44100",
            "-ac",
            "2",
            "-i",
        ])
        .arg(input)
        .args(["-map_metadata", "-1", "-map", "0:a:0"]);
        let expected = match format {
            Format::Mp3 { kbps } => {
                cmd.args([
                    "-c:a",
                    "libmp3lame",
                    "-b:a",
                    &format!("{kbps}k"),
                    "-id3v2_version",
                    "3",
                ]);
                "mp3"
            }
            Format::Flac { compression } => {
                cmd.args([
                    "-c:a",
                    "flac",
                    "-compression_level",
                    &compression.to_string(),
                ]);
                "flac"
            }
            Format::Alac => {
                cmd.args(["-c:a", "alac"]);
                "alac"
            }
            Format::Wav => {
                cmd.args(["-c:a", "pcm_s16le"]);
                "pcm_s16le"
            }
        };
        let track = format!("{}/{}", tags.track, tags.total_tracks);
        for (key, value) in [
            ("title", tags.title.as_str()),
            ("artist", tags.artist.as_str()),
            ("album", tags.album.as_str()),
            ("album_artist", tags.album_artist.as_str()),
            ("genre", tags.genre.as_str()),
            ("track", &track),
        ] {
            if !value.is_empty() {
                cmd.args(["-metadata", &format!("{key}={value}")]);
            }
        }
        if let Some(y) = tags.year {
            cmd.args(["-metadata", &format!("date={y}")]);
        }
        cmd.arg(output).stdout(Stdio::null());
        run(&mut cmd, cancel)?;
        // Probe only the newly generated audio, never the drive or source.
        let probe = output.with_extension("probe.json");
        let report = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
            .map_err(err)?;
        let mut cmd = Command::new("/usr/bin/ffprobe");
        cmd.args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,channels,sample_rate:format_tags",
            "-of",
            "json",
        ])
        .arg(output)
        .stdout(report);
        let result = (|| {
            run(&mut cmd, cancel)?;
            let mut data = Vec::new();
            File::open(&probe)
                .map_err(err)?
                .take(65537)
                .read_to_end(&mut data)
                .map_err(err)?;
            if data.len() > 65536 {
                return Err("Rapport d’encodage trop grand".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&data).map_err(err)?;
            let streams = v["streams"]
                .as_array()
                .ok_or("Flux audio non vérifiables")?;
            if streams.len() != 1
                || streams[0]["codec_name"] != expected
                || streams[0]["sample_rate"] != "44100"
                || streams[0]["channels"] != 2
            {
                return Err("Codec, fréquence ou canaux inattendus après encodage".into());
            }
            let metadata = v["format"]["tags"]
                .as_object()
                .ok_or("Métadonnées encodées absentes")?;
            for (key, value) in [
                ("title", tags.title.as_str()),
                ("artist", tags.artist.as_str()),
                ("album", tags.album.as_str()),
            ] {
                if !value.is_empty()
                    && !metadata
                        .iter()
                        .any(|(k, v)| k.eq_ignore_ascii_case(key) && v.as_str() == Some(value))
                {
                    return Err(format!("Métadonnée {key} non conservée après encodage"));
                }
            }
            // RIFF/WAV has limited tag support; other formats must preserve
            // optional artist, genre, year and track identity too.
            if !matches!(format, Format::Wav) {
                for (key, value) in [
                    ("album_artist", tags.album_artist.as_str()),
                    ("genre", tags.genre.as_str()),
                    ("track", track.as_str()),
                ] {
                    if !value.is_empty()
                        && !metadata
                            .iter()
                            .any(|(k, v)| k.eq_ignore_ascii_case(key) && v.as_str() == Some(value))
                    {
                        return Err(format!("Métadonnée {key} non conservée après encodage"));
                    }
                }
                if let Some(y) = tags.year {
                    if !metadata.iter().any(|(k, v)| {
                        k.eq_ignore_ascii_case("date") && v.as_str() == Some(y.to_string().as_str())
                    }) {
                        return Err("Année non conservée après encodage".into());
                    }
                }
            }
            Ok(())
        })();
        let _ = fs::remove_file(probe);
        result?;
        // Verify an actual decode of the staged track (not playback).
        // For lossless codecs every PCM byte must match; MP3 is lossy, so
        // check decoded stereo frame count allowing two MPEG audio frames
        // of encoder/decoder delay and padding. No source file is mutated.
        let decoded = output.with_extension("verify.pcm");
        ensure_absent(&decoded)?;
        let mut cmd = Command::new("/usr/bin/ffmpeg");
        cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error", "-n", "-i"])
            .arg(output)
            .args(["-map", "0:a:0", "-c:a", "pcm_s16le", "-f", "s16le"])
            .arg(&decoded)
            .stdout(Stdio::null());
        let result = (|| {
            run(&mut cmd, cancel)?;
            let actual = file_size(&decoded)?;
            let expected = file_size(input)?;
            if actual % 4 != 0 || expected % 4 != 0 || actual == 0 {
                return Err("Trames PCM décodées invalides".into());
            }
            if matches!(format, Format::Mp3 { .. }) {
                if actual.abs_diff(expected) > 2 * 1152 * 4 {
                    return Err("Nombre de trames décodées MP3 inattendu".into());
                }
            } else {
                if actual != expected {
                    return Err("Nombre de trames décodées sans perte différent".into());
                }
                let mut a = File::open(input).map_err(err)?;
                let mut b = File::open(&decoded).map_err(err)?;
                let mut x = [0u8; 65536];
                let mut y = [0u8; 65536];
                let (mut left, mut right) = (Sha256::new(), Sha256::new());
                loop {
                    check(cancel)?;
                    let n = a.read(&mut x).map_err(err)?;
                    if n == 0 {
                        break;
                    }
                    b.read_exact(&mut y[..n]).map_err(err)?;
                    left.update(&x[..n]);
                    right.update(&y[..n]);
                }
                if left.finalize() != right.finalize() {
                    return Err("PCM décodé différent pour un format sans perte".into());
                }
            }
            Ok(())
        })();
        let _ = fs::remove_file(decoded);
        result
    }
}

// Optional system libcdio / libcdio-paranoia ABI: dynamically loaded at use
// only. Source declarations verified against installed public headers.
// No driver calls in available(), no auto device selection, no image fallback.
mod optical {
    use super::*;
    use std::{
        cell::Cell,
        ffi::{CString, c_char, c_int, c_long, c_void},
        mem::transmute_copy,
        ptr,
    };
    struct Library(*mut c_void);
    impl Library {
        fn open(name: &str) -> Result<Self> {
            let name = CString::new(name).map_err(err)?;
            let p = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            if p.is_null() {
                return Err(format!(
                    "Bibliothèque CDDA indisponible : {}",
                    name.to_string_lossy()
                ));
            }
            Ok(Self(p))
        }
        fn symbol<T: Copy>(&self, name: &str) -> Result<T> {
            let s = CString::new(name).map_err(err)?;
            let p = unsafe { libc::dlsym(self.0, s.as_ptr()) };
            if p.is_null() || std::mem::size_of::<T>() != std::mem::size_of::<*mut c_void>() {
                return Err(format!("ABI CDDA incompatible : {name}"));
            }
            // A private, typed caller supplies the function pointer type
            // declared in the corresponding versioned C header.
            Ok(unsafe { transmute_copy(&p) })
        }
    }
    impl Drop for Library {
        fn drop(&mut self) {
            unsafe {
                libc::dlclose(self.0);
            }
        }
    }
    type Ptr = *mut c_void;
    type Open = unsafe extern "C" fn(*const c_char) -> Ptr;
    type Destroy = unsafe extern "C" fn(Ptr);
    type TrackNum = unsafe extern "C" fn(Ptr) -> u8;
    type TrackInfo = unsafe extern "C" fn(Ptr, u8) -> i32;
    type Identify = unsafe extern "C" fn(*const c_char, c_int, *mut *mut c_char) -> Ptr;
    type Action = unsafe extern "C" fn(Ptr) -> c_int;
    type Init = unsafe extern "C" fn(Ptr) -> Ptr;
    type Mode = unsafe extern "C" fn(Ptr, c_int);
    type Range = unsafe extern "C" fn(Ptr, c_long, c_long);
    type Seek = unsafe extern "C" fn(Ptr, i32, c_int) -> i32;
    type Callback = extern "C" fn(c_long, c_int);
    type ReadSector = unsafe extern "C" fn(Ptr, Option<Callback>, c_int) -> *mut i16;
    struct DiscHandle(Ptr, Destroy);
    impl Drop for DiscHandle {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    struct CddaHandle(Ptr, Action);
    impl Drop for CddaHandle {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    struct ParanoiaHandle(Ptr, Destroy);
    impl Drop for ParanoiaHandle {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    thread_local! {static BAD_READ:Cell<bool>=const{Cell::new(false)};}
    extern "C" fn read_callback(_: c_long, status: c_int) {
        if matches!(status, 6 | 12 | 13) {
            BAD_READ.with(|f| f.set(true));
        }
    }
    pub struct OpticalReader {
        drive: Drive,
    }
    impl OpticalReader {
        pub fn new(drive: Drive) -> Result<Self> {
            // Pure validation; hardware access is explicitly deferred.
            let d = Self { drive };
            d.name()?;
            Ok(d)
        }
        fn name(&self) -> Result<&str> {
            let n = self.drive.name.as_str();
            if !n.starts_with("sr")
                || n.len() < 3
                || !n[2..].bytes().all(|b| b.is_ascii_digit())
                || self.drive.device != Path::new("/dev").join(n)
            {
                return Err("Sélectionnez un lecteur optique Linux /dev/srN explicitement".into());
            }
            Ok(n)
        }
        fn checked_device(&self) -> Result<CString> {
            let n = self.name()?;
            if fs::read_to_string(Path::new("/sys/class/block").join(n).join("device/type"))
                .map_err(err)?
                .trim()
                != "5"
            {
                return Err("Le périphérique sélectionné n’est pas un lecteur optique".into());
            }
            let m = fs::symlink_metadata(&self.drive.device).map_err(err)?;
            if !m.file_type().is_block_device() {
                return Err("Périphérique bloc optique requis, aucun lien symbolique".into());
            }
            let sysdev = fs::read_to_string(Path::new("/sys/class/block").join(n).join("dev"))
                .map_err(err)?;
            let rdev = m.rdev();
            let actual = unsafe { format!("{}:{}", libc::major(rdev), libc::minor(rdev)) };
            if sysdev.trim() != actual {
                return Err("Identité du périphérique optique changée".into());
            }
            CString::new(self.drive.device.as_os_str().as_bytes()).map_err(err)
        }
        /// Resolve the exact optional ABI without opening a device.
        pub fn available() -> bool {
            let result = (|| -> Result<()> {
                let cd = Library::open("libcdio.so.21")?;
                let cdda = Library::open("libcdio_cdda.so.2")?;
                let p = Library::open("libcdio_paranoia.so.2")?;
                let _: Open = cd.symbol("cdio_open_linux")?;
                let _: Destroy = cd.symbol("cdio_destroy")?;
                let _: Identify = cdda.symbol("cdio_cddap_identify")?;
                let _: ReadSector = p.symbol("cdio_paranoia_read_limited")?;
                Ok(())
            })();
            result.is_ok()
        }
    }
    impl CddaReader for OpticalReader {
        fn read_toc(&mut self, cancel: &AtomicBool) -> Result<Toc> {
            check(cancel)?;
            let path = self.checked_device()?;
            let cd = Library::open("libcdio.so.21")?;
            let open: Open = cd.symbol("cdio_open_linux")?;
            let destroy: Destroy = cd.symbol("cdio_destroy")?;
            let first: TrackNum = cd.symbol("cdio_get_first_track_num")?;
            let last: TrackNum = cd.symbol("cdio_get_last_track_num")?;
            let start: TrackInfo = cd.symbol("cdio_get_track_lsn")?;
            let end: TrackInfo = cd.symbol("cdio_get_track_last_lsn")?;
            let fmt: TrackInfo = cd.symbol("cdio_get_track_format")?;
            let channels: TrackInfo = cd.symbol("cdio_get_track_channels")?;
            let pre: TrackInfo = cd.symbol("cdio_get_track_preemphasis")?;
            let raw = unsafe { open(path.as_ptr()) };
            if raw.is_null() {
                return Err("Lecteur inaccessible ou aucun CD présent".into());
            }
            let handle = DiscHandle(raw, destroy);
            let a = unsafe { first(handle.0) };
            let z = unsafe { last(handle.0) };
            if a == 0 || z > 99 || z < a {
                return Err("TOC optique invalide".into());
            }
            let mut tracks = Vec::new();
            for n in a..=z {
                check(cancel)?;
                let audio = unsafe { fmt(handle.0, n) } == 0;
                if audio {
                    let ch = unsafe { channels(handle.0, n) };
                    let pe = unsafe { pre(handle.0, n) };
                    if ch == 4 || pe == 1 {
                        return Err("CD quatre canaux ou préaccentué : non pris en charge par cette version".into());
                    }
                }
                tracks.push(TocTrack {
                    number: n,
                    first_sector: unsafe { start(handle.0, n) },
                    last_sector: unsafe { end(handle.0, n) },
                    audio,
                });
            }
            let toc = Toc {
                source_id: {
                    let m = fs::symlink_metadata(&self.drive.device).map_err(err)?;
                    format!(
                        "{}#{}:{}:{}",
                        self.drive.device.display(),
                        m.rdev(),
                        m.dev(),
                        m.ino()
                    )
                },
                tracks,
            };
            toc.validate()?;
            Ok(toc)
        }
        fn copy_pcm(
            &mut self,
            track: &TocTrack,
            output: &mut dyn Write,
            cancel: &AtomicBool,
        ) -> Result<()> {
            check(cancel)?;
            if !track.audio {
                return Err("Lecture audio d'une piste de données interdite".into());
            }
            let current = self.read_toc(cancel)?;
            if current.tracks.iter().find(|t| t.number == track.number) != Some(track) {
                return Err("TOC modifiée avant extraction de la piste".into());
            }
            let path = self.checked_device()?;
            let cdda = Library::open("libcdio_cdda.so.2")?;
            let p = Library::open("libcdio_paranoia.so.2")?;
            let identify: Identify = cdda.symbol("cdio_cddap_identify")?;
            let open: Action = cdda.symbol("cdio_cddap_open")?;
            let close: Action = cdda.symbol("cdio_cddap_close")?;
            let audio: TrackInfo = cdda.symbol("cdio_cddap_track_audiop")?;
            let first: TrackInfo = cdda.symbol("cdio_cddap_track_firstsector")?;
            let last: TrackInfo = cdda.symbol("cdio_cddap_track_lastsector")?;
            let init: Init = p.symbol("cdio_paranoia_init")?;
            let free: Destroy = p.symbol("cdio_paranoia_free")?;
            let mode: Mode = p.symbol("cdio_paranoia_modeset")?;
            let range: Range = p.symbol("cdio_paranoia_set_range")?;
            let seek: Seek = p.symbol("cdio_paranoia_seek")?;
            let read: ReadSector = p.symbol("cdio_paranoia_read_limited")?;
            let raw = unsafe { identify(path.as_ptr(), 0, ptr::null_mut()) };
            if raw.is_null() {
                return Err("CDDA inaccessible".into());
            }
            let drive = CddaHandle(raw, close);
            if unsafe { open(drive.0) } != 0 {
                return Err("Impossible d’ouvrir le CD en lecture audio".into());
            }
            if unsafe { audio(drive.0, track.number) } != 1
                || unsafe { first(drive.0, track.number) } != track.first_sector
                || unsafe { last(drive.0, track.number) } != track.last_sector
            {
                return Err("Bornes CDDA divergentes : extraction refusée".into());
            }
            let raw = unsafe { init(drive.0) };
            if raw.is_null() {
                return Err("Initialisation de la correction CDDA impossible".into());
            }
            let p = ParanoiaHandle(raw, free);
            // PARANOIA_MODE_FULL includes N E V E R S K I P; the bounded
            // retries and callback below reject failed reads rather than
            // silently substituting damaged audio.
            unsafe {
                mode(p.0, 0xff);
                range(p.0, track.first_sector.into(), track.last_sector.into());
            }
            if unsafe { seek(p.0, track.first_sector, libc::SEEK_SET) } < 0 {
                return Err("Positionnement CDDA impossible".into());
            }
            let mut bytes = [0u8; 2352];
            for _ in 0..track.sectors()? {
                check(cancel)?;
                BAD_READ.with(|f| f.set(false));
                let samples = unsafe { read(p.0, Some(read_callback), 20) };
                if samples.is_null() || BAD_READ.with(Cell::get) {
                    return Err(
                        "Erreur de lecture CDDA non certifiable : aucun album publié".into(),
                    );
                }
                // libcdio returns exactly one host-endian CD frame, valid
                // until its next read; convert explicitly to little endian.
                let pcm = unsafe { std::slice::from_raw_parts(samples, 1176) };
                for (i, s) in pcm.iter().enumerate() {
                    bytes[2 * i..2 * i + 2].copy_from_slice(&s.to_le_bytes());
                }
                output.write_all(&bytes).map_err(err)?;
            }
            Ok(())
        }
    }
}
pub use optical::OpticalReader;
