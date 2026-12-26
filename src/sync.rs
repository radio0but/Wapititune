// SPDX-License-Identifier: AGPL-3.0-only
//! Device-independent three-way playlist comparison: preview only.
//! IDs are canonical local mappings verified by an adapter, never raw
//! device IDs, guessed names, or titles. No method can write to a device.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub stable_id: String,
    pub title: String,
    pub tracks: Vec<String>, // source order and repeated members matter
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Unchanged,
    ImportFromDevice,
    ExportToDevice,
    ConflictBothChanged,
    ReviewDeletion,
}
pub fn plan_playlists(
    base: &BTreeMap<String, Playlist>,
    host: &BTreeMap<String, Playlist>,
    device: &BTreeMap<String, Playlist>,
) -> BTreeMap<String, Decision> {
    let ids: BTreeSet<_> = base
        .keys()
        .chain(host.keys())
        .chain(device.keys())
        .collect();
    ids.into_iter()
        .map(|id| {
            let (b, h, d) = (base.get(id), host.get(id), device.get(id));
            let decision = if h == d {
                Decision::Unchanged
            } else if b.is_some() && (h.is_none() || d.is_none()) {
                // Missing objects are never automatically deleted/overwritten.
                Decision::ReviewDeletion
            } else if h == b {
                Decision::ImportFromDevice
            } else if d == b {
                Decision::ExportToDevice
            } else {
                Decision::ConflictBothChanged
            };
            (id.clone(), decision)
        })
        .collect()
}
