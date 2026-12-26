// SPDX-License-Identifier: AGPL-3.0-only
//! Narrow read-only decoder for genuine iTunes 12.10.11.2 local .itc2 cache.
//! Do not infer album identity from a name or scan opaque store/download files.
use std::io::Write;
const MAX: usize = 8 * 1024 * 1024;
pub(crate) fn pid(value: &str) -> Option<u64> {
    if value.len() != 16 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let id = u64::from_str_radix(value, 16).ok()?;
    (id != 0).then_some(id)
}
pub(crate) fn components(library: u64, track: u64) -> [String; 7] {
    [
        "Album Artwork".into(),
        "Cache".into(),
        format!("{library:016X}"),
        format!("{:02}", track & 15),
        format!("{:02}", (track >> 4) & 15),
        format!("{:02}", (track >> 8) & 15),
        format!("{library:016X}-{track:016X}.itc2"),
    ]
}
fn word(b: &[u8], offset: usize) -> Option<usize> {
    Some(u32::from_be_bytes(b.get(offset..offset + 4)?.try_into().ok()?) as usize)
}
fn png_chunk(out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(data);
    let mut crc = !0u32;
    for b in name.iter().chain(data) {
        crc ^= *b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb88320 } else { 0 };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}
pub(crate) fn decode(bytes: &[u8], library: u64, track: u64) -> Option<Vec<u8>> {
    // The observed local v2 header is fixed length, three item variants. Reject
    // all unknown layouts rather than search for an embedded image signature.
    if bytes.len() > MAX
        || word(bytes, 0)? != 284
        || bytes.get(4..8)? != b"itch"
        || word(bytes, 8)? != 2
        || word(bytes, 12)? != 2
        || word(bytes, 16)? != 2
        || word(bytes, 20)? != 0
        || bytes.get(24..28)? != b"artw"
    {
        return None;
    }
    let mut pos = 284usize;
    let mut best = None;
    let mut count = 0;
    while pos < bytes.len() {
        count += 1;
        if count > 8 {
            return None;
        }
        let tail = bytes.get(pos..)?;
        let size = word(tail, 0)?;
        if size < 196 || size > tail.len() {
            return None;
        }
        let rec = &tail[..size];
        pos = pos.checked_add(size)?;
        if rec.get(4..8)? != b"item"
            || word(rec, 8)? != 196
            || word(rec, 12)? != 1
            || word(rec, 16)? != 2
            || word(rec, 20)? != 1
            || word(rec, 24)? != 0
            || rec.get(28..36)? != library.to_be_bytes()
            || rec.get(36..44)? != track.to_be_bytes()
            || rec.get(44..48)? != b"locl"
            || rec.get(48..52)? != b"bGRA"
        {
            return None;
        }
        let w = word(rec, 56)?;
        let h = word(rec, 60)?;
        let pixels = w.checked_mul(h)?.checked_mul(4)?;
        // Only square opaque images with zero crop/origin and exact packed rows.
        if !matches!(w, 128 | 256 | 320)
            || w != h
            || word(rec, 52)? != 0
            || word(rec, 64)? != 0
            || word(rec, 68)? != 0
            || word(rec, 72)? != 0
            || word(rec, 76)? != if w == 320 { 400 } else { w }
            || word(rec, 80)? != if w == 320 { 400 } else { w }
            || size != 196 + pixels
        {
            return None;
        }
        let raw = rec.get(196..)?;
        if !raw.chunks_exact(4).all(|p| p[3] == 255) {
            return None;
        }
        if best.as_ref().is_none_or(|(old, _)| w > *old) {
            best = Some((w, raw))
        }
    }
    let (w, raw) = best?;
    // Packed BGRA rows to PNG RGB. No external decoder/process, no cache write.
    let mut raster = Vec::with_capacity(w * (w * 3 + 1));
    for row in raw.chunks_exact(w * 4) {
        raster.push(0);
        for p in row.chunks_exact(4) {
            raster.extend_from_slice(&[p[2], p[1], p[0]])
        }
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    z.write_all(&raster).ok()?;
    let packed = z.finish().ok()?;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png_chunk(&mut png, b"IHDR", &ihdr);
    png_chunk(&mut png, b"IDAT", &packed);
    png_chunk(&mut png, b"IEND", &[]);
    Some(png)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pixel(png: &[u8], x: usize, y: usize) -> [u8; 3] {
        use std::io::Read;
        assert_eq!(png.get(37..41).unwrap(), b"IDAT");
        let size = word(png, 33).unwrap();
        let mut raster = Vec::new();
        flate2::read::ZlibDecoder::new(&png[41..41 + size])
            .read_to_end(&mut raster)
            .unwrap();
        let width = word(png, 16).unwrap();
        let p = y * (width * 3 + 1) + 1 + x * 3;
        raster[p..p + 3].try_into().unwrap()
    }
    #[test]
    fn synthetic_exact_layout_bounds_and_rgb() {
        let library = 0x123456789ABCDEF0u64;
        let track = 0xF1E2D3C4B5A69788u64;
        let mut data = vec![0; 284];
        let mut set =
            |offset: usize, x: u32| data[offset..offset + 4].copy_from_slice(&x.to_be_bytes());
        set(0, 284);
        set(8, 2);
        set(12, 2);
        set(16, 2);
        data[4..8].copy_from_slice(b"itch");
        data[24..28].copy_from_slice(b"artw");
        let mut rec = vec![0; 196 + 128 * 128 * 4];
        let n = rec.len() as u32;
        let mut set =
            |offset: usize, x: u32| rec[offset..offset + 4].copy_from_slice(&x.to_be_bytes());
        set(0, n);
        set(8, 196);
        set(12, 1);
        set(16, 2);
        set(20, 1);
        set(56, 128);
        set(60, 128);
        set(76, 128);
        set(80, 128);
        rec[4..8].copy_from_slice(b"item");
        rec[28..36].copy_from_slice(&library.to_be_bytes());
        rec[36..44].copy_from_slice(&track.to_be_bytes());
        rec[44..52].copy_from_slice(b"loclbGRA");
        for (i, p) in rec[196..].chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(if i < 128 * 64 {
                &[30, 20, 10, 255]
            } else {
                &[60, 50, 40, 255]
            });
        }
        data.extend_from_slice(&rec);
        let png = decode(&data, library, track).unwrap();
        assert_eq!(pixel(&png, 5, 5), [10, 20, 30]);
        assert_eq!(pixel(&png, 5, 127), [40, 50, 60]);
        assert!(decode(&data, library, track + 1).is_none());
        assert!(decode(&data[..data.len() - 1], library, track).is_none());
        let mut wrong = data.clone();
        wrong[284 + 44..284 + 48].copy_from_slice(b"unkn");
        assert!(decode(&wrong, library, track).is_none());
        wrong = data.clone();
        wrong[284 + 56..284 + 60].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(decode(&wrong, library, track).is_none());
        wrong = data;
        wrong[284 + 196 + 3] = 1;
        assert!(decode(&wrong, library, track).is_none());
    }
    #[test]
    fn genuine_cache_only_optional() {
        let Ok(path) = std::env::var("WAPITITUNE_CACHE_ONLY_LAB") else {
            return;
        };
        let root = std::path::Path::new(&path);
        let source = root.join("iTunes Library.itl");
        let cache = root.join("private-index");
        let rules = [crate::media_map::Rule {
            source: "Z:/lab/media".into(),
            destination: root.join("bare"),
        }];
        let info = crate::itl::direct_index(
            &source,
            &cache,
            &rules,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
        let cat = std::path::Path::new(info["catalog"].as_str().unwrap());
        let lib = crate::catalog::export_library(cat).unwrap();
        for (name, track, expected) in [
            ("Synthetic red", 0xAFEEAA0FFC09FEB4u64, [201, 30, 20]),
            ("Synthetic green", 0x18F90BC4FDD9C011, [30, 190, 20]),
            ("Synthetic blue", 0xB273384530DA7AE3, [31, 20, 210]),
            ("Synthetic asym", 0xE131148007C09305, [21, 180, 220]),
        ] {
            let (id, row) = lib["Tracks"]
                .as_object()
                .unwrap()
                .iter()
                .find(|(_, v)| v["Name"] == name)
                .unwrap();
            assert_eq!(pid(row["Persistent ID"].as_str().unwrap()), Some(track));
            let p =
                crate::catalog::decode_local_file_uri(row["Location"].as_str().unwrap()).unwrap();
            assert!(p.starts_with(root.join("bare")));
            assert!(p.is_file());
            let png = crate::catalog::get_artwork(cat, id)
                .unwrap()
                .expect("cache-only cover not recovered");
            assert_eq!(pixel(&png, 20, 20), expected, "{name}");
            if name == "Synthetic asym" {
                assert_eq!(pixel(&png, 20, 300), [210, 15, 31]);
                assert_eq!(pixel(&png, 300, 20), [201, 180, 11]);
            }
        }
    }
    #[test]
    fn genuine_cache_optional() {
        let Ok(path) = std::env::var("WAPITITUNE_LEGACY_CACHE_FIXTURE") else {
            return;
        };
        let library = 0x81FE878967708A79;
        let track = 0xAFEEAA0FFC09FEB4;
        let bytes = std::fs::read(path).unwrap();
        let png = decode(&bytes, library, track).unwrap();
        assert_eq!(word(&png, 16), Some(320));
        assert_eq!(word(&png, 20), Some(320));
        assert!(decode(&bytes, library, track + 1).is_none());
        assert!(decode(&bytes, library + 1, track).is_none());
        assert_eq!(components(library, track)[3..6], ["04", "11", "14"]);
    }
}
