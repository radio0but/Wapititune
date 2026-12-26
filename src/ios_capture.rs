// SPDX-License-Identifier: AGPL-3.0-only
//! Bounded copied-Music snapshot acquisition. This module itself contains no
//! USB operations. Only the optional trusted-AFC laboratory adapter provides
//! a real file source, and only after separately authorized existing trust.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
};

const MAX_TOTAL: u64 = 512 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicFile {
    Database,
    Wal,
    Shm,
}
impl MusicFile {
    pub fn basename(self) -> &'static str {
        match self {
            Self::Database => "MediaLibrary.sqlitedb",
            Self::Wal => "MediaLibrary.sqlitedb-wal",
            Self::Shm => "MediaLibrary.sqlitedb-shm",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStamp {
    pub size: u64,
    pub modified: u64,
    pub created: u64,
}

/// No arbitrary remote paths. SHM can be stat'ed but is never read.
pub trait MusicReadOnlySource {
    fn identity(&mut self) -> Result<String, String>;
    fn stat(&mut self, file: MusicFile) -> Result<Option<FileStamp>, String>;
    fn read_music(&mut self, file: MusicFile, output: &mut dyn Write) -> Result<(), String>;
}
struct DigestSink<'a> {
    file: Option<&'a mut File>,
    limit: u64,
    bytes: u64,
    hash: Sha256,
}
impl Write for DigestSink<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let next = self
            .bytes
            .checked_add(buf.len() as u64)
            .ok_or_else(|| io::Error::other("Music snapshot size overflow"))?;
        if next > self.limit {
            return Err(io::Error::other(
                "Music snapshot size exceeded declared size",
            ));
        }
        if let Some(file) = self.file.as_mut() {
            file.write_all(buf)?;
        }
        self.hash.update(buf);
        self.bytes = next;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if let Some(file) = self.file.as_mut() {
            file.flush()?
        }
        Ok(())
    }
}
fn stamps(source: &mut dyn MusicReadOnlySource) -> Result<[Option<FileStamp>; 3], String> {
    Ok([
        source.stat(MusicFile::Database)?,
        source.stat(MusicFile::Wal)?,
        source.stat(MusicFile::Shm)?,
    ])
}
fn digest_read(
    source: &mut dyn MusicReadOnlySource,
    kind: MusicFile,
    stamp: &FileStamp,
    file: Option<&mut File>,
) -> Result<String, String> {
    let mut sink = DigestSink {
        file,
        limit: stamp.size,
        bytes: 0,
        hash: Sha256::new(),
    };
    source.read_music(kind, &mut sink)?;
    sink.flush().map_err(|e| e.to_string())?;
    if sink.bytes != stamp.size {
        return Err("Music file ended before declared length; retry later".into());
    }
    Ok(format!("{:x}", sink.hash.finalize()))
}
fn new_file(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| e.to_string())
}
/// Explicitly selected source identity and consent, two matching copies and
/// stable file stamps; writes only a *new local* private destination.
/// Unknown schema is reported but never interpreted as native playlist data.
/// Missing WAL is intentionally refused: absence is not checkpoint evidence.
pub fn capture_new(
    source: &mut dyn MusicReadOnlySource,
    expected_identity: &str,
    confirmed_existing_trust_and_read_only: bool,
    output: &Path,
) -> Result<Value, String> {
    if !confirmed_existing_trust_and_read_only {
        return Err("Explicit read-only capture consent required".into());
    }
    if expected_identity.len() != 64 || !expected_identity.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid selected device fingerprint".into());
    }
    if source.identity()? != expected_identity {
        return Err("Selected device changed or disconnected".into());
    }
    let initial = stamps(source)?;
    let database = initial[0].as_ref().ok_or("Music database unavailable")?;
    let wal = initial[1]
        .as_ref()
        .ok_or("WAL unavailable; no automatic checkpoint assumption")?;
    if database.size == 0
        || database
            .size
            .checked_add(wal.size)
            .is_none_or(|n| n > MAX_TOTAL)
    {
        return Err("Music snapshot exceeds 512 MiB or is empty".into());
    }
    fs::DirBuilder::new()
        .mode(0o700)
        .create(output)
        .map_err(|e| e.to_string())?;
    let result = (|| {
        let db_path = output.join(MusicFile::Database.basename());
        let wal_path = output.join(MusicFile::Wal.basename());
        let mut db_file = new_file(&db_path)?;
        let mut wal_file = new_file(&wal_path)?;
        let db_sha = digest_read(source, MusicFile::Database, database, Some(&mut db_file))?;
        let wal_sha = digest_read(source, MusicFile::Wal, wal, Some(&mut wal_file))?;
        db_file.sync_all().map_err(|e| e.to_string())?;
        wal_file.sync_all().map_err(|e| e.to_string())?;
        drop((db_file, wal_file));
        if source.identity()? != expected_identity || stamps(source)? != initial {
            return Err("Music files or selected identity changed during first read".into());
        }
        // Independent second reads feed only the bounded hash sink.
        if digest_read(source, MusicFile::Database, database, None)? != db_sha
            || digest_read(source, MusicFile::Wal, wal, None)? != wal_sha
        {
            return Err("Music snapshot byte digests changed between reads".into());
        }
        if source.identity()? != expected_identity || stamps(source)? != initial {
            return Err("Music files or selected identity changed during verification".into());
        }
        let inspected = crate::ios_snapshot::inspect(
            &db_path,
            crate::ios_snapshot::SnapshotMode::WithWal(&wal_path),
            None,
        )?;
        if inspected["db_sha256"] != db_sha || inspected["wal_sha256"] != wal_sha {
            return Err("Local copied database digest mismatch".into());
        }
        let report = json!({
            "format":"rockdock-consistent-music-copy-v1","database":MusicFile::Database.basename(),"wal":MusicFile::Wal.basename(),
            "db_sha256":db_sha,"wal_sha256":wal_sha,"db_bytes":database.size,"wal_bytes":wal.size,
            "shm_content_copied":false,"independent_reads_agreed":true,"source_stat_stable":true,
            "schema_status":inspected["status"],"schema_version":inspected["user_version"],
            "schema_fingerprint":inspected["schema_fingerprint"],"missing_fields":inspected["missing_fields"],
            "source_pairing_changed":false,"remote_writes":false,"hardware_verified":false,
            "native_playlist_import_eligible":false,"physical_sync_enabled":false
        });
        let mut manifest = new_file(&output.join("VERIFIED_COPY.json"))?;
        serde_json::to_writer_pretty(&mut manifest, &report).map_err(|e| e.to_string())?;
        manifest.sync_all().map_err(|e| e.to_string())?;
        File::open(output)
            .and_then(|dir| dir.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(report)
    })();
    if result.is_err() {
        // The directory was created by this call; never clean an existing destination.
        let _ = fs::remove_dir_all(output);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Db;
    use std::{collections::BTreeMap, path::PathBuf};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            loop {
                let root = std::env::temp_dir().join(format!(
                    "wapiti-capture-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                ));
                match fs::DirBuilder::new().mode(0o700).create(&root) {
                    Ok(()) => return Self(root),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    struct Mock {
        files: BTreeMap<String, Vec<u8>>,
        reads: Vec<MusicFile>,
        changed_bytes: bool,
        changed_stamp: bool,
        disconnected: bool,
        identities: usize,
        oversize: bool,
    }
    impl MusicReadOnlySource for Mock {
        fn identity(&mut self) -> Result<String, String> {
            self.identities += 1;
            if self.disconnected && self.identities > 1 {
                return Err("Disconnected".into());
            }
            Ok("a".repeat(64))
        }
        fn stat(&mut self, file: MusicFile) -> Result<Option<FileStamp>, String> {
            Ok(self.files.get(file.basename()).map(|bytes| FileStamp {
                size: if self.oversize {
                    MAX_TOTAL
                } else {
                    bytes.len() as u64
                },
                modified: if self.changed_stamp && !self.reads.is_empty() {
                    2
                } else {
                    1
                },
                created: 1,
            }))
        }
        fn read_music(&mut self, file: MusicFile, output: &mut dyn Write) -> Result<(), String> {
            assert_ne!(file, MusicFile::Shm);
            let repeated = self.reads.contains(&file);
            self.reads.push(file);
            let mut bytes = self
                .files
                .get(file.basename())
                .ok_or("Missing mock file")?
                .clone();
            if repeated && self.changed_bytes && !bytes.is_empty() {
                bytes[0] ^= 1;
            }
            output.write_all(&bytes).map_err(|e| e.to_string())
        }
    }
    fn mock(t: &Temp) -> Mock {
        let p = t.0.join("input.sqlite");
        let db = Db::open(&p, 6).unwrap();
        db.exec("PRAGMA journal_mode=WAL").unwrap();
        db.exec("PRAGMA wal_autocheckpoint=0").unwrap();
        db.exec("CREATE TABLE synthetic_only(i INTEGER)").unwrap();
        db.exec("PRAGMA user_version=1500000").unwrap();
        db.exec("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
        db.exec("INSERT INTO synthetic_only VALUES(1)").unwrap();
        let mut wal = p.as_os_str().to_os_string();
        wal.push("-wal");
        let files = BTreeMap::from([
            (MusicFile::Database.basename().into(), fs::read(&p).unwrap()),
            (
                MusicFile::Wal.basename().into(),
                fs::read(PathBuf::from(wal)).unwrap(),
            ),
            (MusicFile::Shm.basename().into(), vec![0; 16]),
        ]);
        Mock {
            files,
            reads: Vec::new(),
            changed_bytes: false,
            changed_stamp: false,
            disconnected: false,
            identities: 0,
            oversize: false,
        }
    }
    #[test]
    fn capture_requires_consent_and_two_matching_reads_without_shm_or_schema_guess() {
        let t = Temp::new();
        let mut source = mock(&t);
        let output = t.0.join("captured");
        assert!(capture_new(&mut source, &"a".repeat(64), false, &output).is_err());
        assert_eq!(source.identities, 0);
        assert!(capture_new(&mut source, &"b".repeat(64), true, &output).is_err());
        assert!(!output.exists());
        let report = capture_new(&mut source, &"a".repeat(64), true, &output).unwrap();
        assert_eq!(
            source.reads,
            [
                MusicFile::Database,
                MusicFile::Wal,
                MusicFile::Database,
                MusicFile::Wal
            ]
        );
        assert_eq!(report["schema_status"], "unsupported_schema");
        assert_eq!(report["native_playlist_import_eligible"], false);
        assert_eq!(report["remote_writes"], false);
        assert!(output.join("VERIFIED_COPY.json").exists());
        assert!(!output.join(MusicFile::Shm.basename()).exists());
        assert!(capture_new(&mut source, &"a".repeat(64), true, &output).is_err());
        assert!(output.join("VERIFIED_COPY.json").exists());
    }
    #[test]
    fn capture_fails_closed_on_changes_disconnection_missing_wal_and_size_limit() {
        for mode in 0..6 {
            let t = Temp::new();
            let output = t.0.join("capture");
            let mut m = mock(&t);
            match mode {
                0 => m.changed_bytes = true,
                1 => m.changed_stamp = true,
                2 => m.disconnected = true,
                3 => {
                    m.files.remove(MusicFile::Wal.basename());
                }
                4 => m.oversize = true,
                5 => {
                    m.files.get_mut(MusicFile::Wal.basename()).unwrap().pop();
                }
                _ => unreachable!(),
            }
            assert!(
                capture_new(&mut m, &"a".repeat(64), true, &output).is_err(),
                "mode {mode}"
            );
            assert!(!output.exists(), "mode {mode}");
        }
    }
}
