// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only USB discovery through distro libimobiledevice utilities.
//! No pairing, session handshake, network lookup, file service or device write.
//! Never persists UDIDs or prints raw hardware identifiers.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
const ID: &str = "/usr/bin/idevice_id";
const INFO: &str = "/usr/bin/ideviceinfo";
fn command(path: &str, args: &[&str]) -> Result<String, String> {
    if !Path::new(path).is_file() {
        return Err("Outils libimobiledevice absents".into());
    }
    let mut child = Command::new(path)
        .args(args)
        .env_remove("USBMUXD_SOCKET_ADDRESS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Impossible de lancer libimobiledevice")?;
    let start = Instant::now();
    loop {
        let status = match child.try_wait() {
            Ok(v) => v,
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Diagnostic USB impossible".into());
            }
        };
        if let Some(status) = status {
            if !status.success() {
                return Err("Service USB inaccessible ou opération en lecture refusée".into());
            }
            let mut out = Vec::new();
            child
                .stdout
                .take()
                .ok_or("Résultat USB indisponible")?
                .take(8193)
                .read_to_end(&mut out)
                .map_err(|_| "Résultat USB illisible")?;
            if out.len() > 8192 {
                return Err("Résultat USB trop volumineux".into());
            }
            return String::from_utf8(out).map_err(|_| "Résultat USB invalide".into());
        }
        if start.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Délai USB dépassé".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
}
fn valid_udid(v: &str) -> bool {
    (v.len() == 40 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        || (v.len() == 25
            && v.as_bytes()[8] == b'-'
            && v.bytes()
                .enumerate()
                .all(|(i, b)| i == 8 || b.is_ascii_hexdigit()))
}
fn parse_list(output: &str) -> Result<Vec<String>, String> {
    let mut unique = BTreeMap::new();
    for line in output.lines() {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        if !valid_udid(s) || unique.len() >= 64 {
            return Err("Liste USB non reconnue".into());
        }
        unique
            .entry(s.to_ascii_lowercase())
            .or_insert_with(|| s.to_owned());
    }
    Ok(unique.into_values().collect())
}
fn devices() -> Result<Vec<String>, String> {
    parse_list(&command(ID, &["--list"])?)
}
fn fingerprint(udid: &str) -> String {
    format!("{:x}", Sha256::digest(udid.to_ascii_lowercase().as_bytes()))
}
pub fn discover() -> Value {
    match devices() {
        Ok(devices) => {
            json!({"status":if devices.is_empty(){"none"}else{"detected"},"connection":"USB","count":devices.len(),
            "devices":devices.iter().enumerate().map(|(i,id)|json!({"slot":i+1,"label":format!("Appareil USB {}",i+1),"fingerprint":fingerprint(id)})).collect::<Vec<_>>(),
            "pairing":false,"sync_enabled":false})
        }
        Err(reason) => {
            json!({"status":"unavailable","reason":reason,"pairing":false,"sync_enabled":false})
        }
    }
}
fn parse_information(text: &str, key: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty()
        || text.len() > 64
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b',' || b == b'-')
    {
        return Err(format!("{key} non disponible sans appairage"));
    }
    Ok(text.to_owned())
}
/// Product type/OS is an observation, never permission or compatibility.
fn model_gate(product: &str, os: &str) -> Value {
    let family = if product.starts_with("iPod") {
        "iPod touch"
    } else if product.starts_with("iPad") {
        "iPad"
    } else if product.starts_with("iPhone") {
        "iPhone"
    } else {
        "Appareil inconnu"
    };
    let version: Option<Vec<u16>> = os.split('.').map(|part| part.parse::<u16>().ok()).collect();
    let major = version
        .as_ref()
        .filter(|v| (1..=4).contains(&v.len()))
        .and_then(|v| v.first())
        .copied();
    // Exact target pair only as a test priority (not write eligibility).
    let target = match (product, major) {
        ("iPod9,1", Some(15)) => "target_ipod_touch_ios15_unverified",
        (_, Some(26)) if family != "Appareil inconnu" => "new_ios_schema_unverified",
        (_, Some(_)) if family != "Appareil inconnu" => "other_model_or_os_unverified",
        _ => "unknown_model_or_version",
    };
    json!({"product_family":family,"test_gate":target,"hardware_verified":false,"pairing_allowed":false,
        "native_catalog_acquisition_supported":false,"native_sync_enabled":false,"write_enabled":false})
}

/// Only after an explicit user click. A refreshed USB list must still match
/// the selected fingerprint. Calls --simple, avoiding the default auto-pair.
pub fn inspect_model(selected: &str) -> Result<Value, String> {
    let devices = devices()?;
    let id = devices
        .iter()
        .find(|id| fingerprint(id) == selected)
        .ok_or("Appareil débranché ou sélection périmée")?;
    let product = parse_information(
        &command(INFO, &["--simple", "--udid", id, "--key", "ProductType"])?,
        "Modèle",
    )?;
    let os = parse_information(
        &command(INFO, &["--simple", "--udid", id, "--key", "ProductVersion"])?,
        "Version",
    )?;
    let mut result = model_gate(&product, &os);
    result["product_type"] = json!(product);
    result["os_version"] = json!(os);
    result["connection"] = json!("USB");
    result["pairing"] = json!(false);
    result["sync_enabled"] = json!(false);
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_version_gate_never_certifies_physical_sync() {
        for (product, os, expected) in [
            ("iPod9,1", "15.8.2", "target_ipod_touch_ios15_unverified"),
            ("iPod9,1", "16.0", "other_model_or_os_unverified"),
            ("iPod1,1", "3.1.3", "other_model_or_os_unverified"),
            ("iPad13,1", "26.1", "new_ios_schema_unverified"),
            ("iPhone17,2", "26.1", "new_ios_schema_unverified"),
            ("iPhone17,2", "abc", "unknown_model_or_version"),
            ("Other", "26.1", "unknown_model_or_version"),
        ] {
            let report = model_gate(product, os);
            assert_eq!(report["test_gate"], expected);
            for key in [
                "hardware_verified",
                "pairing_allowed",
                "native_catalog_acquisition_supported",
                "native_sync_enabled",
                "write_enabled",
            ] {
                assert_eq!(report[key], false);
            }
        }
    }
    #[test]
    fn list_is_strict_dedup_and_no_serial_in_report() {
        let old = "0123456789abcdef0123456789abcdef01234567";
        let new = "12345678-1234567890abcdef";
        let ids = parse_list(&format!("{old}\n{new}\n{new}\n")).unwrap();
        assert_eq!(ids.len(), 2);
        assert!(parse_list("warning: unavailable").is_err());
        assert!(parse_list("../private").is_err());
        assert!(parse_list("").unwrap().is_empty());
        assert_ne!(fingerprint(old), old);
        assert_eq!(fingerprint(old), fingerprint(&old.to_ascii_uppercase()));
        assert_eq!(fingerprint(old).len(), 64);
        assert!(parse_information("iPod9,1", "model").is_ok());
        assert!(parse_information("15.8.2", "os").is_ok());
        assert!(parse_information("ERROR: lockdown", "os").is_err());
    }
}
