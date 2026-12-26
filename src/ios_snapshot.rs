// SPDX-License-Identifier: AGPL-3.0-only
//! Experimental inspection of an explicitly supplied *copied* Music SQLite
//! database and matching WAL. No connection to a device, no writes to inputs
//! and no assertion of independently verified host identity. Field names from
//! published Rustunes observations (DEVICE_SYNC.md). Synthetic tests only.
use crate::catalog::Db;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
const MAX: u64 = 512 * 1024 * 1024;
const VERSIONS: [u32; 3] = [2350000, 2400060, 2410000];
struct Stage(PathBuf);
impl Stage {
    fn new() -> Result<Self, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        loop {
            let d = std::env::temp_dir().join(format!(
                "rockdock-ios-readonly-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            match fs::DirBuilder::new().mode(0o700).create(&d) {
                Ok(()) => return Ok(Self(d)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn regular(path: &Path) -> Result<File, String> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| e.to_string())?;
    let m = f.metadata().map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > MAX {
        return Err("Snapshot must be regular and <=512 MiB".into());
    }
    Ok(f)
}
fn file_identity(m: &fs::Metadata) -> (u64, u64, u64, i64, i64) {
    (m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec())
}
fn copy_hash(path: &Path, dest: Option<&Path>) -> Result<(String, u64), String> {
    let mut f = regular(path)?;
    let before = f.metadata().map_err(|e| e.to_string())?;
    let mut out = match dest {
        Some(p) => Some(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(p)
                .map_err(|e| e.to_string())?,
        ),
        None => None,
    };
    let mut hash = Sha256::new();
    let mut buf = [0; 65536];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > MAX {
            return Err("Snapshot size limit exceeded".into());
        }
        hash.update(&buf[..n]);
        if let Some(ref mut out) = out {
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
    }
    if let Some(out) = out {
        out.sync_all().map_err(|e| e.to_string())?;
    }
    let after = f.metadata().map_err(|e| e.to_string())?;
    let current = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if file_identity(&before) != file_identity(&after)
        || file_identity(&before) != file_identity(&current)
        || size != before.len()
    {
        return Err("Snapshot changed during capture".into());
    }
    Ok((format!("{:x}", hash.finalize()), size))
}
fn be32(data: &[u8]) -> u32 {
    u32::from_be_bytes(data.try_into().unwrap())
}
fn checksum(data: &[u8], big: bool, mut s: (u32, u32)) -> (u32, u32) {
    for pair in data.chunks_exact(8) {
        let word = |x: &[u8]| {
            if big {
                be32(x)
            } else {
                u32::from_le_bytes(x.try_into().unwrap())
            }
        };
        s.0 = s.0.wrapping_add(word(&pair[..4])).wrapping_add(s.1);
        s.1 = s.1.wrapping_add(word(&pair[4..])).wrapping_add(s.0)
    }
    s
}
fn db_header(path: &Path) -> Result<(usize, bool), String> {
    let mut f = regular(path)?;
    let mut h = [0; 100];
    f.read_exact(&mut h)
        .map_err(|_| "Truncated SQLite header")?;
    if &h[..16] != b"SQLite format 3\0" {
        return Err("Not a SQLite database".into());
    }
    let n = u16::from_be_bytes(h[16..18].try_into().unwrap()) as usize;
    let page = if n == 1 { 65536 } else { n };
    if !page.is_power_of_two()
        || !(512..=65536).contains(&page)
        || f.metadata().map_err(|e| e.to_string())?.len() % page as u64 != 0
    {
        return Err("Invalid SQLite page layout".into());
    }
    if !matches!((h[18], h[19]), (1, 1) | (2, 2)) {
        return Err("Unsupported SQLite journal format".into());
    }
    Ok((page, h[18] == 2))
}
fn validate_wal(path: &Path, page: usize) -> Result<usize, String> {
    let mut f = regular(path)?;
    let size = f.metadata().map_err(|e| e.to_string())?.len();
    if size == 0 {
        return Ok(0);
    }
    if size < 32 || (size - 32) % (24 + page as u64) != 0 {
        return Err("WAL truncated or partial frame".into());
    }
    let mut header = [0; 32];
    f.read_exact(&mut header).map_err(|e| e.to_string())?;
    let big = match be32(&header[..4]) {
        0x377f0682 => false,
        0x377f0683 => true,
        _ => return Err("Invalid WAL magic".into()),
    };
    if be32(&header[4..8]) != 3007000 || be32(&header[8..12]) != page as u32 {
        return Err("WAL version or page size mismatch".into());
    }
    let mut s = checksum(&header[..24], big, (0, 0));
    if s != (be32(&header[24..28]), be32(&header[28..])) {
        return Err("WAL header checksum mismatch".into());
    }
    let frames = (size - 32) / (24 + page as u64);
    let mut payload = vec![0; page];
    let mut frame = [0; 24];
    let mut last_commit = 0;
    for n in 0..frames {
        f.read_exact(&mut frame)
            .and_then(|_| f.read_exact(&mut payload))
            .map_err(|e| e.to_string())?;
        if frame[8..16] != header[16..24] || be32(&frame[..4]) == 0 {
            return Err("WAL stale salt or invalid page".into());
        }
        s = checksum(&frame[..8], big, s);
        s = checksum(&payload, big, s);
        if s != (be32(&frame[16..20]), be32(&frame[20..])) {
            return Err("WAL frame checksum mismatch".into());
        }
        let commit = be32(&frame[4..8]);
        if commit != 0 {
            if u64::from(commit) * page as u64 > MAX {
                return Err("WAL resulting DB limit exceeded".into());
            }
            last_commit = n + 1;
        }
    }
    if last_commit != frames {
        return Err("WAL ends with an uncommitted transaction; recapture".into());
    }
    Ok(last_commit as usize)
}
#[derive(Clone, Copy)]
pub enum SnapshotMode<'a> {
    WithWal(&'a Path),
    ConfirmedCheckpointed,
}
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut p = path.as_os_str().to_os_string();
    p.push(suffix);
    p.into()
}
struct Capture {
    stage: Stage,
    db_sha: String,
    wal_sha: Option<String>,
    wal_frames: usize,
}
fn capture(source: &Path, mode: SnapshotMode<'_>) -> Result<Capture, String> {
    if fs::symlink_metadata(sibling(source, "-journal")).is_ok() {
        return Err("Rollback journal present; clean copied snapshot required".into());
    }
    let stage = Stage::new()?;
    let db = stage.0.join("MediaLibrary.sqlitedb");
    let main = copy_hash(source, Some(&db))?;
    let (page, is_wal) = db_header(&db)?;
    let wal = match mode {
        SnapshotMode::WithWal(path) => {
            if !is_wal {
                return Err("WAL provided for non-WAL database".into());
            }
            let dest = sibling(&db, "-wal");
            let w = copy_hash(path, Some(&dest))?;
            if main.1.checked_add(w.1).is_none_or(|n| n > MAX) {
                return Err("Combined snapshot exceeds 512 MiB".into());
            }
            let frames = validate_wal(&dest, page)?;
            if copy_hash(path, None)? != w {
                return Err("WAL changed; recapture".into());
            }
            Some((w.0, frames))
        }
        SnapshotMode::ConfirmedCheckpointed => {
            if fs::symlink_metadata(sibling(source, "-wal")).is_ok() {
                return Err("WAL exists; supply matching copy explicitly".into());
            }
            None
        }
    };
    if copy_hash(source, None)? != main {
        return Err("Database changed; recapture".into());
    }
    let (wal_sha, wal_frames) = wal.map(|(h, f)| (Some(h), f)).unwrap_or((None, 0));
    Ok(Capture {
        stage,
        db_sha: main.0,
        wal_sha,
        wal_frames,
    })
}
const REQUIRED: &[(&str, &[&str])] = &[
    (
        "item",
        &[
            "item_pid",
            "item_artist_pid",
            "album_pid",
            "in_my_library",
            "media_type",
        ],
    ),
    (
        "item_extra",
        &["item_pid", "title", "total_time_ms", "file_size"],
    ),
    ("item_store", &["item_pid", "sync_id"]),
    ("item_artist", &["item_artist_pid", "item_artist"]),
    ("album", &["album_pid", "album"]),
    (
        "container",
        &[
            "container_pid",
            "sync_id",
            "name",
            "is_hidden",
            "distinguished_kind",
            "parent_pid",
            "smart_is_folder",
            "smart_is_dynamic",
            "smart_is_filtered",
            "smart_is_genius",
        ],
    ),
    (
        "container_item",
        &[
            "container_pid",
            "item_pid",
            "position",
            "container_item_pid",
        ],
    ),
    ("db_info", &["db_pid", "primary_container_pid"]),
];
fn shape(db: &Db) -> Result<(u32, String, Vec<String>), String> {
    let version = db
        .prepare("PRAGMA user_version")?
        .run(&[], 1)?
        .first()
        .ok_or("Missing schema version")?[0]
        .parse::<u32>()
        .map_err(|_| "Invalid schema version")?;
    let rows = db
        .prepare("SELECT name,sql FROM sqlite_schema WHERE type='table' ORDER BY name LIMIT 513")?
        .run(&[], 2)?;
    if rows.len() > 512 {
        return Err("Snapshot schema too large".into());
    }
    let tables: BTreeMap<_, _> = rows.iter().map(|r| (&r[0], &r[1])).collect();
    let mut missing = Vec::new();
    let mut shape = Vec::new();
    for (name, cols) in REQUIRED {
        if !tables.get(&name.to_string()).is_some_and(|sql| {
            sql.trim_start()
                .to_ascii_uppercase()
                .starts_with("CREATE TABLE")
        }) {
            missing.push(format!("{name}: not a regular table"));
            continue;
        }
        let rows = db
            .prepare(&format!("PRAGMA table_info({name})"))?
            .run(&[], 6)?;
        if rows.len() > 512 {
            return Err("Snapshot table too wide".into());
        }
        let types: BTreeMap<_, _> = rows
            .iter()
            .map(|r| (r[1].as_str(), r[2].to_ascii_uppercase()))
            .collect();
        for col in *cols {
            match types.get(col) {
                None => missing.push(format!("{name}.{col}")),
                Some(ty) => {
                    let valid = if matches!(*col, "title" | "item_artist" | "album" | "name") {
                        ty.contains("TEXT") || ty.contains("CHAR") || ty.contains("CLOB")
                    } else if *col == "total_time_ms" {
                        ty.contains("INT")
                            || ty.contains("REAL")
                            || ty.contains("FLOAT")
                            || ty.contains("DOUBLE")
                            || ty.contains("NUM")
                    } else {
                        ty.contains("INT") || ty.contains("BOOL")
                    };
                    if !valid {
                        missing.push(format!("{name}.{col}: unexpected type {ty}"))
                    }
                }
            }
        }
        shape.push(json!({"table":name,"columns":rows.iter().map(|r|json!([r[1],r[2]])).collect::<Vec<_>>() }));
    }
    let fingerprint = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&shape).map_err(|e| e.to_string())?)
    );
    Ok((version, fingerprint, missing))
}
fn pid(value: &str) -> Result<i64, String> {
    value.parse().map_err(|_| "Invalid signed Music PID".into())
}
fn hex_pid(value: &str) -> Result<Option<String>, String> {
    let n = pid(value)?;
    Ok((n != 0).then(|| format!("{:016X}", n as u64)))
}
fn text_bounded(value: &str) -> Result<String, String> {
    if value.len() > 16384 || value.contains('\0') {
        Err("Invalid Music metadata text".into())
    } else {
        Ok(value.into())
    }
}
fn count(db: &Db, sql: &str) -> Result<usize, String> {
    db.prepare(sql)?
        .run(&[], 1)?
        .first()
        .ok_or("Missing count")?[0]
        .parse()
        .map_err(|_| "Invalid count".into())
}
/// Metadata-only inspection. For unknown versions returns only schema
/// evidence. Even recognized shapes are experimental and not device proof.
pub fn inspect(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: Option<&str>,
) -> Result<Value, String> {
    inspect_internal(source, mode, playlist, false)
}

