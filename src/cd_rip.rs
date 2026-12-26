// SPDX-License-Identifier: AGPL-3.0-only
//! CD ripping planning and read-only optical drive discovery. No optical
//! command, insertion event or ripping process is initiated automatically.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Drive {
    pub name: String,
    pub device: PathBuf,
    pub model: String,
}
/// Linux sysfs drive type 5 = CD/DVD optical. Read-only; no /dev access.
pub fn discover_drives(sys_block: &Path, dev_root: &Path) -> Result<Vec<Drive>, String> {
    let mut drives = Vec::new();
    for entry in fs::read_dir(sys_block).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("sr")
            || name.len() < 3
            || !name[2..].bytes().all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let kind = fs::read_to_string(entry.path().join("device/type")).unwrap_or_default();
        if kind.trim() != "5" {
            continue;
        }
        let model = fs::read_to_string(entry.path().join("device/model"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        drives.push(Drive {
            name: name.clone(),
            device: dev_root.join(name),
            model,
        });
    }
    drives.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(drives)
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Format {
    Mp3 { kbps: u16 },
    Flac { compression: u8 },
    Alac,
    Wav,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscTrack {
    pub number: u8,
    pub title: String,
    pub artist: String,
    pub duration_seconds: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Disc {
    pub album: String,
    pub album_artist: String,
    pub year: Option<u16>,
    pub genre: String,
    pub tracks: Vec<DiscTrack>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RipPlan {
    pub format: Format,
    pub directory: PathBuf,
    pub tracks: Vec<RipTrack>,
    pub disc: Disc,
    pub hardware_readable: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RipTrack {
    pub track: DiscTrack,
    pub destination: PathBuf,
}
fn safe_name(s: &str) -> String {
    let clean = s
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .take(80)
        .collect::<String>();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if clean.is_empty() {
        "Sans titre".into()
    } else {
        clean.into()
    }
}
pub fn preview(
    disc: &Disc,
    format: Format,
    directory: &Path,
    selected: &[u8],
) -> Result<RipPlan, String> {
    let canonical = directory.canonicalize().map_err(|e| e.to_string())?;
    if canonical != directory
        || !fs::symlink_metadata(directory)
            .map_err(|e| e.to_string())?
            .is_dir()
    {
        return Err("Dossier local réel requis".into());
    }
    let ext = match format {
        Format::Mp3 { kbps } if matches!(kbps, 96 | 128 | 160 | 192 | 224 | 256 | 320) => "mp3",
        Format::Flac { compression } if compression <= 8 => "flac",
        Format::Alac => "m4a",
        Format::Wav => "wav",
        _ => return Err("Option d’encodage invalide".into()),
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut tracks = Vec::new();
    for t in &disc.tracks {
        if !(1..=99).contains(&t.number) || !seen.insert(t.number) {
            return Err("Piste invalide ou dupliquée".into());
        }
        if !selected.contains(&t.number) {
            continue;
        }
        let path = directory.join(format!("{:02} - {}.{}", t.number, safe_name(&t.title), ext));
        if fs::symlink_metadata(&path).is_ok() {
            return Err(format!("Fichier déjà présent : {}", path.display()));
        }
        tracks.push(RipTrack {
            track: t.clone(),
            destination: path,
        });
    }
    if selected.is_empty() || tracks.len() != selected.len() {
        return Err("Sélection vide, répétée ou inconnue".into());
    }
    // A plan is only metadata: hardware_readable remains false until a
    // physical read adapter is implemented and explicitly verified.
    Ok(RipPlan {
        format,
        directory: directory.into(),
        tracks,
        disc: disc.clone(),
        hardware_readable: false,
    })
}
/// Simulator only. It reports a plan without touching any optical hardware,
/// media, or paths. A real backend must implement this trait separately.
pub trait DiscReader {
    fn read_toc(&self) -> Result<Disc, String>;
}
pub struct SimulatedDisc(pub Disc);
impl DiscReader for SimulatedDisc {
    fn read_toc(&self) -> Result<Disc, String> {
        Ok(self.0.clone())
    }
}

impl SimulatedDisc {
    /// Produce a bounded original silent PCM track in memory, to exercise
    /// downstream ripping/encoding interfaces without reading protected
    /// musical material or depending on any physical drive. This is raw CD
    /// audio format: signed 16-bit little-endian stereo at 44,100 Hz.
    pub fn read_silent_pcm(&self, number: u8) -> Result<Vec<u8>, String> {
        let t = self
            .0
            .tracks
            .iter()
            .find(|t| t.number == number)
            .ok_or("Piste simulée absente")?;
        if t.duration_seconds == 0 || t.duration_seconds > 30 {
            return Err(
                "Le simulateur accepte des pistes silencieuses synthétiques de 1–30 secondes"
                    .into(),
            );
        }
        Ok(vec![0; 44100 * 2 * 2 * t.duration_seconds as usize])
    }
}
