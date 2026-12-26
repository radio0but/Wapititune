// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::android_sync::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "wapititune-export-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        fs::create_dir(p.join("source")).unwrap();
        fs::create_dir(p.join("local")).unwrap();
        Self(p.canonicalize().unwrap())
    }
    fn tracks(&self) -> Vec<Track> {
        let a = self.0.join("source/a.mp3");
        let b = self.0.join("source/b.flac");
        fs::write(&a, include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
        fs::write(&b, include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
        vec![
            Track {
                id: "a".into(),
                title: "A / ?".into(),
                artist: "Synthetic".into(),
                source: a,
            },
            Track {
                id: "b".into(),
                title: "B".into(),
                artist: "Synthetic".into(),
                source: b,
            },
        ]
    }
    fn local(&self) -> PathBuf {
        self.0.join("local")
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn classify_filesystem_hints_without_device_or_mount_probes() {
    for magic in [0xef53, 0x9123683e, 0x58465342, 0x01021994, 0x794c7630] {
        assert_eq!(
            classify_export_filesystem(magic),
            ExportFilesystem::LocalCandidate
        );
    }
    for magic in [0x4d44, 0x2011bab0, 0x65735546, 0x6969, 0xff534d42] {
        assert_eq!(
            classify_export_filesystem(magic),
            ExportFilesystem::PortableOrRemote
        );
    }
    assert_eq!(
        classify_export_filesystem(0x123456),
        ExportFilesystem::Unknown
    );
}
#[test]
fn export_is_an_independent_checksum_verified_snapshot() {
    let l = Lab::new();
    let d = l.local();
    let t = l.tracks();
    let c = AtomicBool::new(false);
    // A managed-looking destination with arbitrary existing contents must
    // never be read, adopted, reorganized, or replaced by portable export.
    let managed = d.join(DIRECTORY);
    fs::create_dir(&managed).unwrap();
    fs::write(managed.join("unrelated.mp3"), b"sentinel").unwrap();
    fs::write(d.join("outside.mp3"), b"outside sentinel").unwrap();
    let lists = vec![Playlist {
        id: "p".into(),
        title: "Mix : /".into(),
        tracks: vec!["a".into(), "b".into(), "a".into()],
    }];
    let s = Selection {
        playlists: ["p".into()].into(),
        excluded_tracks: ["b".into()].into(),
        ..Default::default()
    };
    let p = plan_portable(&d, &t, &lists, &s, &c).unwrap();
    let r = p.preview().clone();
    assert_eq!(
        (
            r.preview.tracks,
            r.preview.playlists,
            r.preview.adds,
            r.preview.removes,
            r.preview.updates
        ),
        (1, 1, 2, 0, 0)
    );
    assert_eq!(r.fat32_oversized_files, 0);
    assert!(!r.export_directory.exists());
    assert_eq!(
        r,
        plan_portable(&d, &t, &lists, &s, &c)
            .unwrap()
            .preview()
            .clone()
    );
    let result = apply_portable(p, &r.preview.token, &c).unwrap();
    assert_eq!(result, r);
    assert_eq!(
        fs::read(managed.join("unrelated.mp3")).unwrap(),
        b"sentinel"
    );
    assert_eq!(
        fs::read(d.join("outside.mp3")).unwrap(),
        b"outside sentinel"
    );
    let export = r.export_directory;
    assert!(!export.join(".wapititune-manifest.json").exists());
    let raw = fs::read_to_string(export.join(&r.manifest_file)).unwrap();
    assert!(!raw.contains(l.0.to_str().unwrap()));
    let manifest: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(manifest["owner"], "Wapititune Portable Export");
    let entries = manifest["entries"].as_object().unwrap();
    let (audio, _) = entries.iter().find(|(_, e)| e["kind"] == "track").unwrap();
    let (playlist, _) = entries
        .iter()
        .find(|(_, e)| e["kind"] == "playlist")
        .unwrap();
    assert_eq!(
        fs::read(export.join(audio)).unwrap(),
        fs::read(&t[0].source).unwrap()
    );
    assert_eq!(
        fs::read_to_string(export.join(playlist)).unwrap(),
        format!("#EXTM3U\n{audio}\n{audio}\n")
    );
    let sums = fs::read_to_string(export.join(&r.checksum_file)).unwrap();
    assert_eq!(sums.lines().count(), 3);
    for line in sums.lines() {
        let (hex, name) = line.split_once("  ").unwrap();
        assert!(!name.contains('/') && !name.contains(".."));
        assert_eq!(
            hex,
            format!("{:x}", Sha256::digest(fs::read(export.join(name)).unwrap()))
        );
    }
    assert_eq!(fs::read_dir(&export).unwrap().count(), 4);
    assert!(
        plan_portable(&d, &t, &lists, &s, &c).is_err(),
        "a repeated snapshot must not overwrite"
    );
}
#[test]
fn export_confirmation_stale_source_cancel_and_collision_never_publish() {
    for mode in 0..4 {
        let l = Lab::new();
        let d = l.local();
        let t = l.tracks();
        let c = AtomicBool::new(false);
        let p = plan_portable(
            &d,
            &t,
            &[],
            &Selection {
                all_tracks: true,
                ..Default::default()
            },
            &c,
        )
        .unwrap();
        let r = p.preview().clone();
        let mut token = r.preview.token.clone();
        match mode {
            0 => token = "wrong".into(),
            1 => {
                fs::write(&t[0].source, b"source changed outside export").unwrap();
            }
            2 => c.store(true, Ordering::Relaxed),
            3 => {
                fs::create_dir(&r.export_directory).unwrap();
                fs::write(r.export_directory.join("precious"), b"keep").unwrap();
            }
            _ => unreachable!(),
        }
        assert!(apply_portable(p, &token, &c).is_err());
        if mode == 3 {
            assert_eq!(
                fs::read(r.export_directory.join("precious")).unwrap(),
                b"keep"
            )
        } else {
            assert!(!r.export_directory.exists())
        }
        assert!(!fs::read_dir(&d).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".wapititune-export-stage-")
        }));
    }
}
#[test]
fn export_refuses_source_overlap_managed_folder_and_symlinks() {
    let l = Lab::new();
    let d = l.local();
    let t = l.tracks();
    let c = AtomicBool::new(false);
    let managed = d.join(DIRECTORY);
    fs::create_dir(&managed).unwrap();
    let nested = managed.join("nested");
    fs::create_dir(&nested).unwrap();
    let folded = d.join("folded-parent").join("wapititune sync");
    fs::create_dir_all(&folded).unwrap();
    let link = l.0.join("link");
    std::os::unix::fs::symlink(&d, &link).unwrap();
    let s = Selection {
        all_tracks: true,
        ..Default::default()
    };
    for dest in [&l.0, &l.0.join("source"), &managed, &nested, &folded, &link] {
        assert!(plan_portable(dest, &t, &[], &s, &c).is_err());
    }
    assert!(plan_portable(&d, &t, &[], &Selection::default(), &c).is_err());
}

