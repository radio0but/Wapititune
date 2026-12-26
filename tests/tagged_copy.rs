// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{catalog, tags};
use serde_json::json;
use std::fs;
fn wav() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(b"RIFF");
    b.extend(1636u32.to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(8000u32.to_le_bytes());
    b.extend(16000u32.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(1600u32.to_le_bytes());
    b.extend([0; 1600]);
    b
}
#[test]
fn tagged_copies_preserve_four_formats_audio_and_originals() {
    let dir = std::env::temp_dir().join(format!("rockdock-tagged-copies-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for (ext, bytes) in [
        ("wav", wav()),
        (
            "flac",
            include_bytes!("fixtures/synthetic-silence.flac").to_vec(),
        ),
        (
            "mp3",
            include_bytes!("fixtures/synthetic-silence.mp3").to_vec(),
        ),
        (
            "m4a",
            include_bytes!("fixtures/synthetic-silence.m4a").to_vec(),
        ),
    ] {
        let source = dir.join(format!("source.{ext}"));
        let output = dir.join(format!("output.{ext}"));
        let db = dir.join(format!("{ext}.sqlite"));
        fs::write(&source, &bytes).unwrap();
        catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Fictional silent track","Artist":"Test","Album":"Silent album","Genre":"Rock","Album Artist":"Test group","Composer":"Fictional composer","Year":1978,"Track Number":2,"Track Count":3,"Disc Number":1,"Disc Count":1,"Comments":"Synthetic only","Location":format!("file://{}",source.display())}}}),&db).unwrap();
        let p = tags::preview(&db, "1").unwrap();
        assert_eq!(p["original_untouched"], true);
        let cover = dir.join(format!("cover-{ext}.png"));
        let hex = "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360606060000000050001a5f645400000000049454e44ae426082";
        let art = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        fs::write(&cover, &art).unwrap();
        catalog::set_artwork(&db, "1", &cover).unwrap();
        let r = tags::export_copy_with_art(&db, "1", &output, true)
            .unwrap_or_else(|e| panic!("{ext}: {e}"));
        assert_eq!(r["cover_embedded"], true);
        assert_eq!(r["audio_data_verified"], true);
        assert_eq!(fs::read(&source).unwrap(), bytes);
        assert_ne!(fs::read(&output).unwrap(), bytes);
        assert!(tags::export_copy(&db, "1", &output).is_err());
        assert!(tags::export_copy(&db, "1", &source).is_err());
    }
    fs::remove_dir_all(dir).unwrap();
}
