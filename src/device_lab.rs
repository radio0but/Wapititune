// SPDX-License-Identifier: AGPL-3.0-only
//! Deliberately fictional device adapter. Never speaks USB, AFC, ATC or
//! Apple protocols. Operates only in newly created marked LAB directories
//! using caller-supplied synthetic payload bytes, not real device paths.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
const MARKER: &str = "ROCKDOCK_SIMULATED_DEVICE_V1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabTrack {
    pub host_id: String,
    pub device_id: String,
    pub size: u64,
    pub sha256: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabPlaylist {
    pub id: String,
    pub title: String,
    pub members: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabState {
    pub device_id: String,
    pub revision: u64,
    pub capacity: u64,
    pub tracks: BTreeMap<String, LabTrack>,
    pub playlists: BTreeMap<String, LabPlaylist>,
    pub last_transaction: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabPlan {
    pub transaction: String,
    pub device_id: String,
    pub revision: u64,
    pub base_digest: String,
    pub new_tracks: Vec<LabTrack>,
    pub playlist: LabPlaylist,
    pub bytes_to_transfer: u64,
    pub free_before: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Journal {
    plan: LabPlan,
}
#[derive(Default, Clone, Copy)]
pub struct Interrupt {
    pub after_staged: Option<usize>,
    pub after_published: Option<usize>,
    pub after_commit: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Interrupted(&'static str),
    Committed,
    AlreadyCommitted,
}
pub struct Lab {
    root: PathBuf,
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn serialized<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}
fn safe_id(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 128
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn read_regular(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| e.to_string())?;
    let m = f.metadata().map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > max {
        return Err("Invalid lab file or size limit".into());
    }
    let mut bytes = Vec::new();
    f.take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > max {
        return Err("Lab file size limit".into());
    }
    Ok(bytes)
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())
}
fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid lab state path")?;
    let mut temp = None;
    let bytes = serialized(value)?;
    for n in 0..100 {
        let p = parent.join(format!(".lab-write-{}-{n}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&p)
        {
            Ok(f) => {
                temp = Some((p, f));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let (p, mut f) = temp.ok_or("Unable to stage lab state")?;
    let result = (|| {
        f.write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
        drop(f);
        fs::rename(&p, path).map_err(|e| e.to_string())?;
        fs::File::open(parent)
            .and_then(|d| d.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    })();
    let _ = fs::remove_file(p);
    result
}
fn read_json<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&read_regular(path, 16 * 1024 * 1024)?).map_err(|e| e.to_string())
}
fn real_dir(path: &Path) -> Result<(), String> {
    let m = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !m.is_dir() || m.file_type().is_symlink() {
        return Err("Lab directory must be a real private directory".into());
    }
    Ok(())
}
fn expected_id(device: &str, host: &str) -> String {
    format!(
        "LAB-{}",
        &digest(format!("{device}\0{host}").as_bytes())[..24]
    )
}
fn used(state: &LabState) -> Result<u64, String> {
    state.tracks.values().try_fold(0u64, |sum, t| {
        sum.checked_add(t.size)
            .ok_or("Lab byte count overflow".to_owned())
    })
}
fn verify_payload(path: &Path, t: &LabTrack) -> Result<(), String> {
    // Lab payloads are deliberately bounded synthetic bytes.
    if t.size > 16 * 1024 * 1024 {
        return Err("Lab payload exceeds 16 MiB".into());
    }
    let bytes = read_regular(path, t.size)?;
    if bytes.len() as u64 != t.size || digest(&bytes) != t.sha256 {
        return Err(format!("Lab verification failed for {}", t.device_id));
    }
    Ok(())
}
fn check_state(root: &Path, state: &LabState) -> Result<(), String> {
    if !safe_id(&state.device_id) {
        return Err("Invalid lab device ID".into());
    }
    let mut hosts = BTreeSet::new();
    if used(state)? > state.capacity {
        return Err("Lab capacity exceeded".into());
    }
    for (id, t) in &state.tracks {
        if !safe_id(id) || id != &t.device_id || !safe_id(&t.host_id) || !hosts.insert(&t.host_id) {
            return Err("Lab identity collision".into());
        }
        verify_payload(&root.join("media").join(id), t)?;
    }
    for (id, p) in &state.playlists {
        if !safe_id(id)
            || id != &p.id
            || p.members
                .iter()
                .any(|member| !state.tracks.contains_key(member))
        {
            return Err("Invalid lab playlist reference".into());
        }
    }
    Ok(())
}
impl Lab {
    /// Creates a new marked test-only directory. Never opens an existing
    /// physical mount or general purpose directory for writes.
    pub fn create(path: &Path, device_id: &str, capacity: u64) -> Result<Self, String> {
        if !safe_id(device_id) || capacity == 0 {
            return Err("Invalid lab identity or capacity".into());
        }
        fs::DirBuilder::new()
            .mode(0o700)
            .create(path)
            .map_err(|e| e.to_string())?;
        let state = LabState {
            device_id: device_id.into(),
            revision: 0,
            capacity,
            tracks: BTreeMap::new(),
            playlists: BTreeMap::new(),
            last_transaction: None,
        };
        let result = (|| {
            write_new(&path.join("LAB_ONLY"), MARKER.as_bytes())?;
            fs::DirBuilder::new()
                .mode(0o700)
                .create(path.join("media"))
                .map_err(|e| e.to_string())?;
            write_new(&path.join("state.json"), &serialized(&state)?)?;
            Self::open(path)
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(path);
        }
        result
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        real_dir(path)?;
        let root = path.canonicalize().map_err(|e| e.to_string())?;
        if read_regular(&root.join("LAB_ONLY"), 64)? != MARKER.as_bytes() {
            return Err("Not a RockDock lab-only directory".into());
        }
        real_dir(&root.join("media"))?;
        let lab = Self { root };
        let state = lab.state()?;
        check_state(&lab.root, &state)?;
        Ok(lab)
    }
    pub fn state(&self) -> Result<LabState, String> {
        read_json(&self.root.join("state.json"))
    }
    /// Copy an independently verified, quiescent *synthetic* lab into a
    /// new private lab directory. No existing directory is opened for writes,
    /// no physical device paths, and no live-device restore operation.
    pub fn backup_to(&self, destination: &Path) -> Result<serde_json::Value,String> {
        let source = Lab::open(&self.root)?;
        let state = source.state()?;
        // A journal or unknown media path means the simulated device was not
        // quiescent. Do not present a partial backup as restorable.
        let verify_quiescent = || -> Result<(),String> {
            if fs::symlink_metadata(source.root.join("journal.json")).is_ok() {
                return Err("Pending lab journal; backup refused".into());
            }
            for entry in fs::read_dir(&source.root).map_err(|e|e.to_string())? {
                let name=entry.map_err(|e|e.to_string())?.file_name();
                if name!="LAB_ONLY" && name!="state.json" && name!="media" {
                    return Err("Unexpected lab files; backup refused".into());
                }
            }
            let mut media_names=BTreeSet::new();
            for entry in fs::read_dir(source.root.join("media")).map_err(|e|e.to_string())? {
                let name=entry.map_err(|e|e.to_string())?.file_name().into_string().map_err(|_|"Non-UTF-8 lab path")?;
                media_names.insert(name);
            }
            if media_names!=state.tracks.keys().cloned().collect::<BTreeSet<_>>() {
                return Err("Media inventory differs from backup manifest".into());
            }
            check_state(&source.root,&state)?;
            if source.state()?!=state {
                return Err("Lab state changed during backup".into());
            }
            Ok(())
        };
        verify_quiescent()?;
        // Destination must live beside, not inside, the source lab.
        let parent=destination.parent().ok_or("Invalid backup destination")?.canonicalize().map_err(|e|e.to_string())?;
        if parent.starts_with(&source.root) {
            return Err("Backup must be outside source lab".into());
        }
        let target=Lab::create(destination,&state.device_id,state.capacity)?;
        let result=(||{
            for (id, track) in &state.tracks {
                let bytes=read_regular(&source.root.join("media").join(id),track.size)?;
                if bytes.len() as u64!=track.size||digest(&bytes)!=track.sha256 {
                    return Err("Source payload changed; backup refused".into());
                }
                write_new(&target.root.join("media").join(id),&bytes)?;
            }
            verify_quiescent()?;
            write_json_atomic(&target.root.join("state.json"),&state)?;
            let reopened=Lab::open(destination)?;
            if reopened.state()?!=state{return Err("Backup state readback mismatch".into())}
            Ok(serde_json::json!({"lab_only":true,"physical_device_access":false,"backup_state_sha256":digest(&serialized(&state)?),
                "verified_tracks":state.tracks.len(),"verified_playlists":state.playlists.len(),"revision":state.revision,
                "used":used(&state)?,"restore_validated_on_physical_device":false}))
        })();
        // A failed target is not advertised as a valid backup. This is the
        // private directory freshly created above, never a pre-existing path.
        if result.is_err(){let _=fs::remove_dir_all(&target.root);}
        result
    }

    pub fn plan(
        &self,
        playlist_id: &str,
        title: &str,
        host_members: &[String],
        payloads: &BTreeMap<String, Vec<u8>>,
    ) -> Result<LabPlan, String> {
        if !safe_id(playlist_id) || title.trim().is_empty() {
            return Err("Invalid lab playlist name or ID".into());
        }
        let state = self.state()?;
        check_state(&self.root, &state)?;
        let mut by_host: BTreeMap<String, LabTrack> = state
            .tracks
            .values()
            .map(|t| (t.host_id.clone(), t.clone()))
            .collect();
        let mut planned = BTreeMap::new();
        let mut members = Vec::new();
        for host in host_members {
            if !safe_id(host) {
                return Err("Invalid host identity".into());
            }
            let bytes = payloads.get(host).ok_or("Missing lab source payload")?;
            if bytes.len() > 16 * 1024 * 1024 {
                return Err("Synthetic payload too large".into());
            }
            let sha = digest(bytes);
            if let Some(t) = by_host.get(host) {
                if sha != t.sha256 || bytes.len() as u64 != t.size {
                    return Err(format!("Host identity collision or changed data: {host}"));
                }
                members.push(t.device_id.clone());
                continue;
            }
            let id = expected_id(&state.device_id, host);
            if state.tracks.contains_key(&id) || planned.contains_key(&id) {
                return Err("Simulated persistent device ID collision; no overwrite".into());
            }
            let t = LabTrack {
                host_id: host.clone(),
                device_id: id.clone(),
                size: bytes.len() as u64,
                sha256: sha,
            };
            planned.insert(id.clone(), t.clone());
            by_host.insert(host.clone(), t);
            members.push(id);
        }
        let playlist = LabPlaylist {
            id: playlist_id.into(),
            title: title.into(),
            members,
        };
        if let Some(old) = state.playlists.get(playlist_id) {
            if old != &playlist {
                return Err(
                    "Existing target playlist changed; manual conflict review required".into(),
                );
            }
        }
        if state
            .playlists
            .values()
            .any(|p| p.id != playlist.id && p.title == playlist.title)
        {
            return Err("Unrelated target playlist shares the title; no overwrite".into());
        }
        let free = state
            .capacity
            .checked_sub(used(&state)?)
            .ok_or("Insufficient capacity")?;
        let bytes = planned.values().try_fold(0u64, |sum, t| {
            sum.checked_add(t.size)
                .ok_or("Transfer byte count overflow")
        })?;
        if bytes > free {
            return Err(format!(
                "Insufficient capacity: {bytes} needed, {free} available"
            ));
        }
        let mut plan = LabPlan {
            transaction: String::new(),
            device_id: state.device_id.clone(),
            revision: state.revision,
            base_digest: digest(&serialized(&state)?),
            new_tracks: planned.into_values().collect(),
            playlist,
            bytes_to_transfer: bytes,
            free_before: free,
        };
        plan.transaction = digest(&serialized(&plan)?);
        Ok(plan)
    }
    pub fn apply(
        &self,
        plan: &LabPlan,
        payloads: &BTreeMap<String, Vec<u8>>,
        interrupt: Interrupt,
    ) -> Result<Outcome, String> {
        // Reopen/validate marker, media and state every time. No direct USB.
        let _ = Lab::open(&self.root)?;
        let mut signed = plan.clone();
        signed.transaction.clear();
        if digest(&serialized(&signed)?) != plan.transaction {
            return Err("Plan integrity mismatch".into());
        }
        let state = self.state()?;
        if state.device_id != plan.device_id {
            return Err("Plan belongs to different simulated device".into());
        }
        let journal_path = self.root.join("journal.json");
        let stage = self.root.join(format!("stage-{}", &plan.transaction));
        if state.last_transaction.as_deref() == Some(&plan.transaction) {
            if state.playlists.get(&plan.playlist.id) != Some(&plan.playlist) {
                return Err("Committed playlist verification failed".into());
            }
            check_state(&self.root, &state)?;
            if journal_path.exists() {
                let journal: Journal = read_json(&journal_path)?;
                if journal.plan != *plan {
                    return Err("Journal belongs to another transaction".into());
                }
                if stage.exists() {
                    real_dir(&stage)?;
                    fs::remove_dir_all(&stage).map_err(|e| e.to_string())?
                }
                fs::remove_file(&journal_path).map_err(|e| e.to_string())?;
            }
            return Ok(Outcome::AlreadyCommitted);
        }
        if state.revision != plan.revision || digest(&serialized(&state)?) != plan.base_digest {
            return Err("Stale lab plan: device revision changed".into());
        }
        // Reconstruct expected plan to reject forged byte estimates or IDs.
        let mut by_device: BTreeMap<String, String> = state
            .tracks
            .values()
            .map(|t| (t.device_id.clone(), t.host_id.clone()))
            .collect();
        for t in &plan.new_tracks {
            if by_device
                .insert(t.device_id.clone(), t.host_id.clone())
                .is_some()
            {
                return Err("Planned device identity collision".into());
            }
        }
        let host_members = plan
            .playlist
            .members
            .iter()
            .map(|id| {
                by_device
                    .get(id)
                    .cloned()
                    .ok_or("Unresolved planned member")
            })
            .collect::<Result<Vec<_>, _>>()?;
        if self.plan(
            &plan.playlist.id,
            &plan.playlist.title,
            &host_members,
            payloads,
        )? != *plan
        {
            return Err("Plan differs from current verified inputs".into());
        }
        if journal_path.exists() {
            let journal: Journal = read_json(&journal_path)?;
            if journal.plan != *plan {
                return Err("Another lab transaction is pending".into());
            }
            real_dir(&stage)?;
        } else {
            // An unexplained pre-existing target path is a collision, even
            // if its bytes happen to match. Only an existing journal allows
            // safe verified resumption of partially published data.
            for t in &plan.new_tracks {
                if fs::symlink_metadata(self.root.join("media").join(&t.device_id)).is_ok() {
                    return Err("Untracked target file collision".into());
                }
            }
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&stage)
                .map_err(|e| e.to_string())?;
            write_new(&journal_path, &serialized(&Journal { plan: plan.clone() })?)?;
        }
        let mut staged = 0;
        for t in &plan.new_tracks {
            let path = stage.join(&t.device_id);
            if path.exists() {
                verify_payload(&path, t)?
            } else {
                let src = payloads.get(&t.host_id).ok_or("Source payload missing")?;
                if digest(src) != t.sha256 || src.len() as u64 != t.size {
                    return Err("Source payload changed".into());
                }
                write_new(&path, src)?;
                verify_payload(&path, t)?;
                staged += 1;
                if interrupt.after_staged == Some(staged) {
                    return Ok(Outcome::Interrupted("staging"));
                }
            }
        }
        let mut published = 0;
        for t in &plan.new_tracks {
            let media = self.root.join("media").join(&t.device_id);
            if media.exists() {
                verify_payload(&media, t)?
            } else {
                fs::hard_link(stage.join(&t.device_id), &media).map_err(|e| e.to_string())?;
                verify_payload(&media, t)?;
                published += 1;
                if interrupt.after_published == Some(published) {
                    return Ok(Outcome::Interrupted("publication"));
                }
            }
        }
        let mut next = state.clone();
        for t in &plan.new_tracks {
            next.tracks.insert(t.device_id.clone(), t.clone());
        }
        next.playlists
            .insert(plan.playlist.id.clone(), plan.playlist.clone());
        next.revision = next.revision.checked_add(1).ok_or("Revision overflow")?;
        next.last_transaction = Some(plan.transaction.clone());
        check_state(&self.root, &next)?;
        write_json_atomic(&self.root.join("state.json"), &next)?;
        if self.state()? != next {
            return Err("Lab state readback mismatch".into());
        }
        if interrupt.after_commit {
            return Ok(Outcome::Interrupted("committed"));
        }
        fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
        fs::remove_file(&journal_path).map_err(|e| e.to_string())?;
        Ok(Outcome::Committed)
    }
}
/// Demonstration uses synthetic bytes only, no local media file paths.
pub fn demo(path:&Path)->Result<serde_json::Value,String>{
    demo_profile(path,"ipod-touch",4096,"staging")
}
/// Named fictional target and bounded fault scenario. Capacities are scaled
/// fixture bytes, not advertised hardware specs or measured device behavior.
pub fn demo_profile(path:&Path,target:&str,capacity:u64,fault:&str)->Result<serde_json::Value,String>{
    let device_id=match target{"ipod-touch"=>"FICTIONAL-IPOD-TOUCH","ipad"=>"FICTIONAL-IPAD","iphone"=>"FICTIONAL-IPHONE",_=>return Err("Unknown fictional target profile".into())};
    if ![512,768,4096].contains(&capacity){return Err("Choose a bounded fictional capacity".into())}
    let interrupt=match fault{
        "staging"=>Interrupt{after_staged:Some(1),..Default::default()},
        "publication"=>Interrupt{after_published:Some(1),..Default::default()},
        "after_commit"=>Interrupt{after_commit:true,..Default::default()},
        "none"=>Interrupt::default(),
        _=>return Err("Unknown fictional interruption scenario".into())
    };
    let lab = Lab::create(path, device_id, capacity)?;
    let payloads = BTreeMap::from([
        ("host-a".into(), vec![1; 128]),
        ("host-b".into(), vec![2; 256]),
        ("host-c".into(), vec![3; 384]),
    ]);
    let initial = lab.plan("existing","Existing fictional playlist",&["host-a".into()],&payloads)?;
    lab.apply(&initial,&payloads,Interrupt::default())?;
    let original=lab.state()?;
    let members=["host-a".into(),"host-b".into(),"host-c".into(),"host-b".into()];
    let plan=match lab.plan("ipad-road","Fictional iPad playlist",&members,&payloads){
        Ok(plan)=>plan,
        Err(reason) if reason.starts_with("Insufficient capacity")=>{
            let state=lab.state()?;
            if state!=original||path.join("journal.json").exists(){return Err("Capacity refusal changed simulation state".into())}
            return Ok(serde_json::json!({"lab_only":true,"physical_device_access":false,"status":"blocked_capacity","target_profile":target,
                "simulated_device":state.device_id,"fault_profile":fault,"capacity":capacity,"used":used(&state)?,"bytes_required":640,
                "free_before":capacity-used(&state)?,"new_unique_tracks":0,"verified_tracks":state.tracks.len(),"playlist_members":[],
                "reason":reason,"revision_while_interrupted":state.revision,"final_revision":state.revision,
                "unrelated_playlist_preserved":true,"resumed":"not_applicable"}))
        },
        Err(reason)=>return Err(reason)
    };
    let first=lab.apply(&plan,&payloads,interrupt)?;
    let before=lab.state()?;
    let reopened=Lab::open(path)?;
    let resumed=if fault=="none"{
        if first!=Outcome::Committed{return Err("Expected direct lab commit".into())}
        "not_needed".to_string()
    }else{
        if !matches!(first,Outcome::Interrupted(_)){return Err("Expected simulated interruption".into())}
        format!("{:?}",reopened.apply(&plan,&payloads,Interrupt::default())?)
    };
    let final_state=reopened.state()?;
    if final_state.playlists.get("ipad-road")!=Some(&plan.playlist)||final_state.tracks.len()!=3||path.join("journal.json").exists(){
        return Err("Final fictional verification failed".into())
    }
    Ok(serde_json::json!({"lab_only":true,"physical_device_access":false,"status":"committed","target_profile":target,
        "simulated_device":final_state.device_id,"fault_profile":fault,
        "capacity":final_state.capacity,"used":used(&final_state)?,"new_unique_tracks":plan.new_tracks.len(),
        "bytes_required":plan.bytes_to_transfer,"free_before":plan.free_before,"playlist_members":plan.playlist.members,
        "interrupted":format!("{first:?}"),"revision_while_interrupted":before.revision,
        "resumed":resumed,"final_revision":final_state.revision,"verified_tracks":final_state.tracks.len(),
        "unrelated_playlist_preserved":final_state.playlists.get("existing")==original.playlists.get("existing")}))
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            loop {
                let p = std::env::temp_dir().join(format!(
                    "rockdock-lab-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                ));
                match fs::DirBuilder::new().mode(0o700).create(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn setup(capacity: u64) -> (TempDir, Lab, BTreeMap<String, Vec<u8>>) {
        let dir = TempDir::new();
        let lab = Lab::create(&dir.path().join("fixture"), "LAB-TEST", capacity).unwrap();
        (
            dir,
            lab,
            BTreeMap::from([("a".into(), vec![1; 128]), ("b".into(), vec![2; 256])]),
        )
    }
    fn members() -> Vec<String> {
        vec!["a".into(), "b".into(), "a".into()]
    }
    #[test]
    fn verified_synthetic_backup_preserves_manifest_and_can_reopen_independently() {
        // A fictitious 32 GiB device; no actual Apple hardware capacity is asserted.
        let (_dir,lab,payloads)=setup(32*1024*1024*1024);
        let first=lab.plan("original","Original playlist",&members(),&payloads).unwrap();
        assert_eq!(first.bytes_to_transfer,384);
        assert_eq!(first.free_before,32*1024*1024*1024);
        lab.apply(&first,&payloads,Interrupt::default()).unwrap();
        let original=lab.state().unwrap();
        let path=_dir.path().join("verified-backup");
        let report=lab.backup_to(&path).unwrap();
        assert_eq!(report["physical_device_access"],false);
        assert_eq!(report["restore_validated_on_physical_device"],false);
        assert_eq!(report["verified_tracks"],2);
        assert_eq!(report["verified_playlists"],1);
        assert_eq!(report["used"],384);
        assert_eq!(Lab::open(&path).unwrap().state().unwrap(),original);
        assert!(lab.backup_to(&path).is_err());
        let second=lab.plan("new","New playlist",&["b".into(),"a".into(),"b".into()],&payloads).unwrap();
        lab.apply(&second,&payloads,Interrupt::default()).unwrap();
        assert_ne!(lab.state().unwrap(),original);
        assert_eq!(Lab::open(&path).unwrap().state().unwrap(),original);
        fs::write(lab.root.join("media").join("unknown"),b"unexpected").unwrap();
        let unsafe_dest=_dir.path().join("refused");
        assert!(lab.backup_to(&unsafe_dest).is_err());
        assert!(!unsafe_dest.exists());
        assert!(lab.backup_to(&lab.root.join("nested")).is_err());
    }
    #[test]
    fn named_profiles_and_capacity_boundaries_are_fictional_only(){
        for target in ["ipod-touch","ipad","iphone"]{
            for fault in ["none","staging","publication","after_commit"]{
                let d=TempDir::new();
                let report=demo_profile(&d.path().join("fixture"),target,768,fault).unwrap();
                assert_eq!(report["status"],"committed");assert_eq!(report["used"],768);
                assert_eq!(report["physical_device_access"],false);assert_eq!(report["target_profile"],target);
                assert_eq!(report["playlist_members"][1],report["playlist_members"][3]);
                assert_eq!(report["verified_tracks"],3);assert_eq!(report["unrelated_playlist_preserved"],true);
                assert_eq!(report["resumed"],match fault{"none"=>"not_needed","after_commit"=>"AlreadyCommitted",_=>"Committed"});
            }
        }
        let d=TempDir::new();let path=d.path().join("fixture");
        let report=demo_profile(&path,"ipad",512,"publication").unwrap();
        assert_eq!(report["status"],"blocked_capacity");assert_eq!(report["used"],128);assert_eq!(report["verified_tracks"],1);
        assert_eq!(report["final_revision"],1);assert_eq!(report["playlist_members"],serde_json::json!([]));assert!(!path.join("journal.json").exists());
        assert_eq!(Lab::open(&path).unwrap().state().unwrap().playlists.len(),1);
        assert!(demo_profile(&d.path().join("bad"),"actual-device",512,"none").is_err());
    }
    #[test]
    fn stages_resume_and_preserve_duplicates() {
        for fault in [
            Interrupt {
                after_staged: Some(1),
                ..Default::default()
            },
            Interrupt {
                after_published: Some(1),
                ..Default::default()
            },
            Interrupt {
                after_commit: true,
                ..Default::default()
            },
        ] {
            let (_dir, lab, payloads) = setup(4096);
            let plan = lab.plan("playlist", "Test", &members(), &payloads).unwrap();
            assert_eq!(plan.new_tracks.len(), 2);
            assert_eq!(plan.bytes_to_transfer, 384);
            assert!(matches!(
                lab.apply(&plan, &payloads, fault).unwrap(),
                Outcome::Interrupted(_)
            ));
            assert_eq!(
                lab.state().unwrap().revision,
                if fault.after_commit { 1 } else { 0 }
            );
            let reopened = Lab::open(&lab.root).unwrap();
            assert_eq!(
                reopened
                    .apply(&plan, &payloads, Interrupt::default())
                    .unwrap(),
                if fault.after_commit {
                    Outcome::AlreadyCommitted
                } else {
                    Outcome::Committed
                }
            );
            let state = reopened.state().unwrap();
            assert_eq!(state.revision, 1);
            assert_eq!(state.tracks.len(), 2);
            assert_eq!(state.playlists["playlist"].members, plan.playlist.members);
            assert_eq!(plan.playlist.members[0], plan.playlist.members[2]);
            assert!(!lab.root.join("journal.json").exists());
            assert_eq!(
                lab.apply(&plan, &payloads, Interrupt::default()).unwrap(),
                Outcome::AlreadyCommitted
            );
        }
    }
    #[test]
    fn rejects_insufficient_space_and_changed_identity() {
        let (_dir, lab, mut payloads) = setup(300);
        assert!(
            lab.plan("list", "Test", &members(), &payloads)
                .unwrap_err()
                .contains("Insufficient")
        );
        let plan = lab.plan("list", "Test", &["a".into()], &payloads).unwrap();
        lab.apply(&plan, &payloads, Interrupt::default()).unwrap();
        payloads.insert("a".into(), vec![9; 128]);
        assert!(
            lab.plan("other", "New", &["a".into()], &payloads)
                .unwrap_err()
                .contains("collision")
        );
        assert_eq!(lab.state().unwrap().revision, 1);
    }
    #[test]
    fn rejects_stale_and_unrelated_playlist() {
        let (_dir, lab, payloads) = setup(4096);
        let plan = lab.plan("one", "Title", &["a".into()], &payloads).unwrap();
        let stale = lab
            .plan("two", "Another", &["b".into()], &payloads)
            .unwrap();
        lab.apply(&plan, &payloads, Interrupt::default()).unwrap();
        assert!(
            lab.apply(&stale, &payloads, Interrupt::default())
                .unwrap_err()
                .contains("Stale")
        );
        assert!(
            lab.plan("three", "Title", &["a".into()], &payloads)
                .unwrap_err()
                .contains("Unrelated")
        );
        let reused = lab
            .plan("three", "Other", &["a".into()], &payloads)
            .unwrap();
        assert_eq!(reused.bytes_to_transfer, 0);
    }
    #[test]
    fn rejects_untracked_target_and_corrupt_stage() {
        let (_dir, lab, payloads) = setup(4096);
        let plan = lab.plan("list", "Test", &members(), &payloads).unwrap();
        let t = &plan.new_tracks[0];
        let target = lab.root.join("media").join(&t.device_id);
        write_new(&target, &payloads[&t.host_id]).unwrap();
        assert!(
            lab.apply(&plan, &payloads, Interrupt::default())
                .unwrap_err()
                .contains("collision")
        );
        assert_eq!(lab.state().unwrap().revision, 0);
        fs::remove_file(target).unwrap();
        lab.apply(
            &plan,
            &payloads,
            Interrupt {
                after_staged: Some(1),
                ..Default::default()
            },
        )
        .unwrap();
        fs::write(
            lab.root
                .join(format!("stage-{}", plan.transaction))
                .join(&t.device_id),
            b"corrupt",
        )
        .unwrap();
        assert!(lab.apply(&plan, &payloads, Interrupt::default()).is_err());
        assert_eq!(lab.state().unwrap().revision, 0);
    }
    #[test]
    fn rejects_ordinary_directory_and_tampered_plan() {
        let (dir, lab, payloads) = setup(4096);
        assert!(Lab::open(dir.path()).is_err());
        assert!(Lab::create(dir.path(), "LAB", 4096).is_err());
        let mut plan = lab.plan("list", "Test", &members(), &payloads).unwrap();
        plan.bytes_to_transfer = 0;
        assert!(
            lab.apply(&plan, &payloads, Interrupt::default())
                .unwrap_err()
                .contains("integrity")
        );
        assert_eq!(lab.state().unwrap().revision, 0);
    }
    #[test]
    fn demo_keeps_unrelated_playlist_and_reuses_track() {
        let dir = TempDir::new();
        let report = demo(&dir.path().join("demo")).unwrap();
        assert_eq!(report["verified_tracks"], 3);
        assert_eq!(report["new_unique_tracks"], 2);
        assert_eq!(report["used"], 768);
        assert_eq!(report["unrelated_playlist_preserved"], true);
        assert_eq!(report["physical_device_access"], false);
        assert_eq!(report["playlist_members"][1], report["playlist_members"][3]);
    }
}