#[test]
fn kde_destination_uri_guard_is_lexical_and_refuses_remote_authorities() {
    use DestinationReference::*;
    for value in ["/home/user/Musique", "/tmp/space and #?%", "/mnt/Android/Music"] {
        assert_eq!(destination_reference(value).unwrap(), RawPath(PathBuf::from(value)));
    }
    for (value,expected) in [
        ("file:///home/user/Musique","/home/user/Musique"),
        ("file:/tmp/space and %23","/tmp/space and #"),
        ("FILE://LOCALHOST/mnt/a%20b","/mnt/a b"),
        ("file:///tmp/a%3Fb%25","/tmp/a?b%"),
        ("file:///tmp/%2520","/tmp/%20"),
        ("file:///tmp/%C3%A9ric","/tmp/éric"),
    ] {
        assert_eq!(destination_reference(value).unwrap(), LocalFileUrl(PathBuf::from(expected)));
    }
    for value in ["mtp:/phone/Music","MTP://phone/Music"] {
        let message=destination_reference(value).unwrap_err();
        assert!(message.contains("Dolphin")&&message.contains("Exporter localement")&&message.contains("Musicolet"));
    }
    for value in [
        "file://remote.invalid/music","file://localhost@remote.invalid/music","file://localhost:22/music",
        "file://127.0.0.1/music","file://%6cocalhost/music","file://localhost",
        "file:relative","file:////remote/music","file://localhost//remote/music","//remote/music",
        "file:///tmp/bad%","file:///tmp/bad%2z","file:///tmp/path?query","file:///tmp/path#fragment",
        "file:/%2Fremote/music","file:///tmp/path%2fother","file:///tmp/%00","file:///tmp/%0A",
        "file:///tmp/%80","file:///tmp/%FF","file:///tmp/%C3",
        "smb://server/music","sftp://server/music","afc:/phone","https://example.invalid/",
        " /tmp/music","relative/path","","/tmp/bad\0","file:///tmp/bad\n",
    ] { assert!(destination_reference(value).is_err(),"accepted {value:?}"); }
    for value in ["//decoded-remote/music","/tmp/bad\0","/tmp/\u{fffd}","relative"] {
        assert!(decoded_destination_path(value).is_err());
    }
    assert_eq!(decoded_destination_path("/tmp/space #?%").unwrap(),PathBuf::from("/tmp/space #?%"));
}
