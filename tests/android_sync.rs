// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::android_sync::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "wapititune-android-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("source")).unwrap();
        fs::create_dir(dir.join("target")).unwrap();
        Self(dir.canonicalize().unwrap())
    }
    fn tracks(&self) -> Vec<Track> {
        let src = self.0.join("source");
        let first = src.join("a.mp3");
        let second = src.join("b.flac");
        fs::write(&first, include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
        fs::write(&second, include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
        vec![
            Track {
                id: "a".into(),
                title: "Titre / ?".into(),
                artist: "Synthetic".into(),
                source: first,
            },
            Track {
                id: "b".into(),
                title: "Titre / ?".into(),
                artist: "Synthetic".into(),
                source: second,
            },
        ]
    }
    fn target(&self) -> PathBuf {
        self.0.join("target")
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn preview_select_apply_and_remove_only_managed() {
    let lab = Lab::new();
    let cancel = AtomicBool::new(false);
    let tracks = lab.tracks();
    let target = lab.target();
    fs::write(target.join("unrelated.mp3"), b"leave alone").unwrap();
    let lists = vec![Playlist {
        id: "mix".into(),
        title: "Rock".into(),
        tracks: vec!["a".into(), "b".into(), "a".into()],
    }];
    let select = Selection {
        playlists: ["mix".into()].into(),
        excluded_tracks: ["b".into()].into(),
        ..Default::default()
    };
    let p = plan(&target, &tracks, &lists, &select, &cancel).unwrap();
    assert_eq!(
        (
            p.preview.tracks,
            p.preview.playlists,
            p.preview.adds,
            p.preview.removes
        ),
        (1, 1, 2, 0)
    );
    assert!(!target.join(DIRECTORY).exists());
    let token = p.preview.token.clone();
    let p2 = plan(&target, &tracks, &lists, &select, &cancel).unwrap();
    assert_eq!(p2.preview.token, token);
    assert!(apply(p, "wrong", &cancel).is_err());
    let report = apply(p2, &token, &cancel).unwrap();
    let dir = target.join(DIRECTORY);
    let m3u = report
        .changes
        .iter()
        .find(|x| x.path.ends_with(".m3u8"))
        .unwrap();
    let audio = report
        .changes
        .iter()
        .find(|x| x.path.ends_with(".mp3"))
        .unwrap();
    assert_eq!(
        fs::read_to_string(dir.join(&m3u.path)).unwrap(),
        format!("#EXTM3U\n{}\n{}\n", audio.path, audio.path)
    );
    assert_eq!(
        fs::read(dir.join(&audio.path)).unwrap(),
        fs::read(&tracks[0].source).unwrap()
    );
    let selection = Selection {
        tracks: ["b".into()].into(),
        ..Default::default()
    };
    let removed = plan(&target, &tracks, &lists, &selection, &cancel).unwrap();
    assert_eq!(
        (
            removed.preview.tracks,
            removed.preview.adds,
            removed.preview.removes
        ),
        (1, 1, 2)
    );
    let token = removed.preview.token.clone();
    apply(removed, &token, &cancel).unwrap();
    assert!(!dir.join(&audio.path).exists());
    assert_eq!(
        fs::read(target.join("unrelated.mp3")).unwrap(),
        b"leave alone"
    );
    assert!(tracks.iter().all(|t| t.source.is_file()));
}
#[test]
fn reject_unowned_files_and_symlink() {
    let l = Lab::new();
    let c = AtomicBool::new(false);
    let t = l.tracks();
    let dest = l.target();
    let s = Selection {
        all_tracks: true,
        ..Default::default()
    };
    let directory = dest.join(DIRECTORY);
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("precious"), b"keep").unwrap();
    assert!(plan(&dest, &t, &[], &s, &c).is_err());
    assert_eq!(fs::read(directory.join("precious")).unwrap(), b"keep");
    fs::remove_dir_all(&directory).unwrap();
    std::os::unix::fs::symlink(l.0.join("source"), &directory).unwrap();
    assert!(plan(&dest, &t, &[], &s, &c).is_err());
    assert!(t[0].source.is_file());
}
#[test]
fn source_or_target_change_invalidates_plan() {
    let l = Lab::new();
    let c = AtomicBool::new(false);
    let t = l.tracks();
    let d = l.target();
    let s = Selection {
        all_tracks: true,
        ..Default::default()
    };
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    let token = p.preview.token.clone();
    fs::write(&t[0].source, b"changed").unwrap();
    assert!(apply(p, &token, &c).is_err());
    assert!(!d.join(DIRECTORY).exists());
    assert_eq!(fs::read(&t[0].source).unwrap(), b"changed");
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    let token = p.preview.token.clone();
    let report = apply(p, &token, &c).unwrap();
    let p = plan(&d, &t, &[], &Selection::default(), &c).unwrap();
    let token = p.preview.token.clone();
    let saved = d.join(DIRECTORY).join(&report.changes[0].path);
    fs::write(&saved, b"external").unwrap();
    assert!(apply(p, &token, &c).is_err());
    assert_eq!(fs::read(saved).unwrap(), b"external");
}
#[test]
fn nonexistent_and_cancelled_sources_fail_without_writes() {
    let l = Lab::new();
    let c = AtomicBool::new(false);
    let t = l.tracks();
    let d = l.target();
    assert!(
        plan(
            &d,
            &t,
            &[],
            &Selection {
                tracks: ["missing".into()].into(),
                ..Default::default()
            },
            &c
        )
        .is_err()
    );
    c.store(true, Ordering::Relaxed);
    assert!(
        plan(
            &d,
            &t,
            &[],
            &Selection {
                all_tracks: true,
                ..Default::default()
            },
            &c
        )
        .is_err()
    );
    assert!(!d.join(DIRECTORY).exists());
}

#[test]
fn unchanged_preview_update_and_cancel_are_honest() {
    let l = Lab::new();
    let c = AtomicBool::new(false);
    let t = l.tracks();
    let d = l.target();
    let s = Selection {
        all_tracks: true,
        ..Default::default()
    };
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    let token = p.preview.token.clone();
    apply(p, &token, &c).unwrap();
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    assert_eq!(p.preview.unchanged, 2);
    assert!(p.preview.changes.is_empty());
    let token = p.preview.token.clone();
    fs::write(&t[0].source, b"new source bytes").unwrap();
    assert!(apply(p, &token, &c).is_err());
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    assert_eq!(p.preview.updates, 1);
    assert_eq!(p.preview.unchanged, 1);
    let token = p.preview.token.clone();
    let saved = d.join(DIRECTORY).join(&p.preview.changes[0].path);
    let before = fs::read(&saved).unwrap();
    c.store(true, Ordering::Relaxed);
    assert!(apply(p, &token, &c).is_err());
    assert_eq!(fs::read(&saved).unwrap(), before);
    c.store(false, Ordering::Relaxed);
    let p = plan(&d, &t, &[], &s, &c).unwrap();
    let token = p.preview.token.clone();
    apply(p, &token, &c).unwrap();
    assert_eq!(fs::read(&saved).unwrap(), b"new source bytes");
    fs::write(d.join(DIRECTORY).join("other-file.mp3"), b"keep").unwrap();
    assert!(plan(&d, &t, &[], &Selection::default(), &c).is_err());
    assert_eq!(
        fs::read(d.join(DIRECTORY).join("other-file.mp3")).unwrap(),
        b"keep"
    );
}
#[test]
fn selected_destination_cannot_overlap_source_even_when_empty() {
    let l = Lab::new();
    let c = AtomicBool::new(false);
    let t = l.tracks();
    let source = l.0.join("source");
    let d = source.join("nested");
    fs::create_dir(&d).unwrap();
    for d in [&source, &d, &l.0] {
        assert!(plan(d, &t, &[], &Selection::default(), &c).is_err());
        assert!(!d.join(DIRECTORY).exists());
    }
}
#[test]
fn native_metadata_excludes_system_lists_and_preserves_order() {
    let lib = serde_json::json!({"Tracks":{"1":{"Track ID":1,"Name":"Silence","Artist":"Synthetic","Location":"file:///tmp/silence.mp3"},"2":{"Track ID":2,"Name":"Not audio","Location":"file:///tmp/movie.mkv"},"3":{"Track ID":3,"Name":"Spoken book","Audiobook":true,"Location":"file:///tmp/book.mp3"},"4":{"Track ID":4,"Name":"Podcast","Kind":"Podcast audio file","Location":"file:///tmp/podcast.m4a"},"5":{"Track ID":5,"Name":"Protected entry","Protected":true,"Location":"file:///tmp/protected.m4a"}},"Playlists":[{"Name":"System","Distinguished Kind":1,"Playlist Items":[{"Track ID":1}]},{"Name":"User","Playlist Persistent ID":"P","Playlist Items":[{"Track ID":1},{"Track ID":1}]}]});
    let (t, p) = catalogue_inputs(&lib).unwrap();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].artist, "Synthetic");
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].tracks, ["1", "1"]);
    assert_eq!(p[0].id, "P");
}