fn inspect_internal(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: Option<&str>,
    target_inventory: bool,
) -> Result<Value, String> {
    let capture = capture(source, mode)?;
    let db = Db::open(&capture.stage.0.join("MediaLibrary.sqlitedb"), 1)?;
    let _budget = db.restrict_snapshot();
    db.exec("PRAGMA query_only=ON")?;
    db.exec("PRAGMA trusted_schema=OFF")?;
    db.exec("PRAGMA cache_size=-8192")?;
    let check = db.prepare("PRAGMA integrity_check(1)")?.run(&[], 1)?;
    if check.len() != 1 || check[0][0] != "ok" {
        return Err("SQLite integrity check failed".into());
    }
    let (version, fingerprint, missing) = shape(&db)?;
    let known = VERSIONS.contains(&version);
    let mut result = json!({"format":"rockdock-music-inventory-experimental-v1","db_sha256":capture.db_sha,"wal_sha256":capture.wal_sha,
        "wal_frames":capture.wal_frames,"user_version":version,"schema_fingerprint":fingerprint,"recognized_version":known,"missing_fields":missing,
        "hardware_verified":false,"mapping_verified":false,"sync_enabled":false,"source_untouched":true});
    if !known || !missing.is_empty() {
        result["status"] = json!("unsupported_schema");
        return Ok(result);
    }
    db.exec("BEGIN")?;
    let totals = count(&db, "SELECT COUNT(*) FROM item")?;
    let containers = count(&db, "SELECT COUNT(*) FROM container")?;
    if totals > 200000 || containers > 10000 {
        return Err("Snapshot inventory limit exceeded".into());
    }
    let info = db
        .prepare("SELECT db_pid,primary_container_pid FROM db_info LIMIT 2")?
        .run(&[], 2)?;
    if info.len() > 1 {
        return Err("Ambiguous native database identity".into());
    }
    let primary = info.first().map(|r| pid(&r[1])).transpose()?.unwrap_or(0);
    result["native_db_pid_candidate"] =
        json!(info.first().map(|r| hex_pid(&r[0])).transpose()?.flatten());
    let rows=db.prepare("SELECT container_pid,sync_id,name,is_hidden,distinguished_kind,parent_pid,smart_is_folder,smart_is_dynamic,smart_is_filtered,smart_is_genius FROM container ORDER BY container_pid")?.run(&[],10)?;
    let mut seen = BTreeSet::new();
    let mut lists = Vec::new();
    let mut chosen = None;
    for r in rows {
        let id = pid(&r[0])?;
        if !seen.insert(id) {
            return Err("Duplicate native playlist ID".into());
        }
        let hidden = pid(&r[3])?;
        let kind = pid(&r[4])?;
        let parent = pid(&r[5])?;
        let folder = pid(&r[6])?;
        let smart = pid(&r[7])? != 0 || pid(&r[8])? != 0 || pid(&r[9])? != 0;
        // Only plain, visible non-primary lists qualify as candidates;
        // smart/folder/system kinds are not automatically migrated.
        let candidate = id != primary && hidden == 0 && kind == 0 && folder == 0 && !smart;
        let record = json!({"native_container_pid":id.to_string(),"sync_pid_candidate":hex_pid(&r[1])?,"name":text_bounded(&r[2])?,
            "parent_pid":parent.to_string(),"hidden":hidden!=0,"distinguished_kind":kind,"folder":folder!=0,"smart":smart,"ordinary_candidate":candidate});
        if playlist.is_some_and(|v| v == id.to_string()) {
            if !candidate {
                return Err("Selected list is not an ordinary visible candidate".into());
            }
            chosen = Some(record.clone());
        }
        lists.push(record);
    }
    result["track_rows"] = json!(totals);
    result["containers"] = json!(lists);
    if let Some(id) = playlist {
        let list = chosen.ok_or("Selected native list not found")?;
        let n = db
            .prepare("SELECT COUNT(*) FROM container_item WHERE container_pid=?")?
            .run(&[id], 1)?[0][0]
            .parse::<usize>()
            .map_err(|_| "Invalid membership count")?;
        if n > 200000 {
            return Err("Membership count limit exceeded".into());
        }
        let rows=db.prepare("SELECT c.position,c.container_item_pid,c.item_pid,COALESCE(s.sync_id,0),COALESCE(e.title,''),COALESCE(a.item_artist,''),COALESCE(b.album,''),COALESCE(e.total_time_ms,''),COALESCE(e.file_size,''),COALESCE(i.in_my_library,0),COALESCE(i.media_type,0) FROM container_item c LEFT JOIN item i ON c.item_pid=i.item_pid LEFT JOIN item_extra e ON i.item_pid=e.item_pid LEFT JOIN item_store s ON i.item_pid=s.item_pid LEFT JOIN item_artist a ON i.item_artist_pid=a.item_artist_pid LEFT JOIN album b ON i.album_pid=b.album_pid WHERE c.container_pid=? ORDER BY c.position,c.container_item_pid")?.run(&[id],11)?;
        if rows.len() != n {
            return Err("Ambiguous duplicate row identity in membership join".into());
        }
        let mut positions = BTreeSet::new();
        let mut occurrences = BTreeSet::new();
        let mut members = Vec::new();
        for r in rows {
            let pos = pid(&r[0])?;
            if pos < 0 || !positions.insert(pos) || !occurrences.insert(pid(&r[1])?) {
                return Err("Ambiguous playlist order".into());
            }
            let sync = hex_pid(&r[3])?;
            members.push(json!({"position":pos,"native_occurrence_pid":r[1],"native_item_pid":pid(&r[2])?.to_string(),"host_pid_candidate":sync,
                "title":text_bounded(&r[4])?,"artist":text_bounded(&r[5])?,"album":text_bounded(&r[6])?,
                "duration_ms":r[7].parse::<f64>().ok(),"size":r[8].parse::<u64>().ok(),"native_library_song_candidate":r[9]=="1"&&r[10]=="8",
                "mapping_verified":false}));
        }
        result["selected_playlist"] =
            json!({"identity":list,"members":members,"member_count":n,"verified_mappings":[]});
    }
    if target_inventory {
        // Metadata only; bounded before materializing the join into Rust memory.
        let join = "FROM item i LEFT JOIN item_extra e ON i.item_pid=e.item_pid LEFT JOIN item_store s ON i.item_pid=s.item_pid LEFT JOIN item_artist a ON i.item_artist_pid=a.item_artist_pid LEFT JOIN album b ON i.album_pid=b.album_pid";
        let budget = db.prepare(&format!("SELECT COUNT(*), COALESCE(SUM(length(CAST(COALESCE(e.title,'') AS BLOB))+length(CAST(COALESCE(a.item_artist,'') AS BLOB))+length(CAST(COALESCE(b.album,'') AS BLOB))),0) {join}"))?.run(&[],2)?;
        let row = budget.first().ok_or("Missing target inventory limits")?;
        if row[0].parse::<usize>().ok() != Some(totals)
            || row[1]
                .parse::<u64>()
                .map_err(|_| "Invalid inventory text size")?
                > 64 * 1024 * 1024
        {
            return Err("Duplicate or oversized target inventory".into());
        }
        let rows = db.prepare(&format!("SELECT i.item_pid,COALESCE(s.sync_id,0),COALESCE(e.title,''),COALESCE(a.item_artist,''),COALESCE(b.album,''),COALESCE(e.total_time_ms,''),COALESCE(e.file_size,''),COALESCE(i.in_my_library,0),COALESCE(i.media_type,0) {join} ORDER BY i.item_pid"))?.run(&[],9)?;
        if rows.len() != totals {
            return Err("Target inventory row count changed".into());
        }
        let mut seen = BTreeSet::new();
        let mut items = Vec::with_capacity(rows.len());
        for r in rows {
            let id = pid(&r[0])?;
            if !seen.insert(id) {
                return Err("Duplicate target native item ID".into());
            }
            items.push(json!({"native_item_pid":id.to_string(),"host_pid_candidate":hex_pid(&r[1])?,
                "title":text_bounded(&r[2])?,"artist":text_bounded(&r[3])?,"album":text_bounded(&r[4])?,
                "duration_ms":r[5].parse::<f64>().ok(),"size":r[6].parse::<u64>().ok(),"native_library_song_candidate":r[7]=="1"&&r[8]=="8"}));
        }
        result["target_inventory"] = json!(items);
    }
    db.exec("COMMIT")?;
    result["status"] = json!("experimental_readonly");
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn schema(db: &Db, version: u32) {
        for sql in [
            "CREATE TABLE item(item_pid INTEGER PRIMARY KEY,item_artist_pid INTEGER,album_pid INTEGER,in_my_library INTEGER,media_type INTEGER)",
            "CREATE TABLE item_extra(item_pid INTEGER PRIMARY KEY,title TEXT,total_time_ms REAL,file_size INTEGER)",
            "CREATE TABLE item_store(item_pid INTEGER PRIMARY KEY,sync_id INTEGER)",
            "CREATE TABLE item_artist(item_artist_pid INTEGER PRIMARY KEY,item_artist TEXT)",
            "CREATE TABLE album(album_pid INTEGER PRIMARY KEY,album TEXT)",
            "CREATE TABLE container(container_pid INTEGER PRIMARY KEY,sync_id INTEGER,name TEXT,is_hidden INTEGER,distinguished_kind INTEGER,parent_pid INTEGER,smart_is_folder INTEGER,smart_is_dynamic INTEGER,smart_is_filtered INTEGER,smart_is_genius INTEGER)",
            "CREATE TABLE container_item(container_item_pid INTEGER PRIMARY KEY,container_pid INTEGER,item_pid INTEGER,position INTEGER)",
            "CREATE TABLE db_info(db_pid INTEGER,primary_container_pid INTEGER)",
            "INSERT INTO item VALUES(1,10,20,1,8),(2,10,20,1,8),(3,10,20,0,8)",
            "INSERT INTO item_extra VALUES(1,'Same title',2000,100),(2,'Same title',2000,200),(3,'Cloud only',0,0)",
            "INSERT INTO item_store VALUES(1,-1),(2,42),(3,0)",
            "INSERT INTO item_artist VALUES(10,'Fictional band')",
            "INSERT INTO album VALUES(20,'Fictional album')",
            "INSERT INTO container VALUES(100,100,'Primary',1,0,0,0,0,0,0),(200,0,'Made on fictional iPad',0,0,0,0,0,0,0),(300,0,'Hidden list',1,10000,0,0,0,0,0),(400,0,'Smart list',0,0,0,0,1,0,0)",
            "INSERT INTO db_info VALUES(1234,100)",
            "INSERT INTO container_item VALUES(1,200,2,0),(2,200,1,1),(3,200,2,2),(4,200,3,3)",
        ] {
            db.exec(sql).unwrap()
        }
        db.exec(&format!("PRAGMA user_version={version}")).unwrap();
    }
    #[test]
    fn known_synthetic_checkpoint_and_unknown_schema_do_not_prove_mapping() {
        let temp = Stage::new().unwrap();
        let p = temp.0.join("synthetic.sqlite");
        {
            let db = Db::open(&p, 6).unwrap();
            schema(&db, 2350000)
        }
        let before = copy_hash(&p, None).unwrap();
        let result = inspect(&p, SnapshotMode::ConfirmedCheckpointed, Some("200")).unwrap();
        assert_eq!(result["status"], "experimental_readonly");
        assert_eq!(result["hardware_verified"], false);
        assert_eq!(result["mapping_verified"], false);
        assert_eq!(
            result["selected_playlist"]["identity"]["sync_pid_candidate"],
            Value::Null
        );
        let members = result["selected_playlist"]["members"].as_array().unwrap();
        assert_eq!(members.len(), 4);
        assert_eq!(members[0]["native_item_pid"], "2");
        assert_eq!(members[2]["native_item_pid"], "2");
        assert_eq!(members[1]["host_pid_candidate"], "FFFFFFFFFFFFFFFF");
        assert_eq!(members[3]["host_pid_candidate"], Value::Null);
        assert!(inspect(&p, SnapshotMode::ConfirmedCheckpointed, Some("100")).is_err());
        assert!(inspect(&p, SnapshotMode::ConfirmedCheckpointed, Some("400")).is_err());
        assert_eq!(copy_hash(&p, None).unwrap(), before);
        let unknown = temp.0.join("unknown.sqlite");
        {
            let db = Db::open(&unknown, 6).unwrap();
            schema(&db, 1500000)
        }
        let report = inspect(&unknown, SnapshotMode::ConfirmedCheckpointed, Some("200")).unwrap();
        assert_eq!(report["status"], "unsupported_schema");
        assert!(report.get("selected_playlist").is_none());
    }
    #[test]
    fn real_sqlite_wal_checksum_commits_and_preserves_sources() {
        let temp = Stage::new().unwrap();
        let p = temp.0.join("synthetic-wal.sqlite");
        let db = Db::open(&p, 6).unwrap();
        db.exec("PRAGMA journal_mode=WAL").unwrap();
        db.exec("PRAGMA wal_autocheckpoint=0").unwrap();
        schema(&db, 2410000);
        db.exec("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
        db.exec("INSERT INTO container_item VALUES(5,200,1,4)")
            .unwrap();
        let wal = sibling(&p, "-wal");
        let db_before = copy_hash(&p, None).unwrap();
        let wal_before = copy_hash(&wal, None).unwrap();
        let result = inspect(&p, SnapshotMode::WithWal(&wal), Some("200")).unwrap();
        assert_eq!(result["selected_playlist"]["member_count"], 5);
        assert!(result["wal_frames"].as_u64().unwrap() > 0);
        assert_eq!(copy_hash(&p, None).unwrap(), db_before);
        assert_eq!(copy_hash(&wal, None).unwrap(), wal_before);
        assert!(inspect(&p, SnapshotMode::ConfirmedCheckpointed, None).is_err());
        let corrupt = temp.0.join("truncated.wal");
        let mut bytes = fs::read(&wal).unwrap();
        bytes.pop();
        fs::write(&corrupt, &bytes).unwrap();
        assert!(
            inspect(&p, SnapshotMode::WithWal(&corrupt), None)
                .unwrap_err()
                .contains("truncated")
        );
        let tampered = temp.0.join("tampered.wal");
        bytes = fs::read(&wal).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&tampered, &bytes).unwrap();
        assert!(
            inspect(&p, SnapshotMode::WithWal(&tampered), None)
                .unwrap_err()
                .contains("checksum")
        );
    }

    #[test]
    fn copied_two_device_route_is_readonly_and_counts_repeated_occurrences() {
        let t = Stage::new().unwrap();
        let ipad = t.0.join("ipad.sqlite");
        let ipod = t.0.join("ipod.sqlite");
        let host = t.0.join("host.sqlite");
        {
            let db = Db::open(&ipad, 6).unwrap();
            schema(&db, 2350000);
            db.exec("DELETE FROM container_item WHERE container_item_pid=4")
                .unwrap();
        }
        {
            let db = Db::open(&ipod, 6).unwrap();
            schema(&db, 2410000);
            db.exec("UPDATE db_info SET db_pid=4321").unwrap();
            db.exec("DELETE FROM container_item").unwrap();
            db.exec("DELETE FROM container WHERE container_pid=200")
                .unwrap();
            db.exec("DELETE FROM item WHERE item_pid=1").unwrap();
        }
        crate::catalog::build_catalog(&json!({"Library Persistent ID":"0011223344556677","Tracks":{
            "11":{"Track ID":11,"Persistent ID":"FFFFFFFFFFFFFFFF","Name":"Same title","Artist":"Fictional band","Album":"Fictional album","Total Time":2000},
            "22":{"Track ID":22,"Persistent ID":"000000000000002a","Name":"Same title","Artist":"Fictional band","Album":"Fictional album","Total Time":2000}
        }}),&host).unwrap();
        let run = || {
            preview_two_device_route(
                &ipad,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &ipod,
                SnapshotMode::ConfirmedCheckpointed,
                &host,
            )
            .unwrap()
        };
        let initial = (
            copy_hash(&ipad, None).unwrap(),
            copy_hash(&ipod, None).unwrap(),
            copy_hash(&host, None).unwrap(),
        );
        let report = run();
        assert_eq!(report["already_present_occurrences"], 2);
        assert_eq!(report["not_observed_distinct_candidates"], 1);
        assert_eq!(report["possible_source_bytes"], 100);
        assert_eq!(
            report["rows"][1]["target_review_status"],
            "not_observed_candidate"
        );
        assert_eq!(report["preview_complete_candidates"], true);
        assert_eq!(report["sync_enabled"], false);
        assert_eq!(report["hardware_verified"], false);
        assert_eq!(report["write_enabled"], false);
        assert_eq!(report["preview_token"], run()["preview_token"]);
        assert_eq!(
            initial,
            (
                copy_hash(&ipad, None).unwrap(),
                copy_hash(&ipod, None).unwrap(),
                copy_hash(&host, None).unwrap()
            )
        );
        assert!(
            preview_two_device_route(
                &ipad,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &ipad,
                SnapshotMode::ConfirmedCheckpointed,
                &host
            )
            .is_err()
        );
        {
            let db = Db::open(&ipod, 2).unwrap();
            db.exec("INSERT INTO container VALUES(200,0,'Made on fictional iPad',0,0,0,0,0,0,0)")
                .unwrap();
        }
        assert_eq!(run()["preview_complete_candidates"], false);
        assert_eq!(
            run()["target_playlist_conflicts"].as_array().unwrap().len(),
            1
        );
        {
            let db = Db::open(&ipod, 2).unwrap();
            db.exec("DELETE FROM container WHERE container_pid=200")
                .unwrap();
            db.exec("INSERT INTO item VALUES(4,10,20,1,8)").unwrap();
            db.exec("INSERT INTO item_extra VALUES(4,'Same title',2000,200)")
                .unwrap();
            db.exec("INSERT INTO item_store VALUES(4,42)").unwrap();
        }
        assert_eq!(run()["blocked_occurrences"], 2);
        assert_eq!(
            run()["rows"][0]["target_review_status"],
            "target_identity_ambiguous"
        );
        {
            let db = Db::open(&ipod, 2).unwrap();
            db.exec("DELETE FROM item_store WHERE item_pid=4").unwrap();
        }
        assert_eq!(
            run()["rows"][1]["target_review_status"],
            "target_unmapped_inventory"
        );
        assert_eq!(run()["preview_complete_candidates"], false);
    }

    #[test]
    fn reviewed_source_playlist_becomes_native_owned_itl_with_exact_backup() {
        use crate::itl_constructor::{
            LibrarySpec, NativeEdit, create_native_editable_copy, edit_native_candidate,
            write_new_candidate,
        };
        let t = Stage::new().unwrap();
        let original = t.0.join("original-unowned.itl");
        let owned = t.0.join("owned.itl");
        let device = t.0.join("synthetic-ipad.sqlite");
        let spec:LibrarySpec=serde_json::from_value(json!({
            "name":"Synthetic library","management_uri":"file://localhost/lab/management/",
            "tracks":[
                {"source_id":1,"name":"Same title","artist":"Fictional band","album":"Fictional album","location":"file://localhost/lab/media/a.mp3","native_path":"/lab/media/a.mp3","format":"mp3","size":100,"duration":2000},
                {"source_id":2,"name":"Same title","artist":"Fictional band","album":"Fictional album","location":"file://localhost/lab/media/b.mp3","native_path":"/lab/media/b.mp3","format":"mp3","size":200,"duration":2000}
            ],"playlists":[{"name":"Keep this list","members":[1,2,1]}]
        })).unwrap();
        write_new_candidate(&spec, &original).unwrap();
        let initial_bytes = fs::read(&original).unwrap();
        let projection = crate::itl::import_experimental(&original).unwrap();
        let adoption = create_native_editable_copy(&original, &owned).unwrap();
        let sha = adoption["sha256"].as_str().unwrap();
        let mut tracks = projection["Tracks"]
            .as_object()
            .unwrap()
            .values()
            .collect::<Vec<_>>();
        tracks.sort_by_key(|r| r["Track ID"].as_u64().unwrap());
        let a = tracks[0]["Track ID"].as_u64().unwrap();
        let b = tracks[1]["Track ID"].as_u64().unwrap();
        let pid = |r: &Value| {
            i64::from_be_bytes(
                u64::from_str_radix(r["Persistent ID"].as_str().unwrap(), 16)
                    .unwrap()
                    .to_be_bytes(),
            )
        };
        {
            let db = Db::open(&device, 6).unwrap();
            schema(&db, 2350000);
            db.exec("DELETE FROM container_item WHERE container_item_pid=4")
                .unwrap();
            db.exec(&format!(
                "UPDATE item_store SET sync_id={} WHERE item_pid=1",
                pid(tracks[0])
            ))
            .unwrap();
            db.exec(&format!(
                "UPDATE item_store SET sync_id={} WHERE item_pid=2",
                pid(tracks[1])
            ))
            .unwrap();
        }
        let name = "Imported from iPad";
        let review = |d: &Path, revision: &str, name: &str| {
            review_owned_itl_playlist(
                &device,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                d,
                revision,
                name,
            )
        };
        let apply = |d: &Path, revision: &str, name: &str, token: &str, confirm| {
            import_reviewed_owned_itl_playlist(
                &device,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                d,
                revision,
                name,
                token,
                confirm,
                &std::sync::atomic::AtomicBool::new(false),
            )
        };
        assert!(review(&original, sha, name).is_err());
        let plan = review(&owned, sha, name).unwrap();
        let token = plan["review_token"].as_str().unwrap();
        assert_eq!(plan["matching_candidates"], 3);
        assert_eq!(plan["planned_host_members"][0]["id"], b);
        assert_eq!(plan["planned_host_members"][1]["id"], a);
        assert_eq!(plan["planned_host_members"][2]["id"], b);
        assert_eq!(plan["mapping_verified"], false);
        assert_eq!(plan["local_import_eligible_after_independent_review"], true);
        assert_eq!(
            plan["review_token"],
            review(&owned, sha, name).unwrap()["review_token"]
        );
        assert!(apply(&owned, sha, name, token, false).is_err());
        assert!(
            import_reviewed_owned_itl_playlist(
                &device,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &owned,
                sha,
                name,
                token,
                true,
                &std::sync::atomic::AtomicBool::new(true)
            )
            .is_err()
        );
        let existing_pid = i64::from_be_bytes(
            u64::from_str_radix(
                projection["Playlists"][14]["Playlist Persistent ID"]
                    .as_str()
                    .unwrap(),
                16,
            )
            .unwrap()
            .to_be_bytes(),
        );
        {
            let db = Db::open(&device, 2).unwrap();
            db.exec(&format!(
                "UPDATE container SET sync_id={existing_pid} WHERE container_pid=200"
            ))
            .unwrap();
        }
        let linked = review(&owned, sha, "Different name").unwrap();
        assert_eq!(linked["playlist_conflicts"].as_array().unwrap().len(), 1);
        assert_eq!(
            linked["local_import_eligible_after_independent_review"],
            false
        );
        {
            let db = Db::open(&device, 2).unwrap();
            db.exec("UPDATE container SET sync_id=0 WHERE container_pid=200")
                .unwrap();
        }

        assert!(apply(&owned, sha, "Renamed unreviewed", token, true).is_err());
        assert!(apply(&original, sha, name, token, true).is_err());
        assert_eq!(
            review(&owned, sha, " keep this list ").unwrap()["local_import_eligible_after_independent_review"],
            false
        );
        // A source metadata change invalidates token and prevents local edit.
        {
            let db = Db::open(&device, 2).unwrap();
            db.exec("UPDATE item_extra SET title='Different' WHERE item_pid=2")
                .unwrap();
        }
        assert!(apply(&owned, sha, name, token, true).is_err());
        assert_eq!(review(&owned, sha, name).unwrap()["unresolved"], 2);
        {
            let db = Db::open(&device, 2).unwrap();
            db.exec("UPDATE item_extra SET title='Same title' WHERE item_pid=2")
                .unwrap();
        }
        let plan = review(&owned, sha, name).unwrap();
        let token = plan["review_token"].as_str().unwrap();
        let src_before = copy_hash(&device, None).unwrap();
        let report = apply(&owned, sha, name, token, true).unwrap();
        assert_eq!(report["physical_sync_enabled"], false);
        assert_eq!(
            fs::read(report["backup"].as_str().unwrap()).unwrap(),
            initial_bytes
        );
        assert_eq!(fs::read(&original).unwrap(), initial_bytes);
        assert_eq!(copy_hash(&device, None).unwrap(), src_before);
        let after = crate::itl::import_experimental(&owned).unwrap();
        assert_eq!(after["Tracks"], projection["Tracks"]);
        assert_eq!(
            &after["Playlists"].as_array().unwrap()
                [..projection["Playlists"].as_array().unwrap().len()],
            projection["Playlists"].as_array().unwrap()
        );
        let last = after["Playlists"].as_array().unwrap().last().unwrap();
        assert_eq!(last["Name"], name);
        assert_eq!(last["Playlist Persistent ID"], report["playlist_pid"]);
        assert_eq!(
            last["Playlist Items"],
            json!([{"Track ID":b},{"Track ID":a},{"Track ID":b}])
        );
        let next = report["sha256"].as_str().unwrap();
        assert!(apply(&owned, sha, name, token, true).is_err());
        assert_eq!(
            review(&owned, next, name).unwrap()["local_import_eligible_after_independent_review"],
            false
        );
        let other = review(&owned, next, "Second reviewed list").unwrap();
        let next_edit = edit_native_candidate(
            &owned,
            next,
            NativeEdit::CreatePlaylist {
                name: "Concurrent unrelated edit".into(),
                members: vec![],
            },
        )
        .unwrap();
        assert!(
            apply(
                &owned,
                next,
                "Second reviewed list",
                other["review_token"].as_str().unwrap(),
                true
            )
            .is_err()
        );
        assert!(
            apply(
                &owned,
                next_edit["sha256"].as_str().unwrap(),
                "Second reviewed list",
                other["review_token"].as_str().unwrap(),
                true
            )
            .is_err()
        );
    }

    #[test]
    fn explicit_review_local_import_exact_pid_no_title_guess_and_replay() {
        let t = Stage::new().unwrap();
        let native = t.0.join("native.sqlite");
        let host = t.0.join("host.sqlite");
        {
            let db = Db::open(&native, 6).unwrap();
            schema(&db, 2350000)
        }
        crate::catalog::build_catalog(&json!({"Library Persistent ID":"0011223344556677","Tracks":{
            "11":{"Track ID":11,"Persistent ID":"FFFFFFFFFFFFFFFF","Name":"Same title","Artist":"Fictional band","Album":"Fictional album","Total Time":2000},
            "22":{"Track ID":22,"Persistent ID":"000000000000002a","Name":"Same title","Artist":"Fictional band","Album":"Fictional album","Total Time":2000},
            "33":{"Track ID":33,"Persistent ID":"00000000000000AA","Name":"Cloud only","Artist":"Fictional band","Album":"Fictional album","Total Time":2000}}}),&host).unwrap();
        let blocked =
            review_candidates(&native, SnapshotMode::ConfirmedCheckpointed, "200", &host).unwrap();
        assert_eq!(blocked["matching_candidates"], 3);
        assert_eq!(blocked["unresolved"], 1);
        assert_eq!(
            blocked["local_import_eligible_after_independent_review"],
            false
        );
        // Same title alone must not resolve cloud identity; no confirmed import.
        assert!(
            import_independently_reviewed(
                &native,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &host,
                blocked["review_token"].as_str().unwrap(),
                "Review",
                true
            )
            .is_err()
        );
        {
            let db = Db::open(&native, 2).unwrap();
            db.exec("DELETE FROM container_item WHERE container_item_pid=4")
                .unwrap();
        }
        let review =
            review_candidates(&native, SnapshotMode::ConfirmedCheckpointed, "200", &host).unwrap();
        assert_eq!(review["matching_candidates"], 3);
        assert_eq!(
            review["local_import_eligible_after_independent_review"],
            true
        );
        assert_eq!(review["mapping_verified"], false);
        assert_eq!(review["rows"][0]["host_track_id"], "22");
        assert_eq!(review["rows"][1]["host_track_id"], "11");
        assert_eq!(review["rows"][2]["host_track_id"], "22");
        let token = review["review_token"].as_str().unwrap();
        // Local removal cannot resurrect a track by importing an older iPad playlist.
        let selection = vec!["22".into()];
        let removal = crate::catalog::preview_track_removal(&host, &selection).unwrap();
        crate::catalog::remove_library_tracks(
            &host,
            &selection,
            removal["token"].as_str().unwrap(),
        )
        .unwrap();
        let blocked =
            review_candidates(&native, SnapshotMode::ConfirmedCheckpointed, "200", &host).unwrap();
        assert_eq!(blocked["rows"][0]["review_status"], "host_track_removed");
        assert_eq!(blocked["rows"][2]["review_status"], "host_track_removed");
        assert_eq!(
            blocked["local_import_eligible_after_independent_review"],
            false
        );
        assert!(
            import_independently_reviewed(
                &native,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &host,
                token,
                "Review",
                true
            )
            .is_err()
        );
        let batch = crate::catalog::last_track_removal(&host)
            .unwrap()
            .unwrap()
            .0;
        crate::catalog::undo_track_removal(&host, batch).unwrap();
        assert_eq!(
            review_candidates(&native, SnapshotMode::ConfirmedCheckpointed, "200", &host).unwrap()
                ["review_token"],
            token
        );
        assert!(
            import_independently_reviewed(
                &native,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &host,
                token,
                "Review",
                false
            )
            .is_err()
        );
        assert!(
            crate::catalog::playlists(&host)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        let source_before = copy_hash(&native, None).unwrap();
        crate::catalog::edit_track_metadata(&host, &["11".into()], &json!({"Name":"Changed"}))
            .unwrap();
        assert!(
            import_independently_reviewed(
                &native,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &host,
                token,
                "Review",
                true
            )
            .is_err()
        );
        crate::catalog::undo_track_metadata(&host, "11").unwrap();
        let ordinal = import_independently_reviewed(
            &native,
            SnapshotMode::ConfirmedCheckpointed,
            "200",
            &host,
            token,
            "Review",
            true,
        )
        .unwrap();
        let rows = crate::catalog::playlist_page(&host, ordinal, 100, 0, "").unwrap()["rows"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(
            rows.iter()
                .map(|r| r["track_id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["22", "11", "22"]
        );
        assert_eq!(
            import_independently_reviewed(
                &native,
                SnapshotMode::ConfirmedCheckpointed,
                "200",
                &host,
                token,
                "Review",
                true
            )
            .unwrap(),
            ordinal
        );
        assert_eq!(
            crate::catalog::playlists(&host)
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(copy_hash(&native, None).unwrap(), source_before);
    }
}

/// Compare a native copied playlist with the selected local library.
/// Results are review candidates, never independently verified identities.
pub fn review_candidates(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: &str,
    catalog: &Path,
) -> Result<Value, String> {
    let native = inspect(source, mode, Some(playlist))?;
    let list = native
        .get("selected_playlist")
        .ok_or("Native schema or playlist not qualified for candidate review")?;
    let members = list["members"].as_array().ok_or("Membership unavailable")?;
    let library = crate::catalog::library_metadata(catalog)?;
    let host_experimental =
        library["RockDock ITL Metadata Fidelity Verified"].as_bool() == Some(false);
    let library_pid = library["Library Persistent ID"].as_str().unwrap_or("");
    let pids: BTreeSet<String> = members
        .iter()
        .filter_map(|m| m["host_pid_candidate"].as_str().map(str::to_owned))
        .collect();
    let candidates = crate::catalog::native_pid_candidates(catalog, &pids)?;
    let mut rows = Vec::new();
    let mut exact = 0usize;
    let mut unresolved = 0usize;
    let mut planned = Vec::new();
    for m in members {
        let mut row = m.clone();
        let candidate = m["host_pid_candidate"]
            .as_str()
            .and_then(|p| candidates.get(p));
        let status = if m["native_library_song_candidate"] != true {
            "not_local_library_song"
        } else if m["host_pid_candidate"].is_null() {
            "no_host_pid"
        } else {
            match candidate.map(Vec::as_slice) {
                None | Some([]) => "host_pid_absent",
                Some([(_, raw)]) if raw["RockDock Temporary Removal Candidate"] == true => {
                    "host_track_removed"
                }
                Some([(id, raw)]) => {
                    row["host_track_id"] = json!(id);
                    row["host_title"] = json!(raw["Name"]);
                    row["host_artist"] = json!(raw["Artist"]);
                    row["host_album"] = json!(raw["Album"]);
                    let titles = raw["Name"]
                        .as_str()
                        .zip(m["title"].as_str())
                        .is_some_and(|(a, b)| !a.is_empty() && a == b);
                    let artists = raw["Artist"]
                        .as_str()
                        .zip(m["artist"].as_str())
                        .is_some_and(|(a, b)| !a.is_empty() && a == b);
                    let albums =
                        raw["Album"].as_str().unwrap_or("") == m["album"].as_str().unwrap_or("");
                    let duration = raw["RockDock Metadata Duration Verified"] != false
                        && raw["Total Time"]
                            .as_f64()
                            .zip(m["duration_ms"].as_f64())
                            .is_some_and(|(a, b)| a > 0.0 && b > 0.0 && (a - b).abs() <= 2.0);
                    row["metadata_agrees"] = json!(titles && artists && albums && duration);
                    if titles && artists && albums && duration {
                        let sha = crate::catalog::metadata_sha(raw);
                        row["host_metadata_sha256"] = json!(sha);
                        planned.push(json!([id, sha]));
                        exact += 1;
                        "candidate_agrees"
                    } else {
                        "metadata_mismatch"
                    }
                }
                Some(_) => "ambiguous_host_pid",
            }
        };
        if status != "candidate_agrees" {
            unresolved += 1
        }
        row["review_status"] = json!(status);
        row["mapping_verified"] = json!(false);
        rows.push(row);
    }
    let mut report = json!({"format":"rockdock-native-candidate-review-v1","native_db_sha256":native["db_sha256"],"native_wal_sha256":native["wal_sha256"],
        "native_playlist":list["identity"],"native_db_pid_candidate":native["native_db_pid_candidate"],"host_library_pid":library_pid,
        "pid_namespaces_not_proven":true,"host_experimental_itl":host_experimental,"member_count":members.len(),"matching_candidates":exact,
        "unresolved":unresolved,"rows":rows,"planned_host_members":planned,"mapping_verified":false,"hardware_verified":false,
        "local_import_eligible_after_independent_review":!host_experimental&&!library_pid.is_empty()&&!members.is_empty()&&unresolved==0,
        "sync_enabled":false});
    let token = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&report).map_err(|e| e.to_string())?)
    );
    report["review_token"] = json!(token);
    Ok(report)
}
/// This is *local-only* and requires an explicit affirmative statement that
/// the owner independently checked native order and host identity. No writes
/// to device, ITL, XML or audio. A new local list is created, not replacement.
pub fn import_independently_reviewed(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: &str,
    catalog: &Path,
    token: &str,
    name: &str,
    confirmed: bool,
) -> Result<usize, String> {
    if !confirmed {
        return Err("Independent review not confirmed".into());
    }
    let report = review_candidates(source, mode, playlist, catalog)?;
    if report["review_token"].as_str() != Some(token) {
        return Err("Review changed; refresh before importing".into());
    }
    if report["local_import_eligible_after_independent_review"] != true {
        return Err("Unresolved identity or unverified source library; import blocked".into());
    }
    let items = report["planned_host_members"]
        .as_array()
        .ok_or("Missing reviewed members")?
        .iter()
        .map(|v| {
            Ok::<_, String>((
                v[0].as_str().ok_or("Missing host ID")?.to_owned(),
                v[1].as_str().ok_or("Missing host fingerprint")?.to_owned(),
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;
    crate::catalog::import_reviewed_local(
        catalog,
        name,
        token,
        report["host_library_pid"]
            .as_str()
            .ok_or("Host library identity missing")?,
        &items,
    )
}

/// Compare two independently supplied copied Music snapshots with the currently
/// selected local catalog. Never writes even to the host. Matching candidates
/// are not certified identities; no absent candidate is a permission to copy.
pub fn preview_two_device_route(
    ipad: &Path,
    ipad_mode: SnapshotMode<'_>,
    ipad_playlist: &str,
    ipod: &Path,
    ipod_mode: SnapshotMode<'_>,
    catalog: &Path,
) -> Result<Value, String> {
    let source = review_candidates(ipad, ipad_mode, ipad_playlist, catalog)?;
    let target = inspect_internal(ipod, ipod_mode, None, true)?;
    if target["status"] != "experimental_readonly" {
        return Err("Target Music schema not qualified for copied inventory review".into());
    }
    if source["native_db_sha256"] == target["db_sha256"]
        && source["native_wal_sha256"] == target["wal_sha256"]
    {
        return Err("Source and target copies are identical; distinct devices required".into());
    }
    let source_db = source["native_db_pid_candidate"].as_str();
    let target_db = target["native_db_pid_candidate"].as_str();
    let distinct_db_candidates =
        source_db.is_some() && target_db.is_some() && source_db != target_db;
    let inventory = target["target_inventory"]
        .as_array()
        .ok_or("Missing target inventory")?;
    let mut target_by_pid: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut without_pid = 0;
    for item in inventory {
        if item["native_library_song_candidate"] != true {
            continue;
        }
        if let Some(pid) = item["host_pid_candidate"].as_str() {
            target_by_pid.entry(pid).or_default().push(item);
        } else {
            without_pid += 1;
        }
    }
    let members = source["rows"]
        .as_array()
        .ok_or("Missing source review rows")?;
    let mut rows = Vec::with_capacity(members.len());
    let mut present = 0;
    let mut unmatched = BTreeSet::new();
    let mut blocked = 0;
    let mut seen_unmatched = BTreeSet::new();
    let mut possible_bytes = 0u64;
    let mut missing_size = 0usize;
    for member in members {
        let mut row = member.clone();
        let candidate_pid = member["host_pid_candidate"].as_str().unwrap_or("");
        let status = if member["review_status"] != "candidate_agrees" {
            "source_identity_unresolved"
        } else {
            match target_by_pid.get(candidate_pid).map(Vec::as_slice) {
                Some([item]) => {
                    let metadata_agrees = ["title", "artist", "album"]
                        .iter()
                        .all(|key| member[*key] == item[*key])
                        && member["duration_ms"]
                            .as_f64()
                            .zip(item["duration_ms"].as_f64())
                            .is_some_and(|(a, b)| a > 0.0 && b > 0.0 && (a - b).abs() <= 2.0);
                    row["target_native_item_pid"] = item["native_item_pid"].clone();
                    if metadata_agrees {
                        present += 1;
                        "already_present_candidate"
                    } else {
                        "target_metadata_mismatch"
                    }
                }
                Some(_) => "target_identity_ambiguous",
                None if without_pid > 0 => "target_unmapped_inventory",
                None => {
                    unmatched.insert(candidate_pid.to_owned());
                    if seen_unmatched.insert(candidate_pid) {
                        if let Some(size) = member["size"].as_u64() {
                            possible_bytes = possible_bytes
                                .checked_add(size)
                                .ok_or("Transfer size overflow")?;
                        } else {
                            missing_size += 1;
                        }
                    }
                    "not_observed_candidate"
                }
            }
        };
        if !matches!(
            status,
            "already_present_candidate" | "not_observed_candidate"
        ) {
            blocked += 1;
        }
        row["target_review_status"] = json!(status);
        rows.push(row);
    }
    let source_name = source["native_playlist"]["name"]
        .as_str()
        .ok_or("Source list name unavailable")?;
    let conflicts = target["containers"]
        .as_array()
        .ok_or("Missing target lists")?
        .iter()
        .filter(|c| {
            c["name"]
                .as_str()
                .is_some_and(|n| n.trim().to_lowercase() == source_name.trim().to_lowercase())
                || source["native_playlist"]["sync_pid_candidate"]
                    .as_str()
                    .is_some_and(|p| c["sync_pid_candidate"].as_str() == Some(p))
        })
        .cloned()
        .collect::<Vec<_>>();
    let mut report = json!({
        "format":"rockdock-two-copy-route-preview-v1",
        "source_review_token":source["review_token"],"source_playlist":source["native_playlist"],
        "target_db_sha256":target["db_sha256"],"target_wal_sha256":target["wal_sha256"],
        "target_db_pid_candidate":target["native_db_pid_candidate"],"distinct_db_candidates":distinct_db_candidates,
        "host_library_pid":source["host_library_pid"],
        "member_count":members.len(),"already_present_occurrences":present,
        "not_observed_distinct_candidates":unmatched.len(),"possible_source_bytes":possible_bytes,
        "not_observed_unknown_source_size":missing_size,"target_capacity_verified":false,
        "blocked_occurrences":blocked,"target_unmapped_local_songs":without_pid,"target_playlist_conflicts":conflicts,
        "rows":rows,"hardware_verified":false,"mapping_verified":false,"sync_enabled":false,"write_enabled":false,
        "read_only":true,"preview_complete_candidates":distinct_db_candidates && blocked==0 && conflicts.is_empty()
            && source["local_import_eligible_after_independent_review"]==true
    });
    let digest = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&report).map_err(|e| e.to_string())?)
    );
    report["preview_token"] = json!(digest);
    Ok(report)
}

// An explicitly owned ITL is still experimental. Unlike the generic SQLite
// overlay import, this route maps directly to the ownership-checked native
// graph and uses the existing transactional native CreatePlaylist operation.
/// Preview an ordinary playlist into a selected *owned* editable ITL. The
/// exact current index revision, source DB/WAL, ownership marker, requested
/// name and ordered host PIDs/IDs form the review token. No automatic identity
/// verification is implied by matching metadata.
pub fn review_owned_itl_playlist(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: &str,
    destination: &Path,
    expected_destination_sha: &str,
    name: &str,
) -> Result<Value, String> {
    crate::itl_constructor::checked_label(name)?;
    let revision = crate::itl_constructor::owned_native_revision(destination)?;
    if revision.sha256 != expected_destination_sha {
        return Err("Destination ITL revision changed; reload before review".into());
    }
    let native = inspect(source, mode, Some(playlist))?;
    let list = native
        .get("selected_playlist")
        .ok_or("Native schema or selected playlist not qualified")?;
    let members = list["members"]
        .as_array()
        .ok_or("Missing native playlist members")?;
    let library = &revision.projection;
    let library_pid = library["Library Persistent ID"]
        .as_str()
        .filter(|v| {
            v.len() == 16 && v.bytes().all(|b| b.is_ascii_hexdigit()) && *v != "0000000000000000"
        })
        .ok_or("Owned ITL library identity missing")?;
    let mut by_pid: BTreeMap<String, Vec<(u32, &Value)>> = BTreeMap::new();
    let mut seen_ids = BTreeSet::new();
    for raw in library["Tracks"]
        .as_object()
        .ok_or("Missing owned ITL tracks")?
        .values()
    {
        let id = raw["Track ID"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n != 0)
            .ok_or("Invalid native host track ID")?;
        if !seen_ids.insert(id) {
            return Err("Duplicate native host numeric track ID".into());
        }
        if let Some(pid) = raw["Persistent ID"].as_str().filter(|v| {
            v.len() == 16 && v.bytes().all(|b| b.is_ascii_hexdigit()) && *v != "0000000000000000"
        }) {
            by_pid
                .entry(pid.to_ascii_uppercase())
                .or_default()
                .push((id, raw));
        }
    }
    let wanted = name.trim().to_lowercase();
    let source_list_pid = list["identity"]["sync_pid_candidate"].as_str();
    let conflicts = library["Playlists"]
        .as_array()
        .ok_or("Missing owned ITL lists")?
        .iter()
        .filter(|p| {
            p["Name"]
                .as_str()
                .is_some_and(|n| n.trim().to_lowercase() == wanted)
                || source_list_pid.is_some_and(|source_pid| {
                    p["Playlist Persistent ID"]
                        .as_str()
                        .is_some_and(|host_pid| host_pid.eq_ignore_ascii_case(source_pid))
                })
        })
        .map(|p| json!({"name":p["Name"],"host_playlist_pid":p["Playlist Persistent ID"]}))
        .collect::<Vec<_>>();
    let mut rows = Vec::with_capacity(members.len());
    let mut planned = Vec::with_capacity(members.len());
    let mut exact = 0usize;
    for m in members {
        let mut row = m.clone();
        let source_pid = m["host_pid_candidate"].as_str();
        let status = if m["native_library_song_candidate"] != true {
            "not_local_library_song"
        } else if let Some(pid) = source_pid {
            match by_pid.get(&pid.to_ascii_uppercase()).map(Vec::as_slice) {
                Some([(id, raw)]) => {
                    row["host_track_id"] = json!(id.to_string());
                    row["host_title"] = raw["Name"].clone();
                    row["host_artist"] = raw["Artist"].clone();
                    row["host_album"] = raw["Album"].clone();
                    let title = raw["Name"]
                        .as_str()
                        .zip(m["title"].as_str())
                        .is_some_and(|(a, b)| !a.is_empty() && a == b);
                    let artist = raw["Artist"]
                        .as_str()
                        .zip(m["artist"].as_str())
                        .is_some_and(|(a, b)| !a.is_empty() && a == b);
                    let album =
                        raw["Album"].as_str().unwrap_or("") == m["album"].as_str().unwrap_or("");
                    let duration = raw["RockDock Metadata Duration Verified"] != false
                        && raw["Total Time"]
                            .as_f64()
                            .zip(m["duration_ms"].as_f64())
                            .is_some_and(|(a, b)| a > 0.0 && b > 0.0 && (a - b).abs() <= 2.0);
                    if title && artist && album && duration {
                        let fingerprint = crate::catalog::metadata_sha(raw);
                        row["host_metadata_sha256"] = json!(fingerprint);
                        planned.push(json!({"id":id,"persistent_id":pid.to_ascii_uppercase(),"metadata_sha256":fingerprint}));
                        exact += 1;
                        "candidate_agrees"
                    } else {
                        "metadata_mismatch"
                    }
                }
                Some(_) => "ambiguous_host_pid",
                None => "host_pid_absent",
            }
        } else {
            "no_host_pid"
        };
        row["review_status"] = json!(status);
        row["mapping_verified"] = json!(false);
        rows.push(row);
    }
    let unresolved = members.len() - exact;
    let canonical = revision
        .source
        .to_str()
        .ok_or("Destination ITL path must be UTF-8")?;
    let mut report = json!({"format":"rockdock-owned-itl-ios-review-v1","native_db_sha256":native["db_sha256"],"native_wal_sha256":native["wal_sha256"],
        "native_playlist":list["identity"],"native_db_pid_candidate":native["native_db_pid_candidate"],
        "destination_itl":canonical,"destination_sha256":revision.sha256,"destination_owner_marker_sha256":revision.marker_sha256,
        "host_library_pid":library_pid,"requested_name":name,"member_count":members.len(),"matching_candidates":exact,"unresolved":unresolved,
        "rows":rows,"planned_host_members":planned,"playlist_conflicts":conflicts,
        "host_owned_itl":true,"host_experimental_itl":true,"mapping_verified":false,"hardware_verified":false,
        "local_import_eligible_after_independent_review":!members.is_empty()&&unresolved==0&&conflicts.is_empty(),"sync_enabled":false});
    report["review_token"] = json!(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&report).map_err(|e| e.to_string())?)
    ));
    Ok(report)
}

