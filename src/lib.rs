// SPDX-License-Identifier: AGPL-3.0-only
//! RockDock native migration engine. Nothing is written to a source library.
mod xml;
mod aac_book;
mod legacy_cache_artwork;
use serde_json::Value;
use std::{collections::HashSet, path::Path};

pub fn import_xml(path: &Path) -> Result<Value, String> {
    let root = xml::read_xml(path)?;
    let tracks = root
        .get("Tracks")
        .and_then(Value::as_object)
        .ok_or("Expected Tracks dictionary")?;
    let mut ids = HashSet::with_capacity(tracks.len());
    for track in tracks.values() {
        let id = track
            .get("Track ID")
            .and_then(Value::as_u64)
            .ok_or("Invalid Track ID")?;
        if !ids.insert(id) {
            return Err(format!("Duplicate Track ID {id}"));
        }
    }
    if let Some(playlists) = root.get("Playlists") {
        let playlists = playlists.as_array().ok_or("Expected Playlists array")?;
        for p in playlists {
            if let Some(items) = p.get("Playlist Items") {
                for i in items.as_array().ok_or("Expected Playlist Items array")? {
                    i.get("Track ID")
                        .and_then(Value::as_u64)
                        .ok_or("Invalid playlist Track ID")?;
                }
            }
        }
    }
    // The native engine retains the original typed plist dictionaries and
    // array order, including repeated references and smart playlist data.
    // The Python prototype's normalized path-mapping report is not yet ported.
    Ok(root)
}

pub fn summary(library: &Value) -> Result<String, String> {
    let tracks = library
        .get("Tracks")
        .and_then(Value::as_object)
        .ok_or("Expected Tracks dictionary")?;
    let ids: HashSet<u64> = tracks
        .values()
        .filter_map(|track| track.get("Track ID").and_then(Value::as_u64))
        .collect();
    let mut report = format!("Morceaux : {}\n", tracks.len());
    let playlists = library
        .get("Playlists")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    use std::fmt::Write;
    writeln!(&mut report, "Listes de lecture : {}", playlists.len()).unwrap();
    let mut unresolved = 0;
    for list in playlists {
        let items = list
            .get("Playlist Items")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        unresolved += items
            .iter()
            .filter(|item| {
                item.get("Track ID")
                    .and_then(Value::as_u64)
                    .is_some_and(|id| !ids.contains(&id))
            })
            .count();
        writeln!(
            &mut report,
            "  {} · {} morceau(x)",
            list.get("Name")
                .and_then(Value::as_str)
                .unwrap_or("Sans nom"),
            items.len()
        )
        .unwrap();
    }
    writeln!(&mut report, "Références sans morceau : {unresolved}").unwrap();
    Ok(report)
}

pub mod bridge;
pub mod catalog;
pub mod recommendations;
pub mod musicbrainz;
pub mod sync;

pub mod device_lab;
pub mod export;
pub mod folder;
pub mod import_preview;
pub mod ios_discovery;
pub mod ios_capture;
pub mod ios_snapshot;
pub mod itl;
pub mod itl_constructor;
pub mod itunes_folder;
pub mod media_map;
pub mod media_categories;
pub mod settings;
pub mod tags;
pub mod local_audio_details;
pub mod artwork_write;
#[cfg(feature = "gtk4")]
pub mod ui;

pub mod playback;

pub mod triage;

// Android mounted-folder music adapter.
pub mod android_sync;
pub mod cd_rip;
pub mod cd_rip_execute;

pub mod native_recording_ids;
mod native_artwork;
pub mod cd_musicbrainz;

pub mod ai_help;

pub mod siwc_protocol;
pub mod siwc_browser;

pub mod local_assistant;
pub mod pending_playlists;
