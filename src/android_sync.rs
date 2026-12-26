// SPDX-License-Identifier: AGPL-3.0-only
//! Ordinary mounted-folder sync for Android/Musicolet. The adapter owns one
//! dedicated subdirectory, never the destination Music folder itself.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::os::unix::ffi::OsStrExt;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub const DIRECTORY: &str = "Wapititune Sync";
const MANIFEST: &str = ".wapititune-manifest.json";
const MAX_MANIFEST: u64 = 64 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub source: PathBuf,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub tracks: Vec<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Selection {
    #[serde(default)]
    pub all_tracks: bool,
    #[serde(default)]
    pub tracks: BTreeSet<String>,
    #[serde(default)]
    pub excluded_tracks: BTreeSet<String>,
    #[serde(default)]
    pub playlists: BTreeSet<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Entry {
    digest: String,
    bytes: u64,
    id: String,
    kind: String,
}
type Entries = BTreeMap<String, Entry>;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Manifest {
    version: u32,
    owner: String,
    entries: Entries,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub operation: String,
    pub bytes: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Preview {
    pub token: String,
    pub destination: PathBuf,
    pub tracks: usize,
    pub playlists: usize,
    pub adds: usize,
    pub removes: usize,
    pub updates: usize,
    pub unchanged: usize,
    pub total_bytes: u64,
    pub changes: Vec<Change>,
}
#[derive(Debug)]
pub struct Plan {
    pub preview: Preview,
    old: Option<Manifest>,
    new: Manifest,
    inputs: BTreeMap<String, Input>,
}
#[derive(Debug)]
enum Input {
    File(PathBuf),
    Bytes(Vec<u8>),
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn hex(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data.as_ref()))
}
fn check(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err("Synchronisation annulée".into())
    } else {
        Ok(())
    }
}
fn safe_dir(path: &Path) -> Result<PathBuf> {
    let abs = path.canonicalize().map_err(err)?;
    if abs != path || !fs::symlink_metadata(&abs).map_err(err)?.is_dir() {
        return Err("Choisissez un dossier local réel (aucun lien symbolique)".into());
    }
    Ok(abs)
}
fn safe_file(path: &Path) -> Result<PathBuf> {
    let abs = path.canonicalize().map_err(err)?;
    if abs != path || !fs::symlink_metadata(path).map_err(err)?.is_file() {
        return Err(format!(
            "Fichier local régulier requis : {}",
            path.display()
        ));
    }
    Ok(abs)
}
fn digest_file(
    path: &Path,
    cancel: &AtomicBool,
    mut writer: Option<&mut File>,
) -> Result<(String, u64)> {
    safe_file(path)?;
    let mut f = File::open(path).map_err(err)?;
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        check(cancel)?;
        let n = f.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        bytes = bytes.checked_add(n as u64).ok_or("File too large")?;
        if let Some(w) = writer.as_mut() {
            w.write_all(&buf[..n]).map_err(err)?;
        }
    }
    Ok((format!("{:x}", hash.finalize()), bytes))
}
fn audio_extension(path: &Path) -> Result<String> {
    let ext = path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "mp3"
            | "m4a"
            | "aac"
            | "flac"
            | "ogg"
            | "opus"
            | "wav"
            | "aiff"
            | "aif"
            | "alac"
            | "wma"
            | "ape"
            | "mka"
            | "mp2"
            | "wv"
            | "dsf"
            | "dff"
    ) {
        return Err(format!("Format audio non pris en charge : {ext}"));
    }
    Ok(ext)
}
fn slug(title: &str) -> String {
    let s: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(72)
        .collect();
    if s.is_empty() { "Sans_nom".into() } else { s }
}
fn relative_name(prefix: &str, id: &str, title: &str, extension: &str) -> String {
    format!("{prefix}-{}-{}.{}", slug(title), &hex(id)[..20], extension)
}
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 140
        && (name.starts_with("track-") || name.starts_with("playlist-"))
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}
fn load_manifest(dir: &Path, cancel: &AtomicBool) -> Result<Option<Manifest>> {
    if !dir.exists() {
        if fs::symlink_metadata(dir).is_ok() {
            return Err("Destination est un lien".into());
        }
        return Ok(None);
    }
    safe_dir(dir)?;
    let manifest = dir.join(MANIFEST);
    safe_file(&manifest)?;
    if fs::metadata(&manifest).map_err(err)?.len() > MAX_MANIFEST {
        return Err("Manifest too large".into());
    }
    let m: Manifest = serde_json::from_reader(File::open(manifest).map_err(err)?).map_err(err)?;
    if m.version != 1 || m.owner != "Wapititune Android Folder" {
        return Err("Dossier non géré par Wapititune".into());
    }
    let mut seen = BTreeSet::new();
    for item in fs::read_dir(dir).map_err(err)? {
        check(cancel)?;
        let item = item.map_err(err)?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| "Nom inattendu")?;
        if name == MANIFEST {
            continue;
        }
        if !valid_name(&name) {
            return Err(format!("Fichier inattendu protégé : {name}"));
        }
        let entry = m
            .entries
            .get(&name)
            .ok_or_else(|| format!("Fichier non géré protégé : {name}"))?;
        let (digest, bytes) = digest_file(&item.path(), cancel, None)?;
        if digest != entry.digest || bytes != entry.bytes {
            return Err(format!("Fichier modifié hors Wapititune, protégé : {name}"));
        }
        seen.insert(name);
    }
    if seen.len() != m.entries.len() {
        return Err("Manifest incomplet; dossier conservé intact".into());
    }
    Ok(Some(m))
}
fn attach(
    other: &mut Entries,
    inputs: &mut BTreeMap<String, Input>,
    path: String,
    entry: Entry,
    input: Input,
) -> Result<()> {
    if other.insert(path.clone(), entry).is_some() {
        return Err("Collision de noms dans la sélection".into());
    }
    inputs.insert(path, input);
    Ok(())
}
pub fn plan(
    destination: &Path,
    tracks: &[Track],
    lists: &[Playlist],
    selection: &Selection,
    cancel: &AtomicBool,
) -> Result<Plan> {
    let dest = safe_dir(destination)?;
    // Do not even create a managed subfolder within an existing source
    // directory (including unselected tracks), nor choose a parent that
    // contains any referenced source music. This protects shared libraries.
    for t in tracks {
        if t.source.starts_with(&dest) || t.source.parent().is_some_and(|p| dest.starts_with(p)) {
            return Err("Le dossier cible chevauche les dossiers de la bibliothèque; choisissez un dossier distinct".into());
        }
    }
    let dir = dest.join(DIRECTORY);
    let old = load_manifest(&dir, cancel)?;
    let map: BTreeMap<_, _> = tracks.iter().map(|t| (t.id.clone(), t)).collect();
    let list_map: BTreeMap<_, _> = lists.iter().map(|p| (p.id.clone(), p)).collect();
    if map.len() != tracks.len() || list_map.len() != lists.len() {
        return Err("Identités répétées dans la bibliothèque".into());
    }
    let mut chosen = selection.tracks.clone();
    if selection.all_tracks {
        chosen.extend(map.keys().cloned());
    }
    for id in &selection.playlists {
        chosen.extend(
            list_map
                .get(id)
                .ok_or("Liste introuvable")?
                .tracks
                .iter()
                .cloned(),
        );
    }
    chosen.retain(|id| !selection.excluded_tracks.contains(id));
    let mut entries = Entries::new();
    let mut inputs = BTreeMap::new();
    let mut names = BTreeMap::new();
    for id in &chosen {
        check(cancel)?;
        let t = map
            .get(id)
            .ok_or_else(|| format!("Morceau introuvable : {id}"))?;
        let source = safe_file(&t.source)?;
        // Source must not live in the chosen destination: protects shared
        // collections (including Elisa) from an accidental recursive sync.
        if source.starts_with(&dest) {
            return Err("Le dossier cible contient un fichier source sélectionné; choisissez un autre dossier".into());
        }
        let ext = audio_extension(&source)?;
        let name = relative_name("track", &t.id, &t.title, &ext);
        let (digest, bytes) = digest_file(&source, cancel, None)?;
        attach(
            &mut entries,
            &mut inputs,
            name.clone(),
            Entry {
                digest,
                bytes,
                id: t.id.clone(),
                kind: "track".into(),
            },
            Input::File(source),
        )?;
        names.insert(id.clone(), name);
    }
    for id in &selection.playlists {
        check(cancel)?;
        let p = list_map[id];
        let mut body = String::from("#EXTM3U\n");
        for track in &p.tracks {
            if let Some(name) = names.get(track) {
                body.push_str(name);
                body.push('\n')
            }
        }
        let data = body.into_bytes();
        let name = relative_name("playlist", &p.id, &p.title, "m3u8");
        attach(
            &mut entries,
            &mut inputs,
            name,
            Entry {
                digest: hex(&data),
                bytes: data.len() as u64,
                id: p.id.clone(),
                kind: "playlist".into(),
            },
            Input::Bytes(data),
        )?;
    }
    let new = Manifest {
        version: 1,
        owner: "Wapititune Android Folder".into(),
        entries,
    };
    let empty = Entries::new();
    let previous = old.as_ref().map(|m| &m.entries).unwrap_or(&empty);
    let mut changes = vec![];
    let (mut adds, mut removes, mut updates, mut unchanged) = (0, 0, 0, 0);
    for (name, entry) in &new.entries {
        let op = match previous.get(name) {
            None => {
                adds += 1;
                "add"
            }
            Some(e) if e != entry => {
                updates += 1;
                "update"
            }
            Some(_) => {
                unchanged += 1;
                continue;
            }
        };
        changes.push(Change {
            path: name.clone(),
            operation: op.into(),
            bytes: entry.bytes,
        });
    }
    for (name, entry) in previous {
        if !new.entries.contains_key(name) {
            removes += 1;
            changes.push(Change {
                path: name.clone(),
                operation: "remove".into(),
                bytes: entry.bytes,
            });
        }
    }
    let total_bytes = new
        .entries
        .values()
        .try_fold(0u64, |a, e| a.checked_add(e.bytes))
        .ok_or("Size overflow")?;
    let token = hex(serde_json::to_vec(&(&dest, &old, &new)).map_err(err)?);
    let preview = Preview {
        token,
        destination: dest,
        tracks: names.len(),
        playlists: selection.playlists.len(),
        adds,
        removes,
        updates,
        unchanged,
        total_bytes,
        changes,
    };
    Ok(Plan {
        preview,
        old,
        new,
        inputs,
    })
}
fn rename_flag(from: &Path, to: &Path, flag: libc::c_uint) -> Result<()> {
    let from = std::ffi::CString::new(from.as_os_str().as_bytes()).map_err(err)?;
    let to = std::ffi::CString::new(to.as_os_str().as_bytes()).map_err(err)?;
    let result = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            flag,
        )
    };
    if result != 0 {
        return Err(format!(
            "Échange atomique non disponible, aucun remplacement : {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}
fn sync_dir(dir: &Path) -> Result<()> {
    File::open(dir).map_err(err)?.sync_all().map_err(err)
}
pub fn apply(plan: Plan, confirmed_token: &str, cancel: &AtomicBool) -> Result<Preview> {
    if confirmed_token != plan.preview.token {
        return Err("Confirmation explicite du plan requise".into());
    }
    check(cancel)?;
    let dest = safe_dir(&plan.preview.destination)?;
    let current = dest.join(DIRECTORY);
    if load_manifest(&current, cancel)? != plan.old {
        return Err("La cible a changé depuis l’aperçu; recommencez".into());
    }
    if plan.preview.changes.is_empty() && plan.old.is_some() {
        // Even a zero-change plan must not silently certify source files
        // which changed after the preview was approved.
        for (name, input) in &plan.inputs {
            check(cancel)?;
            if let Input::File(source) = input {
                let entry = &plan.new.entries[name];
                if digest_file(source, cancel, None)? != (entry.digest.clone(), entry.bytes) {
                    return Err("Le fichier source a changé depuis l’aperçu".into());
                }
            }
        }
        return Ok(plan.preview);
    }
    let stage = dest.join(format!(
        ".wapititune-stage-{}-{}",
        std::process::id(),
        &plan.preview.token[..16]
    ));
    fs::create_dir(&stage).map_err(err)?;
    let result = (|| {
        for (name, entry) in &plan.new.entries {
            check(cancel)?;
            let path = stage.join(name);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(err)?;
            let got = match &plan.inputs[name] {
                Input::File(source) => digest_file(source, cancel, Some(&mut file))?,
                Input::Bytes(data) => {
                    file.write_all(data).map_err(err)?;
                    (hex(data), data.len() as u64)
                }
            };
            if got != (entry.digest.clone(), entry.bytes) {
                return Err("Le fichier source a changé depuis l’aperçu".into());
            }
            file.sync_all().map_err(err)?;
        }
        let mut m = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(stage.join(MANIFEST))
            .map_err(err)?;
        serde_json::to_writer(&mut m, &plan.new).map_err(err)?;
        m.sync_all().map_err(err)?;
        sync_dir(&stage)?;
        check(cancel)?;
        if load_manifest(&current, cancel)? != plan.old {
            return Err("Cible modifiée pendant la copie; aucun remplacement".into());
        }
        if plan.old.is_some() {
            rename_flag(&stage, &current, libc::RENAME_EXCHANGE)?
        } else {
            rename_flag(&stage, &current, libc::RENAME_NOREPLACE)?
        }
        Ok(())
    })();
    if let Err(e) = result {
        // Only remove the stage created by this invocation. Never touch the
        // current managed destination or any neighboring file on failure.
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    // Once committed, the previous version can be removed ONLY after the
    // complete manifest validates. If cleanup fails keep it as recovery copy.
    if plan.old.is_some() && load_manifest(&stage, &AtomicBool::new(false)).ok() == Some(plan.old) {
        let _ = fs::remove_dir_all(&stage);
    }
    sync_dir(&dest).map_err(|e| {
        format!(
            "Synchronisation publiée; vérifiez le dossier, confirmation disque impossible : {e}"
        )
    })?;
    Ok(plan.preview)
}

/// Resolve the native catalogue through its portable metadata snapshot.
/// Track paths are decoded locally; no media is opened until selected.
pub fn catalogue_inputs(library: &serde_json::Value) -> Result<(Vec<Track>, Vec<Playlist>)> {
    let all = library["Tracks"]
        .as_object()
        .ok_or("Tracks dictionary required")?;
    let mut tracks = vec![];
    for t in all.values() {
        // Audio extensions alone cannot distinguish music from audiobooks
        // or podcasts. Use the same source classification as the Qt library.
        // Protected entries are never candidates for file synchronization.
        if crate::media_categories::category(t).0!="music"||crate::media_categories::protected(t){continue}
        let Some(id) = t["Track ID"].as_u64() else {
            continue;
        };
        let Some(location) = t["Location"].as_str() else {
            continue;
        };
        let Ok(source) = crate::catalog::decode_local_file_uri(location) else {
            continue;
        };
        if audio_extension(&source).is_err() {
            continue;
        }
        tracks.push(Track {
            id: id.to_string(),
            title: t["Name"].as_str().unwrap_or("Sans titre").into(),
            artist: t["Artist"].as_str().unwrap_or("").into(),
            source,
        });
    }
    let mut playlists = vec![];
    for (ordinal, p) in library["Playlists"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        if p["Folder"] == true
            || p["Master"] == true
            || p["Distinguished Kind"].as_u64().is_some_and(|n| n > 0)
            || p["RockDock ITL System Candidate"] == true
            || p["Visible"] == false
        {
            continue;
        }
        let Some(items) = p["Playlist Items"].as_array() else {
            continue;
        };
        let id = p["Playlist Persistent ID"]
            .as_str()
            .filter(|x| !x.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("ordinal-{ordinal}"));
        playlists.push(Playlist {
            id,
            title: p["Name"].as_str().unwrap_or("Sans nom").into(),
            tracks: items
                .iter()
                .filter_map(|i| i["Track ID"].as_u64().map(|id| id.to_string()))
                .collect(),
        });
    }
    Ok((tracks, playlists))
}