/// Explicit independent review only. Rebuild all matching evidence from the
/// copied DB/WAL and destination ITL; then use the marker/hash-bound native
/// transaction, which creates a verified previous-revision backup and never
/// writes audio, the copied Music database or an Apple device.
pub fn import_reviewed_owned_itl_playlist(
    source: &Path,
    mode: SnapshotMode<'_>,
    playlist: &str,
    destination: &Path,
    expected_destination_sha: &str,
    name: &str,
    token: &str,
    confirmed: bool,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Value, String> {
    use std::sync::atomic::Ordering;
    if !confirmed {
        return Err("Independent identity/order review not confirmed".into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Native playlist import cancelled".into());
    }

    let report = review_owned_itl_playlist(
        source,
        mode,
        playlist,
        destination,
        expected_destination_sha,
        name,
    )?;
    if report["review_token"].as_str() != Some(token) {
        return Err("Review changed; preview again".into());
    }
    if report["local_import_eligible_after_independent_review"] != true {
        return Err("Unresolved identity or playlist collision; native import refused".into());
    }
    // Revalidate the supplied snapshot bytes just before the host transaction.
    if fs::symlink_metadata(sibling(source, "-journal")).is_ok() {
        return Err("Source rollback journal appeared; preview again".into());
    }
    if report["native_db_sha256"].as_str() != Some(copy_hash(source, None)?.0.as_str()) {
        return Err("Source database changed; preview again".into());
    }
    match mode {
        SnapshotMode::WithWal(wal)
            if report["native_wal_sha256"].as_str() != Some(copy_hash(wal, None)?.0.as_str()) =>
        {
            return Err("Source WAL changed; preview again".into());
        }
        SnapshotMode::ConfirmedCheckpointed
            if fs::symlink_metadata(sibling(source, "-wal")).is_ok() =>
        {
            return Err("New source WAL; preview again".into());
        }
        _ => {}
    }
    let members = report["planned_host_members"]
        .as_array()
        .ok_or("Missing reviewed members")?
        .iter()
        .map(|v| {
            v["id"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or("Invalid reviewed member ID".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let path = Path::new(
        report["destination_itl"]
            .as_str()
            .ok_or("Missing reviewed destination path")?,
    );
    if cancel.load(Ordering::Relaxed) {
        return Err("Native playlist import cancelled before commit".into());
    }
    let mut result = crate::itl_constructor::edit_native_candidate(
        path,
        expected_destination_sha,
        crate::itl_constructor::NativeEdit::CreatePlaylist {
            name: name.to_owned(),
            members,
        },
    )?;
    result["source_review_token"] = json!(token);
    result["source_untouched"] = json!(true);
    result["physical_sync_enabled"] = json!(false);
    Ok(result)
}
