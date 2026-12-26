// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{
    cd_rip::{Drive, Format},
    cd_rip_execute::*,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "wapititune-rip-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p.canonicalize().unwrap())
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn toc() -> Toc {
    Toc {
        source_id: "silent-lab".into(),
        tracks: vec![
            TocTrack {
                number: 1,
                first_sector: 0,
                last_sector: 74,
                audio: true,
            },
            TocTrack {
                number: 2,
                first_sector: 75,
                last_sector: 149,
                audio: true,
            },
            TocTrack {
                number: 3,
                first_sector: 150,
                last_sector: 224,
                audio: false,
            },
        ],
    }
}
#[derive(Default)]
struct MockReader {
    calls: usize,
    changed: bool,
    short: bool,
    cancel: bool,
}
impl CddaReader for MockReader {
    fn read_toc(&mut self, _: &AtomicBool) -> Result<Toc, String> {
        self.calls += 1;
        let mut t = toc();
        if self.changed {
            t.tracks[1].last_sector -= 1;
        }
        Ok(t)
    }
    fn copy_pcm(
        &mut self,
        t: &TocTrack,
        out: &mut dyn Write,
        c: &AtomicBool,
    ) -> Result<(), String> {
        self.calls += 1;
        if self.cancel {
            c.store(true, Ordering::Relaxed);
            return Err("Cancelled synthetic read".into());
        }
        let size = (t.sectors()? * 2352) as usize - if self.short { 4 } else { 0 };
        out.write_all(&vec![0; size]).map_err(|e| e.to_string())
    }
}
#[derive(Default)]
struct MockEncoder {
    calls: usize,
    fail: bool,
    race: Option<PathBuf>,
}
impl Encoder for MockEncoder {
    fn encode(
        &mut self,
        input: &Path,
        out: &Path,
        _: &Format,
        t: &EncodeTags,
        _: &AtomicBool,
    ) -> Result<(), String> {
        self.calls += 1;
        assert!(fs::read(input).unwrap().iter().all(|x| *x == 0));
        assert!(t.title.contains("Silent"));
        if let Some(path) = &self.race {
            fs::create_dir(path).map_err(|e| e.to_string())?;
            fs::write(path.join("keep"), b"sentinel").unwrap()
        }
        if self.fail {
            return Err("Encoder test error".into());
        }
        fs::write(out, b"fake-encoding").map_err(|e| e.to_string())
    }
}
fn plan(t: &Toc, d: &Path, fmt: Format, selected: &[u8]) -> PreparedRip {
    let mut disc = t.placeholder_disc().unwrap();
    disc.album = "Synthetic silence".into();
    disc.album_artist = "Fictif".into();
    disc.genre = "Test".into();
    disc.year = Some(2001);
    for p in &mut disc.tracks {
        p.title = format!("Silent / track {}", p.number);
        p.artist = "Synthétique".into();
    }
    prepare(t, &disc, fmt, d, selected).unwrap()
}
#[test]
fn preview_and_transaction_are_explicit_and_no_clobber() {
    let lab = Lab::new();
    let c = AtomicBool::new(false);
    let t = toc();
    fs::write(lab.0.join("existing.mp3"), b"sentinel").unwrap();
    let p = plan(&t, &lab.0, Format::Mp3 { kbps: 320 }, &[2]);
    let target = p.summary().album_directory.clone();
    let token = p.summary().token.clone();
    assert_eq!(p.summary().tracks[0].pcm_bytes, 44100 * 4);
    assert!(!target.exists());
    let mut source = MockReader::default();
    let mut enc = MockEncoder::default();
    assert!(execute(p, "wrong", &mut source, &mut enc, &c, |_, _| {}).is_err());
    assert_eq!(source.calls, 0);
    assert!(!target.exists());
    let p = plan(&t, &lab.0, Format::Mp3 { kbps: 320 }, &[2]);
    let mut progress = vec![];
    let r = execute(p, &token, &mut source, &mut enc, &c, |i, n| {
        progress.push((i, n))
    })
    .unwrap();
    assert_eq!(progress, [(1, 1)]);
    assert_eq!(enc.calls, 1);
    assert_eq!(
        fs::read(&r.tracks[0].destination).unwrap(),
        b"fake-encoding"
    );
    assert_eq!(fs::read(lab.0.join("existing.mp3")).unwrap(), b"sentinel");
    let disc = t.placeholder_disc().unwrap();
    assert!(prepare(&t, &disc, Format::Wav, &lab.0, &[3]).is_err());
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
}
#[test]
fn stale_disc_short_read_cancel_encoder_failure_and_collision_are_safe() {
    for mode in 0..5 {
        let lab = Lab::new();
        let c = AtomicBool::new(false);
        let t = toc();
        let p = plan(&t, &lab.0, Format::Flac { compression: 5 }, &[1]);
        let token = p.summary().token.clone();
        let target = p.summary().album_directory.clone();
        let mut reader = MockReader {
            changed: mode == 0,
            short: mode == 1,
            cancel: mode == 2,
            ..Default::default()
        };
        let mut encoder = MockEncoder {
            fail: mode == 3,
            race: if mode == 4 {
                Some(target.clone())
            } else {
                None
            },
            ..Default::default()
        };
        assert!(execute(p, &token, &mut reader, &mut encoder, &c, |_, _| {}).is_err());
        if mode == 4 {
            assert_eq!(fs::read(target.join("keep")).unwrap(), b"sentinel")
        } else {
            assert!(!target.exists());
        }
        assert!(!fs::read_dir(&lab.0).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".wapititune-cd-")
        }));
    }
}
#[test]
fn optional_abi_detection_does_not_open_any_drive() {
    // Only symbol resolution is exercised. Never call read_toc on a real
    // optical device in CI, even if /dev/sr0 exists!
    let _ = OpticalReader::available();
    assert!(
        OpticalReader::new(Drive {
            name: "sr0".into(),
            device: "/tmp/disc.iso".into(),
            model: "bad target".into()
        })
        .is_err()
    );
    assert!(
        OpticalReader::new(Drive {
            name: "sda".into(),
            device: "/dev/sda".into(),
            model: "not optical".into()
        })
        .is_err()
    );
}
#[test]
fn actual_encoders_and_decoded_pcm_verified_on_original_silence() {
    if !FfmpegEncoder::available() {
        eprintln!("Optional FFmpeg not present: skipping real encoding fixture");
        return;
    }
    for fmt in [
        Format::Mp3 { kbps: 192 },
        Format::Flac { compression: 5 },
        Format::Alac,
        Format::Wav,
    ] {
        let lab = Lab::new();
        let c = AtomicBool::new(false);
        let t = toc();
        let p = plan(&t, &lab.0, fmt.clone(), &[1]);
        let token = p.summary().token.clone();
        let mut reader = MockReader::default();
        let mut encoder = FfmpegEncoder;
        let r = execute(p, &token, &mut reader, &mut encoder, &c, |_, _| {})
            .unwrap_or_else(|e| panic!("{fmt:?}: {e}"));
        assert!(fs::metadata(&r.tracks[0].destination).unwrap().len() > 100);
        assert_eq!(fs::read_dir(r.album_directory).unwrap().count(), 1);
    }
}
