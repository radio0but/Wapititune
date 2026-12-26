// SPDX-License-Identifier: AGPL-3.0-only
//! Offline vertical slice: resolved iPad playlist -> a new local catalog ->
//! iPod transfer preview. A snapshot is input data, NOT device detection.
//! No USB code or media writes are present.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufReader, Read},
    path::Path,
};

pub fn sha256(path: &Path) -> Result<String, String> {
    let mut reader = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
    let mut state = Sha256::new();
    let mut chunk = [0u8; 65536];
    loop {
        let n = reader.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        state.update(&chunk[..n]);
    }
    Ok(format!("{:x}", state.finalize()))
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v.get(k)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Missing or invalid {k}"))
}
fn array<'a>(v: &'a Value, k: &str) -> Result<&'a Vec<Value>, String> {
    v.get(k)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("Missing or invalid {k}"))
}

pub struct BridgePlan {
    pub report: Value,
    /// A new derived library, available only if every member was resolved
    /// and there is no conflict with an existing imported playlist.
    pub derived_library: Option<Value>,
}
pub fn plan(library: &Value, source_hash: &str, snapshot: &Value) -> Result<BridgePlan, String> {
    if library
        .get("RockDock ITL Metadata Fidelity Verified")
        .and_then(Value::as_bool)
        == Some(false)
    {
        return Err("Experimental ITL identity has not been verified against iTunes; device sync preview blocked".into());
    }
    if string(snapshot, "format")? != "rockdock-offline-snapshot-v1" {
        return Err("Unsupported snapshot format".into());
    }
    let libid = string(library, "Library Persistent ID")?;
    if string(snapshot, "library_persistent_id")? != libid {
        return Err("The snapshot and source belong to different libraries".into());
    }
    let ipad = snapshot.get("ipad").ok_or("Missing iPad snapshot")?;
    let ipod = snapshot.get("ipod").ok_or("Missing iPod snapshot")?;
    let ipad_id = string(ipad, "device_id")?;
    let ipod_id = string(ipod, "device_id")?;
    if ipad_id == ipod_id {
        return Err("Source and target devices must be distinct".into());
    }
    let _ipad_rev = string(ipad, "revision")?;
    let _ipod_rev = string(ipod, "revision")?;
    let playlist = ipad.get("playlist").ok_or("Missing source playlist")?;
    let playlist_id = string(playlist, "id")?;
    let title = string(playlist, "title")?;
    let members = array(playlist, "members")?;
    let target_inventory: HashSet<&str> = array(ipod, "tracks")?
        .iter()
        .map(|v| v.as_str().ok_or("Invalid target track ID"))
        .collect::<Result<_, _>>()?;
    let tracks = library
        .get("Tracks")
        .and_then(Value::as_object)
        .ok_or("Missing Tracks")?;
    let mut by_id = HashMap::with_capacity(tracks.len());
    let mut by_pid: HashMap<&str, Vec<u64>> = HashMap::new();
    for record in tracks.values() {
        let tid = record
            .get("Track ID")
            .and_then(Value::as_u64)
            .ok_or("Invalid host Track ID")?;
        if by_id.insert(tid, record).is_some() {
            return Err("Duplicate host Track ID".into());
        }
        if let Some(pid) = record
            .get("Persistent ID")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            by_pid.entry(pid).or_default().push(tid);
        }
    }
    // Mapping entries must be supplied by an independently verified future
    // adapter or an explicitly confirmed mapping. The snapshot is not trusted
    // as evidence of the physical device; there is no title-based guessing.
    let mut map: HashMap<(&str, &str), Result<u64, String>> = HashMap::new();
    for m in array(snapshot, "verified_mappings")? {
        let dev = string(m, "device_id")?;
        let id = string(m, "device_track_id")?;
        if dev != ipad_id && dev != ipod_id {
            return Err("Mapping refers to unknown device".into());
        }
        let result = if string(m, "library_persistent_id")? != libid {
            Err("Mapping from a different library".into())
        } else if let Some(pid) = m
            .get("host_persistent_id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            match by_pid.get(pid).map(Vec::as_slice) {
                Some([tid]) => Ok(*tid),
                Some(_) => Err("Ambiguous host persistent ID".into()),
                None => Err("Host persistent ID missing from library".into()),
            }
        } else if let Some(tid) = m.get("host_track_id").and_then(Value::as_u64) {
            // Numeric fallback is tied to the exact source export bytes and
            // requires an explicit approval flag in the supplied mapping.
            if m.get("source_sha256").and_then(Value::as_str) != Some(source_hash)
                || m.get("explicitly_confirmed").and_then(Value::as_bool) != Some(true)
            {
                Err("Numeric fallback requires the exact source hash and confirmation".into())
            } else if !by_id.contains_key(&tid) {
                Err("Confirmed numeric Track ID missing".into())
            } else {
                Ok(tid)
            }
        } else {
            Err("Mapping has no verified host identity".into())
        };
        if map.insert((dev, id), result).is_some() {
            return Err("Duplicate mapping for a device track".into());
        }
    }
    let mut target: HashMap<u64, Vec<&str>> = HashMap::new();
    // A target inventory is separate from an old mapping; stale mappings
    // cannot make absent device media appear present.
    let mut target_unresolved = 0;
    for id in target_inventory {
        match map.get(&(ipod_id, id)) {
            Some(Ok(host)) => target.entry(*host).or_default().push(id),
            _ => target_unresolved += 1,
        }
    }
    let mut order = Vec::with_capacity(members.len());
    let mut problems = Vec::new();
    let mut rows = Vec::new();
    let mut missing = HashSet::new();
    let mut outbound_blocked = ipod.get("tracks_complete").and_then(Value::as_bool) != Some(true)
        || ipod.get("playlists_complete").and_then(Value::as_bool) != Some(true);
    for (position, member) in members.iter().enumerate() {
        let id = member.as_str().ok_or("Invalid source member ID")?;
        match map.get(&(ipad_id, id)) {
            Some(Ok(host)) => {
                order.push(*host);
                let (target_status, target_id) = match target.get(host).map(Vec::as_slice) {
                    Some([id]) => ("already_present", Some(*id)),
                    Some(_) => {
                        outbound_blocked = true;
                        ("ambiguous_target_identity", None)
                    }
                    None => {
                        if target_unresolved > 0
                            || ipod.get("tracks_complete").and_then(Value::as_bool) != Some(true)
                        {
                            outbound_blocked = true;
                            ("target_inventory_incomplete", None)
                        } else {
                            missing.insert(*host);
                            ("would_require_media_transfer", None)
                        }
                    }
                };
                rows.push(
                    json!({"position":position,"host_track_id":host,"source_device_track_id":id,
                    "target_status":target_status,"target_track_id":target_id}),
                );
            }
            unresolved => {
                let reason = match unresolved {
                    Some(Err(s)) => s.as_str(),
                    _ => "No independently confirmed mapping",
                };
                problems.push(json!({"position":position,"device_track_id":id,"reason":reason}));
                rows.push(json!({"position":position,"source_device_track_id":id,"target_status":"unresolved_source"}));
            }
        }
    }
    let origin = json!({"device_id":ipad_id,"playlist_id":playlist_id});
    // Separate namespace; title is never the identity of a playlist.
    let local_pid = format!("rockdock-import:{}", origin);
    let raw = json!({"Name":title,"Playlist Persistent ID":local_pid,"RockDock Origin":origin,
        "Playlist Items":order.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>()});
    let mut derived = None;
    let mut state = "blocked_unresolved_source";
    if problems.is_empty() {
        let mut copy = library.clone();
        let lists = copy
            .as_object_mut()
            .ok_or("Invalid source library")?
            .entry("Playlists")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or("Invalid local playlists")?;
        let existing: Vec<_> = lists
            .iter()
            .filter(|p| p.get("Playlist Persistent ID").and_then(Value::as_str) == Some(&local_pid))
            .collect();
        match existing.as_slice() {
            [] => {
                lists.push(raw);
                derived = Some(copy);
                state = "import_new_playlist";
            }
            [p] if *p == &raw => {
                derived = Some(copy);
                state = "already_imported";
            }
            _ => {
                state = "blocked_local_playlist_conflict";
            }
        }
    }
    // No outbound application is available. This is a proposal to prepare
    // membership and identify missing audio only, never a sync authorization.
    let local_origin = json!({"device_id":ipad_id,"playlist_id":playlist_id});
    let target_playlists = array(ipod, "playlists")?;
    let linked: Vec<_> = target_playlists
        .iter()
        .filter(|p| p.get("source_origin") == Some(&local_origin))
        .collect();
    let target_playlist_action = match linked.as_slice() {
        [] if target_playlists
            .iter()
            .any(|p| p.get("title").and_then(Value::as_str) == Some(title)) =>
        {
            outbound_blocked = true;
            "review_same_name_distinct_playlist"
        }
        [] => "propose_new_playlist",
        [p] => {
            let target_order = array(p, "members")?
                .iter()
                .map(|id| {
                    id.as_str()
                        .and_then(|s| map.get(&(ipod_id, s)))
                        .and_then(|r| r.as_ref().ok())
                        .copied()
                })
                .collect::<Option<Vec<_>>>();
            if target_order.as_ref() == Some(&order)
                && p.get("title").and_then(Value::as_str) == Some(title)
            {
                "already_equivalent"
            } else {
                outbound_blocked = true;
                "review_existing_target_playlist"
            }
        }
        _ => {
            outbound_blocked = true;
            "review_ambiguous_target_playlists"
        }
    };
    let count = missing.len();
    let mut transfers: Vec<_> = missing.into_iter().collect();
    transfers.sort_unstable();
    Ok(BridgePlan {
        report: json!({
            "snapshot_only":true,"device_access":false,"outbound_write_available":false,
            "local_import":state,"source_device_id":ipad_id,"source_revision":_ipad_rev,
            "target_device_id":ipod_id,"target_revision":_ipod_rev,
            "playlist_title":title,"playlist_id":local_pid,"member_count":members.len(),
            "rows":rows,"unresolved_source":problems,
            "target_unresolved_inventory_count":target_unresolved,
            "outbound_preview_complete":derived.is_some()&&!outbound_blocked,
            "unique_host_tracks_requiring_transfer":count,"transfer_host_track_ids":transfers,
            "target_playlist_action":target_playlist_action
        }),
        derived_library: derived,
    })
}
pub fn plan_from_files(source: &Path, snapshot: &Path) -> Result<BridgePlan, String> {
    let before = sha256(source)?;
    let library = crate::import_xml(source)?;
    let after = sha256(source)?;
    if before != after {
        return Err("Source library changed during the import".into());
    }
    let data: Value = serde_json::from_reader(BufReader::new(
        File::open(snapshot).map_err(|e| e.to_string())?,
    ))
    .map_err(|e| e.to_string())?;
    plan(&library, &before, &data)
}
