// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::cd_rip::*;
use std::fs;
#[test]
fn synthetic_disc_plan_and_fake_optical_discovery() {
    let dir = std::env::temp_dir().join(format!("wapititune-cd-rip-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let sys = dir.join("sys");
    fs::create_dir(&sys).unwrap();
    fs::create_dir_all(sys.join("sr0/device")).unwrap();
    fs::write(sys.join("sr0/device/type"), "5\n").unwrap();
    fs::write(sys.join("sr0/device/model"), "Synthetic optical\n").unwrap();
    fs::create_dir_all(sys.join("sr1/device")).unwrap();
    fs::write(sys.join("sr1/device/type"), "0").unwrap();
    let dev = dir.join("dev");
    let drives = discover_drives(&sys, &dev).unwrap();
    assert_eq!(drives.len(), 1);
    assert_eq!(drives[0].device, dev.join("sr0"));
    let disc = SimulatedDisc(Disc {
        album: "Silent lab".into(),
        album_artist: "Synthetic".into(),
        year: None,
        genre: "Test".into(),
        tracks: vec![DiscTrack {
            number: 1,
            title: "../Silent track".into(),
            artist: "Synthetic".into(),
            duration_seconds: 6,
        }],
    });
    assert_eq!(disc.read_silent_pcm(1).unwrap(), vec![0; 44100 * 4 * 6]);
    assert!(disc.read_silent_pcm(2).is_err());
    let source = disc.read_toc().unwrap();
    let dest = dir.canonicalize().unwrap();
    let p = preview(&source, Format::Mp3 { kbps: 320 }, &dest, &[1]).unwrap();
    assert_eq!(p.tracks[0].destination.parent(), Some(dest.as_path()));
    assert!(!p.hardware_readable);
    assert!(!p.tracks[0].destination.exists());
    assert!(preview(&source, Format::Mp3 { kbps: 3 }, &dest, &[1]).is_err());
    assert!(preview(&source, Format::Flac { compression: 5 }, &dest, &[1, 1]).is_err());
    fs::write(&p.tracks[0].destination, b"preserve").unwrap();
    assert!(preview(&source, Format::Mp3 { kbps: 320 }, &dest, &[1]).is_err());
    fs::remove_dir_all(dir).unwrap();
}
