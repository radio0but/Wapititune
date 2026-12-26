// SPDX-License-Identifier: AGPL-3.0-only
//! Ordinary mounted-folder sync for Android/Musicolet. The adapter owns one
//! dedicated subdirectory, never the destination Music folder itself.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::os::unix::{
    ffi::OsStrExt,
    fs::{MetadataExt, OpenOptionsExt},
    io::{AsRawFd, FromRawFd},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

/// A lexical candidate only. This never asks a KIO worker, mount service,
/// filesystem, or device to resolve a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestinationReference {
    RawPath(PathBuf),
    LocalFileUrl(PathBuf),
}
const LOCAL_DESTINATION_HELP: &str = "Choisissez un dossier local de l’ordinateur ou un vrai dossier Linux monté.";
pub fn destination_reference(value: &str) -> Result<DestinationReference> {
    if value.is_empty() || value.chars().any(|c| c.is_ascii_control()) {
        return Err(LOCAL_DESTINATION_HELP.into());
    }
    if value.starts_with('/') {
        if value.starts_with("//") {
            return Err("Adresse réseau ambiguë. Un dossier Linux local ou monté sous un chemin absolu unique est requis.".into());
        }
        return Ok(DestinationReference::RawPath(PathBuf::from(value)));
    }
    let Some((scheme,rest))=value.split_once(':') else {return Err(LOCAL_DESTINATION_HELP.into())};
    if scheme.eq_ignore_ascii_case("mtp") {
        return Err("Une adresse Dolphin mtp:/ n’est pas un dossier Linux monté. Conservez votre sélection, choisissez « Exporter localement (MTP / FAT / exFAT) », puis copiez le dossier complet avec Dolphin et importez les M3U8 dans Musicolet.".into());
    }
    if !scheme.eq_ignore_ascii_case("file") {
        return Err("Cette adresse de protocole KDE ou distante n’est pas un dossier Linux local. Choisissez l’export local sans accéder à l’appareil.".into());
    }
    // Localhost is explicitly local; never let a nonlocal authority
    // become a POSIX-looking UNC path. Decode the local URL once, with
    // strict UTF-8 instead of QUrl's undefined non-UTF-8 conversion.
    let pathname=if let Some(tail)=rest.strip_prefix("//"){
        let Some((authority,path))=tail.split_once('/') else{return Err(LOCAL_DESTINATION_HELP.into())};
        if !authority.is_empty()&&!authority.eq_ignore_ascii_case("localhost"){
            return Err("Une URI file:// distante n’est pas un dossier Linux local. Choisissez un vrai chemin monté ou faites un export local.".into());
        }
        format!("/{path}")
    }else{rest.to_string()};
    if !pathname.starts_with('/')||pathname.starts_with("//")||pathname.contains(['?','#']) {
        return Err("URI de dossier local invalide ou ambiguë.".into());
    }
    // Never silently repair malformed %-escapes. Literal % remains
    // valid in raw POSIX paths. The URI's decoded path is UTF-8.
    let raw=pathname.as_bytes();
    let mut decoded=Vec::with_capacity(raw.len());
    let mut i=0;
    while i<raw.len(){
        if raw[i]==b'%'{
            if i+2>=raw.len()||!raw[i+1].is_ascii_hexdigit()||!raw[i+2].is_ascii_hexdigit(){
                return Err("Échappement invalide dans l’URI du dossier local.".into());
            }
            let byte=u8::from_str_radix(&pathname[i+1..i+3],16).map_err(|_|"Échappement invalide dans l’URI du dossier local.")?;
            if byte==b'/'||byte.is_ascii_control(){
                return Err("Séparateur ou caractère de contrôle encodé dans l’URI du dossier local.".into());
            }
            decoded.push(byte);
            i+=3;
        }else{decoded.push(raw[i]);i+=1;}
    }
    let decoded=String::from_utf8(decoded).map_err(|_|"URI de dossier local non UTF-8.")?;
    Ok(DestinationReference::LocalFileUrl(decoded_destination_path(&decoded)?))
}
/// Recheck the actual decoded local path without accessing it. In particular,
/// encoded double-slash or NUL cannot become a remote-looking path.
pub fn decoded_destination_path(value: &str) -> Result<PathBuf> {
    if !value.starts_with('/')||value.starts_with("//")||
        value.chars().any(|c|c.is_ascii_control()||c=='\u{fffd}'){
        return Err("Le chemin Linux décodé est invalide ou ambigu.".into());
    }
    Ok(PathBuf::from(value))
}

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
fn file_identity(m: &fs::Metadata) -> (u64, u64) {
    (m.dev(), m.ino())
}
type FileSnapshot = (u64, u64, u64, i64, i64, i64, i64);
fn file_snapshot(m: &fs::Metadata) -> FileSnapshot {
    (
        m.dev(),
        m.ino(),
        m.len(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
    )
}
fn regular_snapshot(path: &Path) -> Result<fs::Metadata> {
    safe_file(path)?;
    let m = fs::symlink_metadata(path).map_err(err)?;
    if !m.is_file() {
        return Err("Fichier local régulier requis".into());
    }
    Ok(m)
}
/// Verify the pathname before and after opening. O_NOFOLLOW prevents a
/// final-component symlink substitution, O_NONBLOCK prevents a substituted
/// FIFO from waiting for a writer. We never read an unverified descriptor.
fn open_verified_after(path: &Path, before: &fs::Metadata) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
        .map_err(err)?;
    let opened = file.metadata().map_err(err)?;
    let current = regular_snapshot(path)?;
    if !opened.is_file()
        || file_snapshot(before) != file_snapshot(&opened)
        || file_snapshot(&current) != file_snapshot(&opened)
    {
        return Err("Le fichier a changé entre la vérification et l’ouverture".into());
    }
    Ok(file)
}
fn verified_regular_file(path: &Path) -> Result<(File, fs::Metadata)> {
    let before = regular_snapshot(path)?;
    let file = open_verified_after(path, &before)?;
    Ok((file, before))
}
fn verify_file_still_current(path: &Path, file: &File, before: &fs::Metadata) -> Result<()> {
    let opened = file.metadata().map_err(err)?;
    let current = regular_snapshot(path)?;
    if !opened.is_file()
        || file_snapshot(before) != file_snapshot(&opened)
        || file_snapshot(&current) != file_snapshot(&opened)
    {
        return Err("Le fichier a changé pendant la lecture".into());
    }
    Ok(())
}
fn digest_reader(
    reader: &mut dyn Read,
    cancel: &AtomicBool,
    mut writer: Option<&mut File>,
) -> Result<(String, u64)> {
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        check(cancel)?;
        let n = reader.read(&mut buf).map_err(err)?;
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
fn digest_file(
    path: &Path,
    cancel: &AtomicBool,
    writer: Option<&mut File>,
) -> Result<(String, u64)> {
    check(cancel)?;
    let (mut file, before) = verified_regular_file(path)?;
    let result = digest_reader(&mut file, cancel, writer)?;
    verify_file_still_current(path, &file, &before)?;
    if result.1 != before.len() {
        return Err("Taille modifiée pendant la lecture".into());
    }
    Ok(result)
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
    let (mut file, before) = verified_regular_file(&manifest)?;
    if before.len() > MAX_MANIFEST {
        return Err("Manifest too large".into());
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut bytes)
        .map_err(err)?;
    verify_file_still_current(&manifest, &file, &before)?;
    if bytes.len() as u64 != before.len() || bytes.len() as u64 > MAX_MANIFEST {
        return Err("Manifest changed or too large".into());
    }
    let m: Manifest = serde_json::from_slice(&bytes).map_err(err)?;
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
fn prevent_source_overlap(dest: &Path, tracks: &[Track]) -> Result<()> {
    // Do not even create a managed subfolder within an existing source
    // directory (including unselected tracks), nor choose a parent that
    // contains any referenced source music. This protects shared libraries.
    for t in tracks {
        if t.source.starts_with(dest) || t.source.parent().is_some_and(|p| dest.starts_with(p)) {
            return Err("Le dossier cible chevauche les dossiers de la bibliothèque; choisissez un dossier distinct".into());
        }
    }
    Ok(())
}
fn selected_entries(
    dest: &Path,
    tracks: &[Track],
    lists: &[Playlist],
    selection: &Selection,
    owner: &str,
    cancel: &AtomicBool,
) -> Result<(Manifest, BTreeMap<String, Input>, usize)> {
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
        if source.starts_with(dest) {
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
        owner: owner.into(),
        entries,
    };
    Ok((new, inputs, names.len()))
}
pub fn plan(
    destination: &Path,
    tracks: &[Track],
    lists: &[Playlist],
    selection: &Selection,
    cancel: &AtomicBool,
) -> Result<Plan> {
    let dest = safe_dir(destination)?;
    prevent_source_overlap(&dest, tracks)?;
    let dir = dest.join(DIRECTORY);
    let old = load_manifest(&dir, cancel)?;
    let (new, inputs, track_count) = selected_entries(
        &dest,
        tracks,
        lists,
        selection,
        "Wapititune Android Folder",
        cancel,
    )?;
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
        tracks: track_count,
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
        let publication = if plan.old.is_some() {
            rename_flag(&stage, &current, libc::RENAME_EXCHANGE)
        } else {
            rename_flag(&stage, &current, libc::RENAME_NOREPLACE)
        };
        publication
            .map_err(|e| format!("{e}. Utilisez l’export vers un dossier local si nécessaire"))?;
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

// Portable export intentionally does not read/adopt/replace a managed
// Wapititune Sync directory, and its manifest is not a managed manifest.
const EXPORT_MANIFEST: &str = "WAPITITUNE-EXPORT.json";
const EXPORT_SUMS: &str = "SHA256SUMS";
const EXPORT_PREFIX: &str = "Wapititune Export - ";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFilesystem {
    LocalCandidate,
    PortableOrRemote,
    Unknown,
}
/// A conservative hint, not proof that rename flags work. An actual local
/// no-clobber publication must still succeed; all unknown filesystems refuse.
pub fn classify_export_filesystem(magic: u64) -> ExportFilesystem {
    match magic {
        // Linux magic.h: ext2/3/4, XFS, Btrfs, tmpfs, overlayfs, F2FS,
        // ReiserFS. ZFS is a known local candidate too.
        0xef53 | 0x58465342 | 0x9123683e | 0x01021994 | 0x794c7630 | 0xf2f52010 | 0x52654973
        | 0x2fc12fc1 => ExportFilesystem::LocalCandidate,
        // FAT, exFAT, FUSE (including KIO/GVFS-style mounts), NFS, CIFS,
        // SMB2: not a local staging destination for this mode.
        0x4d44 | 0x2011bab0 | 0x65735546 | 0x6969 | 0xff534d42 | 0xfe534d42 => {
            ExportFilesystem::PortableOrRemote
        }
        _ => ExportFilesystem::Unknown,
    }
}
fn portable_dir(path: &Path) -> Result<(PathBuf, (u64, u64))> {
    use std::os::unix::{fs::MetadataExt, io::AsRawFd};
    let dest = safe_dir(path)?;
    if dest.components().any(|c| {
        let name = c.as_os_str().to_string_lossy().to_ascii_lowercase();
        name == DIRECTORY.to_ascii_lowercase()
            || name.starts_with(&EXPORT_PREFIX.to_ascii_lowercase())
            || name.starts_with(".wapititune-stage-")
            || name.starts_with(".wapititune-export-stage-")
    }) {
        return Err(
            "Choisissez un dossier distinct des synchronisations et des exports Wapititune".into(),
        );
    }
    let file = File::open(&dest).map_err(err)?;
    let meta = file.metadata().map_err(err)?;
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // Read-only filesystem type query of the already selected directory.
    if unsafe { libc::fstatfs(file.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
        return Err(err(std::io::Error::last_os_error()));
    }
    let stat = unsafe { stat.assume_init() };
    if classify_export_filesystem(stat.f_type as u32 as u64) != ExportFilesystem::LocalCandidate {
        return Err("L’export portable doit être créé sur un dossier local de l’ordinateur (par exemple Téléchargements, distinct de vos sources), pas directement sur MTP/FUSE, FAT/exFAT ou un volume réseau".into());
    }
    Ok((dest, (meta.dev(), meta.ino())))
}
fn export_absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(format!(
            "Un export de ce nom existe déjà : {}. Choisissez un autre dossier; aucun remplacement.",
            path.display()
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(err(e)),
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortablePreview {
    pub preview: Preview,
    pub export_directory: PathBuf,
    pub checksum_file: String,
    pub manifest_file: String,
    pub fat32_oversized_files: usize,
}
#[derive(Debug)]
pub struct PortablePlan {
    report: PortablePreview,
    identity: (u64, u64),
    manifest: Manifest,
    inputs: BTreeMap<String, Input>,
}
impl PortablePlan {
    pub fn preview(&self) -> &PortablePreview {
        &self.report
    }
}
/// Create a read-only selection preview for a new, immutable local export.
/// No old destination manifest, USB device, or KIO path is consulted.
pub fn plan_portable(
    destination: &Path,
    tracks: &[Track],
    lists: &[Playlist],
    selection: &Selection,
    cancel: &AtomicBool,
) -> Result<PortablePlan> {
    let (dest, identity) = portable_dir(destination)?;
    prevent_source_overlap(&dest, tracks)?;
    let (manifest, inputs, track_count) = selected_entries(
        &dest,
        tracks,
        lists,
        selection,
        "Wapititune Portable Export",
        cancel,
    )?;
    if manifest.entries.is_empty() {
        return Err("Sélection vide : aucun fichier à exporter".into());
    }
    let folded = manifest
        .entries
        .keys()
        .map(|n| n.to_ascii_lowercase())
        .collect::<BTreeSet<_>>();
    if folded.len() != manifest.entries.len() {
        return Err("Des noms d’export se confondent sur un volume insensible à la casse".into());
    }
    let fat32_oversized_files = manifest
        .entries
        .values()
        .filter(|e| e.bytes > u32::MAX as u64)
        .count();
    let total_bytes = manifest
        .entries
        .values()
        .try_fold(0u64, |a, e| a.checked_add(e.bytes))
        .ok_or("Size overflow")?;
    let token =
        hex(serde_json::to_vec(&("portable-export-v1", &dest, identity, &manifest)).map_err(err)?);
    let export_directory = dest.join(format!("{EXPORT_PREFIX}{}", &token[..16]));
    export_absent(&export_directory)?;
    let changes = manifest
        .entries
        .iter()
        .map(|(path, e)| Change {
            path: path.clone(),
            operation: "add".into(),
            bytes: e.bytes,
        })
        .collect::<Vec<_>>();
    let preview = Preview {
        token,
        destination: dest,
        tracks: track_count,
        playlists: selection.playlists.len(),
        adds: changes.len(),
        removes: 0,
        updates: 0,
        unchanged: 0,
        total_bytes,
        changes,
    };
    Ok(PortablePlan {
        report: PortablePreview {
            preview,
            export_directory,
            checksum_file: EXPORT_SUMS.into(),
            manifest_file: EXPORT_MANIFEST.into(),
            fat32_oversized_files,
        },
        identity,
        manifest,
        inputs,
    })
}
type CreatedFiles = BTreeMap<String, (u64, u64)>;
fn open_pinned_stage(path: &Path, identity: (u64, u64)) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
        .map_err(err)?;
    let m = file.metadata().map_err(err)?;
    if !m.is_dir()
        || file_identity(&m) != identity
        || path.canonicalize().ok().as_deref() != Some(path)
    {
        return Err("Dossier temporaire remplacé".into());
    }
    Ok(file)
}
fn stage_name(name: &str) -> Result<std::ffi::CString> {
    if !(valid_name(name) || name == EXPORT_MANIFEST || name == EXPORT_SUMS) {
        return Err("Nom temporaire non autorisé".into());
    }
    std::ffi::CString::new(name).map_err(err)
}
fn stage_file_stat(dir: &File, name: &str) -> Result<libc::stat> {
    let name = stage_name(name)?;
    let mut st = std::mem::MaybeUninit::<libc::stat>::uninit();
    if unsafe {
        libc::fstatat(
            dir.as_raw_fd(),
            name.as_ptr(),
            st.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        return Err(err(std::io::Error::last_os_error()));
    }
    let st = unsafe { st.assume_init() };
    if st.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err("Entrée temporaire non régulière".into());
    }
    Ok(st)
}
fn stage_file_identity(dir: &File, name: &str) -> Result<(u64, u64)> {
    let st = stage_file_stat(dir, name)?;
    Ok((st.st_dev as u64, st.st_ino as u64))
}
fn stage_file_snapshot(dir: &File, name: &str) -> Result<FileSnapshot> {
    let st = stage_file_stat(dir, name)?;
    Ok((
        st.st_dev as u64,
        st.st_ino as u64,
        st.st_size as u64,
        st.st_mtime as i64,
        st.st_mtime_nsec as i64,
        st.st_ctime as i64,
        st.st_ctime_nsec as i64,
    ))
}
fn stage_verified(dir: &File, verified: &BTreeMap<String, FileSnapshot>) -> Result<()> {
    for (name, expected) in verified {
        if stage_file_snapshot(dir, name)? != *expected {
            return Err("Fichier temporaire modifié depuis sa vérification".into());
        }
    }
    Ok(())
}
fn create_stage_file(dir: &File, name: &str, created: &mut CreatedFiles) -> Result<File> {
    let c = stage_name(name)?;
    // Pinned directory and exclusive creation: do not follow symlinks or
    // create a file under an attacker-replaced parent path.
    let fd = unsafe {
        libc::openat(
            dir.as_raw_fd(),
            c.as_ptr(),
            libc::O_RDWR
                | libc::O_CREAT
                | libc::O_EXCL
                | libc::O_NOFOLLOW
                | libc::O_NONBLOCK
                | libc::O_CLOEXEC,
            0o600 as libc::mode_t,
        )
    };
    if fd < 0 {
        return Err(err(std::io::Error::last_os_error()));
    }
    let file = unsafe { File::from_raw_fd(fd) };
    let m = file.metadata().map_err(err)?;
    if !m.is_file() {
        return Err("Fichier temporaire non régulier".into());
    }
    if created.insert(name.into(), file_identity(&m)).is_some() {
        return Err("Nom temporaire dupliqué".into());
    }
    Ok(file)
}
fn verify_stage_bytes(
    file: &mut File,
    expected: (String, u64),
    cancel: &AtomicBool,
) -> Result<FileSnapshot> {
    file.sync_all().map_err(err)?;
    let before = file_snapshot(&file.metadata().map_err(err)?);
    file.seek(SeekFrom::Start(0)).map_err(err)?;
    // Actual readback from the same regular descriptor we created; never
    // reopen a potentially substituted temporary pathname.
    if digest_reader(file, cancel, None)? != expected {
        return Err("Les octets temporaires n’ont pas été vérifiés".into());
    }
    let after = file_snapshot(&file.metadata().map_err(err)?);
    if before != after {
        return Err("Fichier temporaire modifié pendant la vérification".into());
    }
    Ok(after)
}
fn create_verified_file(
    dir: &File,
    name: &str,
    data: &[u8],
    created: &mut CreatedFiles,
    cancel: &AtomicBool,
) -> Result<FileSnapshot> {
    let mut file = create_stage_file(dir, name, created)?;
    file.write_all(data).map_err(err)?;
    verify_stage_bytes(&mut file, (hex(data), data.len() as u64), cancel)
}
fn stage_matches(
    stage: &Path,
    dir: &File,
    identity: (u64, u64),
    created: &CreatedFiles,
) -> Result<()> {
    let meta = fs::symlink_metadata(stage).map_err(err)?;
    if !meta.is_dir()
        || file_identity(&meta) != identity
        || file_identity(&dir.metadata().map_err(err)?) != identity
        || stage.canonicalize().ok().as_deref() != Some(stage)
    {
        return Err("Dossier temporaire remplacé".into());
    }
    let actual = fs::read_dir(stage)
        .map_err(err)?
        .map(|e| {
            e.map_err(err).and_then(|e| {
                e.file_name()
                    .into_string()
                    .map_err(|_| "Nom temporaire inattendu".into())
            })
        })
        .collect::<Result<BTreeSet<_>>>()?;
    let expected = created.keys().cloned().collect::<BTreeSet<_>>();
    if actual != expected {
        return Err("Contenu temporaire inattendu".into());
    }
    for (name, expected) in created {
        if stage_file_identity(dir, name)? != *expected {
            return Err("Fichier temporaire remplacé".into());
        }
    }
    Ok(())
}
/// Do not recursively traverse or delete a staging tree. First require the
/// exact created names/inodes; if anything unexpected is present, leave the
/// whole stage for recovery. Then unlink only those regular known entries
/// through the pinned directory handle, rechecking each identity.
fn cleanup_portable_stage(
    stage: &Path,
    dir: &File,
    identity: (u64, u64),
    created: &CreatedFiles,
) -> bool {
    if stage_matches(stage, dir, identity, created).is_err() {
        return false;
    }
    for (name, expected) in created {
        if stage_file_identity(dir, name).ok() != Some(*expected) {
            return false;
        }
        let Ok(c) = stage_name(name) else {
            return false;
        };
        if unsafe { libc::unlinkat(dir.as_raw_fd(), c.as_ptr(), 0) } != 0 {
            return false;
        }
    }
    let Ok(meta) = fs::symlink_metadata(stage) else {
        return false;
    };
    if !meta.is_dir()
        || file_identity(&meta) != identity
        || stage.canonicalize().ok().as_deref() != Some(stage)
    {
        return false;
    }
    // remove_dir can only remove an empty directory; unexpected inserted
    // files/directories will make it fail, never be traversed or erased.
    fs::remove_dir(stage).is_ok()
}
/// Only a fresh local export directory can ever be published by this
/// fallback. No auto-merge, replacement, deletion or direct device transfer.
pub fn apply_portable(
    plan: PortablePlan,
    confirmed_token: &str,
    cancel: &AtomicBool,
) -> Result<PortablePreview> {
    use std::os::unix::fs::DirBuilderExt;
    if confirmed_token != plan.report.preview.token {
        return Err("Confirmation explicite de l’export requise".into());
    }
    check(cancel)?;
    let (dest, identity) = portable_dir(&plan.report.preview.destination)?;
    if identity != plan.identity {
        return Err("Dossier local changé depuis l’aperçu".into());
    }
    export_absent(&plan.report.export_directory)?;
    let stage = dest.join(format!(
        ".wapititune-export-stage-{}-{}",
        std::process::id(),
        &plan.report.preview.token[..16]
    ));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&stage)
        .map_err(err)?;
    let stage_meta = fs::symlink_metadata(&stage).map_err(err)?;
    let stage_identity = file_identity(&stage_meta);
    let stage_fd = open_pinned_stage(&stage, stage_identity)?;
    let mut created = CreatedFiles::new();
    let stage_unchanged = || {
        fs::symlink_metadata(&stage)
            .is_ok_and(|m| m.is_dir() && (m.dev(), m.ino()) == stage_identity)
            && stage.canonicalize().ok().as_ref() == Some(&stage)
    };
    let result = (|| {
        let mut expected_names = BTreeSet::new();
        let mut checksums = String::new();
        let mut verified = BTreeMap::new();
        for (name, entry) in &plan.manifest.entries {
            check(cancel)?;
            if !stage_unchanged() {
                return Err("Dossier temporaire remplacé pendant l’export".into());
            }
            if !valid_name(name) {
                return Err("Nom d’export relatif invalide".into());
            }
            let mut f = create_stage_file(&stage_fd, name, &mut created)?;
            let got = match &plan.inputs[name] {
                Input::File(source) => digest_file(source, cancel, Some(&mut f))?,
                Input::Bytes(data) => {
                    f.write_all(data).map_err(err)?;
                    (hex(data), data.len() as u64)
                }
            };
            if got != (entry.digest.clone(), entry.bytes) {
                return Err("Fichier source changé depuis l’aperçu".into());
            }
            verified.insert(name.clone(), verify_stage_bytes(&mut f, got, cancel)?);
            checksums.push_str(&format!("{}  {}\n", entry.digest, name));
            expected_names.insert(name.clone());
        }
        let manifest = serde_json::to_vec_pretty(&plan.manifest).map_err(err)?;
        if manifest.len() as u64 > MAX_MANIFEST {
            return Err("Manifest d’export trop grand".into());
        }
        verified.insert(
            EXPORT_MANIFEST.into(),
            create_verified_file(&stage_fd, EXPORT_MANIFEST, &manifest, &mut created, cancel)?,
        );
        checksums.push_str(&format!("{}  {}\n", hex(&manifest), EXPORT_MANIFEST));
        expected_names.insert(EXPORT_MANIFEST.into());
        verified.insert(
            EXPORT_SUMS.into(),
            create_verified_file(
                &stage_fd,
                EXPORT_SUMS,
                checksums.as_bytes(),
                &mut created,
                cancel,
            )?,
        );
        expected_names.insert(EXPORT_SUMS.into());
        if created.keys().cloned().collect::<BTreeSet<_>>() != expected_names {
            return Err("Fichiers prévus manquants".into());
        }
        stage_matches(&stage, &stage_fd, stage_identity, &created)?;
        if verified.keys().cloned().collect::<BTreeSet<_>>() != expected_names {
            return Err("Fichiers non vérifiés".into());
        }
        stage_verified(&stage_fd, &verified)?;
        stage_fd.sync_all().map_err(err)?;
        check(cancel)?;
        if portable_dir(&dest)?.1 != plan.identity {
            return Err("Dossier local changé pendant la copie".into());
        }
        // Atomic no-clobber only. Never fall back to rename() or per-file
        // moves when the underlying filesystem refuses RENAME_NOREPLACE.
        stage_matches(&stage, &stage_fd, stage_identity, &created)?;
        stage_verified(&stage_fd, &verified)?;
        rename_flag(
            &stage,
            &plan.report.export_directory,
            libc::RENAME_NOREPLACE,
        )
        .map_err(|e| {
            format!("Publication locale refusée; choisissez un autre dossier local : {e}")
        })?;
        Ok(())
    })();
    if let Err(e) = result {
        // No recursive cleanup. Retain unknown or replaced entries, and
        // leave the stage for recovery if its identity cannot be certified.
        if portable_dir(&dest).is_ok_and(|(_, id)| id == plan.identity)
            && stage_unchanged()
            && cleanup_portable_stage(&stage, &stage_fd, stage_identity, &created)
        {
            return Err(e);
        }
        return Err(format!(
            "{e}. Dossier temporaire conservé pour récupération : {}",
            stage.display()
        ));
    }
    sync_dir(&dest).map_err(|e| {
        format!(
            "Export publié dans {}, confirmation disque impossible : {e}",
            plan.report.export_directory.display()
        )
    })?;
    Ok(plan.report)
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
        if crate::media_categories::category(t).0 != "music"
            || crate::media_categories::protected(t)
        {
            continue;
        }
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

#[cfg(test)]
mod hardened_stage_tests {
    use super::*;
    use std::sync::atomic::AtomicU64;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "wapititune-hardening-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path.canonicalize().unwrap())
        }
        fn stage(&self) -> (PathBuf, File, (u64, u64)) {
            let stage = self.0.join("stage");
            fs::create_dir(&stage).unwrap();
            let identity = file_identity(&fs::symlink_metadata(&stage).unwrap());
            let fd = open_pinned_stage(&stage, identity).unwrap();
            (stage, fd, identity)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn substituted_symlink_fifo_and_regular_inode_never_read() {
        let temp = Temp::new();
        let source = temp.0.join("source.mp3");
        let outside = temp.0.join("private-test-sentinel");
        fs::write(&source, b"original synthetic").unwrap();
        fs::write(&outside, b"protected test bytes").unwrap();
        let before = regular_snapshot(&source).unwrap();
        fs::rename(&source, temp.0.join("old")).unwrap();
        std::os::unix::fs::symlink(&outside, &source).unwrap();
        assert!(open_verified_after(&source, &before).is_err());
        assert!(digest_file(&source, &AtomicBool::new(false), None).is_err());
        fs::remove_file(&source).unwrap();
        // No writer opens this FIFO: a plain blocking open would hang.
        let fifo = std::ffi::CString::new(source.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        assert!(open_verified_after(&source, &before).is_err());
        fs::remove_file(&source).unwrap();
        fs::write(&source, b"original synthetic").unwrap();
        assert!(open_verified_after(&source, &before).is_err());
        assert_eq!(fs::read(&outside).unwrap(), b"protected test bytes");
    }
    #[test]
    fn source_path_changed_after_fd_open_invalidates_snapshot() {
        let t = Temp::new();
        let p = t.0.join("source");
        fs::write(&p, b"one").unwrap();
        let (f, before) = verified_regular_file(&p).unwrap();
        fs::write(&p, b"longer changed source").unwrap();
        assert!(verify_file_still_current(&p, &f, &before).is_err());
    }
    #[test]
    fn exact_created_entries_only_are_cleaned() {
        let t = Temp::new();
        let (stage, fd, identity) = t.stage();
        let mut created = CreatedFiles::new();
        let mut f = create_stage_file(&fd, "track-a.mp3", &mut created).unwrap();
        f.write_all(b"synthetic").unwrap();
        drop(f);
        assert!(cleanup_portable_stage(&stage, &fd, identity, &created));
        assert!(!stage.exists());
    }
    #[test]
    fn unknown_and_replaced_entries_are_retained_for_recovery() {
        let t = Temp::new();
        let (stage, fd, identity) = t.stage();
        let mut created = CreatedFiles::new();
        let mut f = create_stage_file(&fd, "track-a.mp3", &mut created).unwrap();
        f.write_all(b"synthetic").unwrap();
        drop(f);
        let outside = t.0.join("outside");
        fs::write(&outside, b"precious").unwrap();
        fs::create_dir(stage.join("injected-directory")).unwrap();
        fs::write(stage.join("injected-directory/nested"), b"keep nested").unwrap();
        std::os::unix::fs::symlink(&outside, stage.join("injected-link")).unwrap();
        assert!(!cleanup_portable_stage(&stage, &fd, identity, &created));
        assert_eq!(
            fs::read(stage.join("injected-directory/nested")).unwrap(),
            b"keep nested"
        );
        assert_eq!(fs::read(outside).unwrap(), b"precious");
        assert!(stage.join("track-a.mp3").exists());
        fs::remove_file(stage.join("injected-link")).unwrap();
        fs::remove_file(stage.join("injected-directory/nested")).unwrap();
        fs::remove_dir(stage.join("injected-directory")).unwrap();
        // Same expected filename but different inode; no unknown names
        // remain and yet cleanup must still refuse the replacement.
        fs::rename(stage.join("track-a.mp3"), t.0.join("original-stage-file")).unwrap();
        fs::write(stage.join("track-a.mp3"), b"replacement to protect").unwrap();
        assert!(!cleanup_portable_stage(&stage, &fd, identity, &created));
        assert_eq!(
            fs::read(stage.join("track-a.mp3")).unwrap(),
            b"replacement to protect"
        );
    }
    #[test]
    fn in_place_post_verification_tampering_blocks_publication() {
        let t = Temp::new();
        let (stage, fd, identity) = t.stage();
        let mut created = CreatedFiles::new();
        let mut file = create_stage_file(&fd, "track-a.mp3", &mut created).unwrap();
        file.write_all(b"silent").unwrap();
        let snapshot =
            verify_stage_bytes(&mut file, (hex(b"silent"), 6), &AtomicBool::new(false)).unwrap();
        let verified = [("track-a.mp3".into(), snapshot)].into();
        assert!(stage_verified(&fd, &verified).is_ok());
        fs::write(stage.join("track-a.mp3"), b"tampered").unwrap();
        // Identity alone still matches; the verified snapshot must not.
        assert!(stage_matches(&stage, &fd, identity, &created).is_ok());
        assert!(stage_verified(&fd, &verified).is_err());
    }
}
