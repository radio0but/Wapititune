// SPDX-License-Identifier: AGPL-3.0-only
//! Guard the opt-in offscreen device smoke harness. No real destination
//! can be opened by fixture helpers: exact mode, temp tree, marker, target,
//! capture and isolated XDG config are all required.
use std::{fs,path::{Path,PathBuf}};
pub fn target(mode:&str,basename:&str)->Option<PathBuf>{
    if std::env::var("ROCKDOCK_QT_CAPTURE_MODE").ok()?.as_str()!=mode{return None}
    if std::env::var("QT_QPA_PLATFORM").ok()?.as_str()!="offscreen"{return None}
    let target=PathBuf::from(std::env::var_os("ROCKDOCK_QT_TEST_APPEND")?);
    if target.canonicalize().ok().as_ref()!=Some(&target)||!fs::symlink_metadata(&target).ok()?.is_dir()||target.file_name()?.to_str()?!=basename{return None}
    let root=target.parent()?;let temp=std::env::temp_dir().canonicalize().ok()?;
    if root.parent()!=Some(temp.as_path())||!root.file_name()?.to_str()?.starts_with("wapititune-device-qt-smoke-"){return None}
    if root.canonicalize().ok().as_deref()!=Some(root){return None}
    let marker=root.join("synthetic-fixture.marker");
    let m=fs::symlink_metadata(&marker).ok()?;
    if !m.is_file()||m.len()>100||fs::read_to_string(&marker).ok()? != "Wapititune synthetic silence test only\n"{return None}
    let capture=PathBuf::from(std::env::var_os("ROCKDOCK_QT_CAPTURE")?);
    if capture.parent()!=Some(root)||capture.extension()?.to_str()? !="png"{return None}
    if PathBuf::from(std::env::var_os("XDG_CONFIG_HOME")?)!=root.join("config"){return None}
    Some(target)
}
pub fn catalog_matches(target:&Path,catalog:&Path)->bool{
    target.parent().is_some_and(|root|catalog==root.join("catalog.sqlite")&&fs::symlink_metadata(catalog).is_ok_and(|m|m.is_file()))
}
pub fn empty_except_sentinel(target:&Path)->bool{
    fs::read_dir(target).ok().is_some_and(|mut iter|{
        iter.all(|entry|entry.is_ok_and(|entry|entry.file_name()=="unrelated.mp3"&&entry.file_type().is_ok_and(|ft|ft.is_file())))
    })
}
