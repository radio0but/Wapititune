// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit export of a newly tagged local copy. Originals never opened for writes.
use lofty::{
    config::{ParseOptions, WriteOptions},
    file::{AudioFile, FileType, TaggedFileExt},
    probe::Probe,
    tag::items::Timestamp,
    tag::{Accessor, ItemKey, Tag},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, Read, Seek, SeekFrom},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
const FIELDS: &[(&str, ItemKey)] = &[
    ("Name", ItemKey::TrackTitle),
    ("Artist", ItemKey::TrackArtist),
    ("Album", ItemKey::AlbumTitle),
    ("Album Artist", ItemKey::AlbumArtist),
    ("Genre", ItemKey::Genre),
    ("Composer", ItemKey::Composer),
    ("Grouping", ItemKey::ContentGroup),
    ("Comments", ItemKey::Comment),
];
fn read(path: &Path) -> Result<File, String> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Source is not a regular file".into());
    }
    Ok(f)
}
fn digest_reader(mut reader: impl Read) -> Result<String, String> {
    let mut hash = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn audio_digest(path: &Path, kind: FileType) -> Result<String, String> {
    let mut f = read(path)?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let mut head = [0; 12];
    if kind == FileType::Wav {
        f.read_exact(&mut head).map_err(|e| e.to_string())?;
        if &head[..4] != b"RIFF" || &head[8..] != b"WAVE" {
            return Err("Unsupported WAV container".into());
        }
        let mut pieces = Vec::new();
        while f.stream_position().map_err(|e| e.to_string())? + 8 <= len {
            let mut h = [0; 8];
            f.read_exact(&mut h).map_err(|e| e.to_string())?;
            let size = u32::from_le_bytes(h[4..].try_into().unwrap()) as u64;
            let start = f.stream_position().map_err(|e| e.to_string())?;
            let end = start
                .checked_add(size + size % 2)
                .filter(|n| *n <= len)
                .ok_or("Invalid WAV chunk size")?;
            if &h[..4] == b"data" || &h[..4] == b"fmt " {
                pieces.push((h[..4].to_vec(), size, digest_reader((&mut f).take(size))?));
            }
            f.seek(SeekFrom::Start(end)).map_err(|e| e.to_string())?;
        }
        if !pieces.iter().any(|p| p.0 == b"fmt ") || !pieces.iter().any(|p| p.0 == b"data") {
            return Err("WAV audio chunks missing".into());
        }
        Ok(format!("{pieces:?}"))
    } else if kind == FileType::Flac {
        f.read_exact(&mut head[..4]).map_err(|e| e.to_string())?;
        if &head[..4] != b"fLaC" {
            return Err("Unsupported FLAC envelope".into());
        }
        let mut info = None;
        for _ in 0..128 {
            f.read_exact(&mut head[..4]).map_err(|e| e.to_string())?;
            let last = head[0] & 0x80 != 0;
            let typ = head[0] & 0x7f;
            let n = u32::from_be_bytes([0, head[1], head[2], head[3]]) as u64;
            let end = f
                .stream_position()
                .map_err(|e| e.to_string())?
                .checked_add(n)
                .filter(|e| *e <= len)
                .ok_or("Invalid FLAC metadata length")?;
            if typ == 0 {
                if n != 34 {
                    return Err("Invalid STREAMINFO".into());
                }
                info = Some(digest_reader((&mut f).take(n))?)
            }
            f.seek(SeekFrom::Start(end)).map_err(|e| e.to_string())?;
            if last {
                return Ok(format!(
                    "{}:{}",
                    info.ok_or("Missing STREAMINFO")?,
                    digest_reader(f)?
                ));
            }
        }
        Err("FLAC metadata limit exceeded".into())
    } else if kind == FileType::Mpeg {
        f.read_exact(&mut head[..10]).map_err(|e| e.to_string())?;
        let mut start = 0;
        if &head[..3] == b"ID3" {
            if head[6..10].iter().any(|b| *b >= 128) {
                return Err("Invalid ID3 size".into());
            }
            start = 10 + head[6..10].iter().fold(0u64, |n, b| (n << 7) | (*b as u64));
            if head[3] == 4 && head[5] & 0x10 != 0 {
                start += 10
            }
        }
        let mut end = len;
        if len >= 128 {
            f.seek(SeekFrom::End(-128)).map_err(|e| e.to_string())?;
            f.read_exact(&mut head[..3]).map_err(|e| e.to_string())?;
            if &head[..3] == b"TAG" {
                end -= 128
            }
        }
        if start >= end {
            return Err("Invalid MPEG audio range".into());
        }
        f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
        f.read_exact(&mut head[..2]).map_err(|e| e.to_string())?;
        if head[0] != 0xff || head[1] & 0xe0 != 0xe0 {
            return Err("Unsupported MPEG header".into());
        }
        f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
        digest_reader(f.take(end - start))
    } else if kind == FileType::Mp4 {
        let mut pieces = Vec::new();
        while f.stream_position().map_err(|e| e.to_string())? + 8 <= len {
            let start = f.stream_position().map_err(|e| e.to_string())?;
            let mut h = [0u8; 8];
            f.read_exact(&mut h).map_err(|e| e.to_string())?;
            let mut n = u32::from_be_bytes(h[..4].try_into().unwrap()) as u64;
            if n == 1 {
                let mut size = [0; 8];
                f.read_exact(&mut size).map_err(|e| e.to_string())?;
                n = u64::from_be_bytes(size)
            } else if n == 0 {
                n = len - start
            }
            let pos = f.stream_position().map_err(|e| e.to_string())?;
            let end = start
                .checked_add(n)
                .filter(|e| *e >= pos && *e <= len)
                .ok_or("Invalid MP4 box size")?;
            if &h[4..] == b"mdat" {
                pieces.push(digest_reader((&mut f).take(end - pos))?)
            }
            f.seek(SeekFrom::Start(end)).map_err(|e| e.to_string())?;
        }
        if pieces.is_empty() {
            return Err("MP4 data box missing".into());
        }
        Ok(format!("{pieces:?}"))
    } else {
        Err("Unsupported tagged-copy format".into())
    }
}
fn source_and_meta(catalog: &Path, id: &str) -> Result<(PathBuf, Value), String> {
    let m = crate::catalog::track_metadata(catalog, id)?;
    let source = crate::catalog::decode_local_file_uri(
        m["Location"].as_str().ok_or("No local media path")?,
    )?;
    Ok((source, m))
}
fn inspect(path: &Path) -> Result<lofty::file::TaggedFile, String> {
    Probe::new(BufReader::new(read(path)?))
        .guess_file_type()
        .map_err(|e| e.to_string())?
        .options(ParseOptions::new().read_cover_art(true))
        .read()
        .map_err(|e| e.to_string())
}
fn desired(meta: &Value) -> Value {
    let mut patch = serde_json::Map::new();
    for (k, _) in FIELDS {
        if let Some(v) = meta[*k].as_str() {
            patch.insert((*k).into(), json!(v));
        }
    }
    for k in [
        "Year",
        "Track Number",
        "Track Count",
        "Disc Number",
        "Disc Count",
    ] {
        if let Some(v) = meta[k].as_u64().filter(|v| *v <= 65535) {
            patch.insert(k.into(), json!(v));
        }
    }
    Value::Object(patch)
}
pub fn preview(catalog: &Path, id: &str) -> Result<Value, String> {
    let (source, meta) = source_and_meta(catalog, id)?;
    let file = inspect(&source)?;
    let kind = file.file_type();
    if !matches!(
        kind,
        FileType::Wav | FileType::Flac | FileType::Mpeg | FileType::Mp4
    ) {
        return Err("Tagged copies supported for WAV, FLAC, MP3 and M4A only".into());
    }
    Ok(
        json!({"source":source,"format":format!("{kind:?}"),"fields":desired(&meta),"original_untouched":true,"rating_catalog_only":true}),
    )
}
pub fn export_copy(catalog: &Path, id: &str, dest: &Path) -> Result<Value, String> {
    export_copy_with_art(catalog, id, dest, false)
}
pub fn export_copy_with_art(
    catalog: &Path,
    id: &str,
    dest: &Path,
    with_art: bool,
) -> Result<Value, String> {
    let artwork = if with_art {
        Some(crate::catalog::get_artwork(catalog, id)?.ok_or("No selected artwork to embed")?)
    } else {
        None
    };
    let (source, meta) = source_and_meta(catalog, id)?;
    let original = inspect(&source)?;
    let kind = original.file_type();
    let extension = match kind {
        FileType::Wav => "wav",
        FileType::Flac => "flac",
        FileType::Mpeg
            if source
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("mp3")) =>
        {
            "mp3"
        }
        FileType::Mp4
            if source
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("m4a")) =>
        {
            "m4a"
        }
        _ => return Err("Tagged copies supported for WAV, FLAC, MP3 and M4A only".into()),
    };
    if dest
        .extension()
        .and_then(|x| x.to_str())
        .is_none_or(|x| !x.eq_ignore_ascii_case(extension))
    {
        return Err(format!("Choose a new .{extension} destination"));
    }
    if fs::symlink_metadata(dest).is_ok() {
        return Err("Destination exists; no overwrite".into());
    }
    let before = digest_reader(read(&source)?)?;
    let audio = audio_digest(&source, kind)?;
    let parent = dest.parent().ok_or("Destination parent required")?;
    let mut temp = None;
    for n in 0..100 {
        let p = parent.join(format!(
            ".rockdock-tags-{}-{n}.{extension}",
            std::process::id()
        ));
        match OpenOptions::new()
            .read(true)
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
    let (staged, mut out) = temp.ok_or("Unable to create staging file")?;
    let result = (|| {
        std::io::copy(&mut read(&source)?, &mut out).map_err(|e| e.to_string())?;
        out.sync_all().map_err(|e| e.to_string())?;
        drop(out);
        if digest_reader(read(&staged)?)? != before {
            return Err("Source changed during copy".into());
        }
        let mut tagfile = inspect(&staged)?;
        if tagfile.primary_tag().is_none() {
            tagfile.insert_tag(Tag::new(kind.primary_tag_type()));
        }
        let tag = tagfile.primary_tag_mut().ok_or("Primary tag unavailable")?;
        let desired = desired(&meta);
        for (key, item) in FIELDS {
            if let Some(text) = desired[*key].as_str() {
                if !tag.insert_text(item.clone(), text.into()) {
                    return Err(format!("Unsupported tag field: {key}"));
                }
            }
        }
        if let Some(n) = desired["Year"].as_u64() {
            tag.set_date(Timestamp {
                year: n as u16,
                ..Default::default()
            });
        }
        if let Some(n) = desired["Track Number"].as_u64() {
            tag.set_track(n as u32)
        }
        if let Some(n) = desired["Track Count"].as_u64() {
            tag.set_track_total(n as u32)
        }
        if let Some(n) = desired["Disc Number"].as_u64() {
            tag.set_disk(n as u32)
        }
        if let Some(n) = desired["Disc Count"].as_u64() {
            tag.set_disk_total(n as u32)
        }
        if let Some(ref bytes) = artwork {
            use lofty::picture::{Picture, PictureType};
            let mut picture = Picture::from_reader(&mut std::io::Cursor::new(bytes))
                .map_err(|e| e.to_string())?;
            if kind == FileType::Mp4 {
                // MP4 covr has no picture-type field; first cover is displayed.
                picture.set_pic_type(PictureType::Other);
                tag.set_picture(0, picture);
            } else {
                picture.set_pic_type(PictureType::CoverFront);
                tag.remove_picture_type(PictureType::CoverFront);
                tag.push_picture(picture);
            }
        }
        tagfile
            .save_to_path(&staged, WriteOptions::default())
            .map_err(|e| e.to_string())?;
        let check = inspect(&staged)?;
        if check.properties().duration() != original.properties().duration()
            || check.properties().sample_rate() != original.properties().sample_rate()
            || check.properties().channels() != original.properties().channels()
        {
            return Err("Audio properties changed; copy not published".into());
        }
        let tag = check.primary_tag().ok_or("Tags absent after write")?;
        for (key, item) in FIELDS {
            if let Some(expected) = desired[*key].as_str() {
                if tag.get_string(item.clone()) != Some(expected) {
                    return Err(format!("Tag verification failed: {key}"));
                }
            }
        }
        for (key, actual) in [
            ("Year", tag.date().map(|d| d.year as u32)),
            ("Track Number", tag.track()),
            ("Track Count", tag.track_total()),
            ("Disc Number", tag.disk()),
            ("Disc Count", tag.disk_total()),
        ] {
            if let Some(expected) = desired[key].as_u64() {
                if actual.map(u64::from) != Some(expected) {
                    return Err(format!("Numeric tag verification failed: {key}"));
                }
            }
        }
        if let Some(ref bytes) = artwork {
            use lofty::picture::PictureType;
            if !tag.pictures().iter().any(|p| {
                p.pic_type()
                    == if kind == FileType::Mp4 {
                        PictureType::Other
                    } else {
                        PictureType::CoverFront
                    }
                    && p.data() == bytes
            }) {
                return Err("Embedded cover verification failed".into());
            }
        }
        if audio_digest(&staged, kind)? != audio {
            return Err("Audio data changed; copy not published".into());
        }
        if digest_reader(read(&source)?)? != before {
            return Err("Original changed externally; copy not published".into());
        }
        File::open(&staged)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
        fs::hard_link(&staged, dest).map_err(|e| e.to_string())?;
        Ok(
            json!({"destination":dest,"format":extension,"fields":desired,"audio_data_verified":true,"source_sha256":before,"source_untouched":true,"cover_embedded":with_art}),
        )
    })();
    let _ = fs::remove_file(&staged);
    result
}
