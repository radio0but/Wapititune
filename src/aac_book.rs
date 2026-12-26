// SPDX-License-Identifier: AGPL-3.0-only
//! Exact, deliberately narrow AAC-LC audiobook MP4 profile validated against
//! controlled genuine iTunes 12.10.11.2 imports. No media payload is decoded
//! or written. Unknown layouts fail closed, including chaptered books.
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom};
const MAX_MOOV: usize = 32 * 1024 * 1024;
const MAX_ATOMS: usize = 4096;
const MAX_SAMPLES: u32 = 4_194_303;
const RATES: &[u32] = &[22050, 32000, 44100, 48000];
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Timing {
    pub sample_rate: u32,
    pub channels: u8,
    pub samples: u32,
    pub priming: u32,
    pub padding: u32,
    pub bitrate: u16,
    pub duration: u32,
}
impl Timing {
    pub(crate) fn valid(&self) -> bool {
        RATES.contains(&self.sample_rate)
            && matches!(self.channels, 1 | 2)
            && self.samples > 0
            && self.priming == 1024
            && self.padding < 1024
            && self
                .samples
                .checked_add(self.priming)
                .and_then(|n| n.checked_add(self.padding))
                .is_some_and(|n| n % 1024 == 0 && n / 1024 <= MAX_SAMPLES)
            && self.duration > 0
            && self.duration as u64 == 1000 * self.samples as u64 / self.sample_rate as u64
    }
}
fn be(b: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        b.get(p..p.checked_add(4)?)?.try_into().ok()?,
    ))
}
#[derive(Clone, Copy)]
struct Atom<'a> {
    tag: [u8; 4],
    body: &'a [u8],
}
fn atoms(mut b: &[u8]) -> Option<Vec<Atom<'_>>> {
    let mut result = Vec::new();
    while !b.is_empty() {
        let n = be(b, 0)? as usize;
        if n < 8 || n > b.len() || result.len() >= MAX_ATOMS {
            return None;
        }
        result.push(Atom {
            tag: b[4..8].try_into().ok()?,
            body: &b[8..n],
        });
        b = &b[n..];
    }
    Some(result)
}
fn one<'a>(a: &[Atom<'a>], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let mut found = a.iter().filter(|v| &v.tag == tag);
    let out = found.next()?.body;
    if found.next().is_some() {
        return None;
    }
    Some(out)
}
fn only(a: &[Atom<'_>], expected: &[[u8; 4]]) -> Option<()> {
    if a.len() != expected.len() || expected.iter().any(|k| one(a, k).is_none()) {
        return None;
    }
    Some(())
}
fn time_v0(b: &[u8], len: usize) -> Option<(u32, u32)> {
    if b.len() != len || be(b, 0)? != 0 {
        return None;
    }
    Some((be(b, 12)?, be(b, 16)?))
}
fn esds_lc(b: &[u8], rate: u32, channels: u8) -> Option<()> {
    // Only the observed 46-byte ES descriptor shape. Its bitrate words
    // may vary; object type, sample-rate index, channel count and frame
    // length flag must match the exact LC profile.
    if b.len() != 46
        || b[..22]
            != [
                0, 0, 0, 0, 3, 128, 128, 128, 37, 0, 1, 0, 4, 128, 128, 128, 23, 64, 21, 0, 0, 0,
            ]
        || b[30..35] != [5, 128, 128, 128, 5]
        || b[37..] != [86, 229, 0, 6, 128, 128, 128, 1, 2]
    {
        return None;
    }
    let asc = u16::from_be_bytes([b[35], b[36]]);
    let rates = [
        96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
    ];
    if asc >> 11 != 2
        || rates.get(((asc >> 7) & 15) as usize) != Some(&rate)
        || ((asc >> 3) & 15) as u8 != channels
        || asc & 7 != 0
    {
        return None;
    }
    Some(())
}
/// Walk a bounded subset of ISO MP4. A single contiguous self-contained audio
/// chunk, observed roll pre-roll table and one exact v0 edit list are required.
/// No mdat bytes are read. The caller has already verified AAC-LC, explicit
/// stik=2, 1/2 channels, no DRM and the stable local descriptor with Lofty.
pub(crate) fn inspect<R: Read + Seek>(
    reader: &mut R,
    len: u64,
    rate: u32,
    channels: u8,
) -> Option<Timing> {
    if len == 0 || len > u32::MAX as u64 || !RATES.contains(&rate) || !matches!(channels, 1 | 2) {
        return None;
    }
    let mut at = 0;
    let mut count = 0;
    let mut body = None;
    let mut mdat = None;
    let mut ftyp = false;
    while at < len {
        count += 1;
        if count > MAX_ATOMS {
            return None;
        }
        let mut header = [0u8; 8];
        reader.seek(SeekFrom::Start(at)).ok()?;
        reader.read_exact(&mut header).ok()?;
        let n = be(&header, 0)? as u64;
        let end = at.checked_add(n)?;
        if n < 8 || end > len {
            return None;
        }
        match &header[4..8] {
            b"ftyp" if !ftyp && at == 0 && n == 28 => {
                let mut f = [0u8; 20];
                reader.read_exact(&mut f).ok()?;
                if &f != b"M4A \0\0\x02\0M4A isomiso2" {
                    return None;
                }
                ftyp = true;
            }
            b"free" => {}
            b"mdat" if mdat.is_none() => mdat = Some((at + 8, n - 8)),
            b"moov" if body.is_none() && n - 8 <= MAX_MOOV as u64 => {
                let mut b = vec![0u8; (n - 8) as usize];
                reader.read_exact(&mut b).ok()?;
                body = Some(b);
            }
            _ => return None,
        }
        at = end;
    }
    if !ftyp || at != len {
        return None;
    }
    let (data_offset, data_size) = mdat?;
    let bytes = body?;
    let moov = atoms(&bytes)?;
    only(&moov, &[*b"mvhd", *b"trak", *b"udta"])?;
    let (movie_rate, segment) = time_v0(one(&moov, b"mvhd")?, 100)?;
    if movie_rate != rate || segment == 0 {
        return None;
    }
    let trak = atoms(one(&moov, b"trak")?)?;
    only(&trak, &[*b"tkhd", *b"edts", *b"mdia"])?;
    let tkhd = one(&trak, b"tkhd")?;
    if tkhd.len() != 84 || tkhd[0] != 0 || be(tkhd, 20)? != segment {
        return None;
    }
    let edts = atoms(one(&trak, b"edts")?)?;
    only(&edts, &[*b"elst"])?;
    let elst = one(&edts, b"elst")?;
    if elst.len() != 20
        || be(elst, 0)? != 0
        || be(elst, 4)? != 1
        || be(elst, 8)? != segment
        || be(elst, 12)? != 1024
        || be(elst, 16)? != 0x10000
    {
        return None;
    }
    let mdia = atoms(one(&trak, b"mdia")?)?;
    only(&mdia, &[*b"mdhd", *b"hdlr", *b"minf"])?;
    let (media_rate, decoded) = time_v0(one(&mdia, b"mdhd")?, 24)?;
    if media_rate != rate || decoded % 1024 != 0 {
        return None;
    }
    let padding = decoded.checked_sub(1024)?.checked_sub(segment)?;
    if padding >= 1024 {
        return None;
    }
    let hdlr = one(&mdia, b"hdlr")?;
    if be(hdlr, 0)? != 0 || hdlr.get(8..12)? != b"soun" {
        return None;
    }
    let minf = atoms(one(&mdia, b"minf")?)?;
    only(&minf, &[*b"smhd", *b"dinf", *b"stbl"])?;
    let smhd = one(&minf, b"smhd")?;
    if smhd != [0; 8] {
        return None;
    }
    let dinf = atoms(one(&minf, b"dinf")?)?;
    only(&dinf, &[*b"dref"])?;
    let dref = one(&dinf, b"dref")?;
    if dref
        != [
            0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 12, b'u', b'r', b'l', b' ', 0, 0, 0, 1,
        ]
    {
        return None;
    }
    let stbl = atoms(one(&minf, b"stbl")?)?;
    only(
        &stbl,
        &[
            *b"stsd", *b"stts", *b"stsc", *b"stsz", *b"stco", *b"sgpd", *b"sbgp",
        ],
    )?;
    let stsd = one(&stbl, b"stsd")?;
    if be(stsd, 0)? != 0 || be(stsd, 4)? != 1 {
        return None;
    }
    let descriptions = atoms(stsd.get(8..)?)?;
    only(&descriptions, &[*b"mp4a"])?;
    let mp4a = one(&descriptions, b"mp4a")?;
    if mp4a.get(..16)? != [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]
        || mp4a.get(16..24)? != [0, channels, 0, 16, 0, 0, 0, 0]
        || be(mp4a, 24)? != rate.checked_mul(65536)?
    {
        return None;
    }
    let a = atoms(mp4a.get(28..)?)?;
    only(&a, &[*b"esds"])?;
    esds_lc(one(&a, b"esds")?, rate, channels)?;
    let n = decoded / 1024;
    if n == 0 || n > MAX_SAMPLES {
        return None;
    }
    let stts = one(&stbl, b"stts")?;
    if stts.len() != 16
        || be(stts, 0)? != 0
        || be(stts, 4)? != 1
        || be(stts, 8)? != n
        || be(stts, 12)? != 1024
    {
        return None;
    }
    let stsc = one(&stbl, b"stsc")?;
    if stsc.len() != 20
        || be(stsc, 0)? != 0
        || be(stsc, 4)? != 1
        || be(stsc, 8)? != 1
        || be(stsc, 12)? != n
        || be(stsc, 16)? != 1
    {
        return None;
    }
    let stco = one(&stbl, b"stco")?;
    if stco.len() != 12
        || be(stco, 0)? != 0
        || be(stco, 4)? != 1
        || be(stco, 8)? as u64 != data_offset
    {
        return None;
    }
    let stsz = one(&stbl, b"stsz")?;
    if stsz.len() != 12usize.checked_add(4usize.checked_mul(n as usize)?)?
        || be(stsz, 0)? != 0
        || be(stsz, 4)? != 0
        || be(stsz, 8)? != n
    {
        return None;
    }
    let mut size = 0u64;
    for chunk in stsz[12..].chunks_exact(4) {
        let v = be(chunk, 0)?;
        if v == 0 {
            return None;
        }
        size = size.checked_add(v as u64)?;
    }
    if size != data_size {
        return None;
    }
    let sgpd = one(&stbl, b"sgpd")?;
    if sgpd
        != [
            1, 0, 0, 0, b'r', b'o', b'l', b'l', 0, 0, 0, 2, 0, 0, 0, 1, 255, 255,
        ]
    {
        return None;
    }
    let sbgp = one(&stbl, b"sbgp")?;
    if sbgp.len() != 20
        || sbgp[..12] != [0, 0, 0, 0, b'r', b'o', b'l', b'l', 0, 0, 0, 1]
        || be(sbgp, 12)? != n
        || be(sbgp, 16)? != 1
    {
        return None;
    }
    let udta = atoms(one(&moov, b"udta")?)?;
    only(&udta, &[*b"meta"])?;
    let meta = one(&udta, b"meta")?;
    if be(meta, 0)? != 0 {
        return None;
    }
    let meta = atoms(meta.get(4..)?)?;
    only(&meta, &[*b"hdlr", *b"ilst"])?;
    let meta_handler = one(&meta, b"hdlr")?;
    if be(meta_handler, 0)? != 0 || meta_handler.get(8..12)? != b"mdir" {
        return None;
    }
    let ilst = atoms(one(&meta, b"ilst")?)?;
    // No chapter boxes, freeform conflicting gapless info, unknown metadata
    // atom layouts or unverified supplementary media. Known harmless text,
    // part numbers and embedded image are left unchanged in original file.
    let allowed = [
        *b"\xa9nam",
        *b"\xa9ART",
        *b"\xa9alb",
        *b"\xa9gen",
        *b"\xa9day",
        *b"\xa9cmt",
        *b"\xa9too",
        *b"trkn",
        *b"disk",
        *b"stik",
        *b"covr",
    ];
    if ilst
        .iter()
        .any(|a| !allowed.contains(&a.tag) || one(&ilst, &a.tag).is_none())
    {
        return None;
    }
    let stik = atoms(one(&ilst, b"stik")?)?;
    only(&stik, &[*b"data"])?;
    if one(&stik, b"data")? != [0, 0, 0, 21, 0, 0, 0, 0, 2] {
        return None;
    }
    let timing = Timing {
        sample_rate: rate,
        channels,
        samples: segment,
        priming: 1024,
        padding,
        bitrate: (size.checked_mul(8)?.checked_mul(rate as u64)? / (decoded as u64 * 1000))
            .try_into()
            .ok()?,
        duration: (segment as u64 * 1000 / rate as u64).try_into().ok()?,
    };
    timing.valid().then_some(timing)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn atom(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        out.extend_from_slice(tag);
        out.extend_from_slice(payload);
        out
    }
    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|n| n.to_be_bytes()).collect()
    }
    fn cat(values: Vec<Vec<u8>>) -> Vec<u8> {
        values.into_iter().flatten().collect()
    }
    // Metadata-only structural fixture; arbitrary zeros in the media payload
    // are never decoded. Actual AAC/iTunes oracle tests are separate.
    #[test]
    fn exact_single_chunk_metadata_fixture_recovers_timing() {
        let ftyp = atom(b"ftyp", b"M4A \0\0\x02\0M4A isomiso2");
        let free = atom(b"free", &[]);
        let mdat = atom(b"mdat", &[0u8; 20]);
        let offset = (ftyp.len() + free.len() + 8) as u32;
        let mut mvhd = vec![0u8; 100];
        mvhd[12..20].copy_from_slice(&words(&[44100, 1025]));
        let mut tkhd = vec![0u8; 84];
        tkhd[20..24].copy_from_slice(&1025u32.to_be_bytes());
        let mut mdhd = vec![0u8; 24];
        mdhd[12..20].copy_from_slice(&words(&[44100, 3072]));
        let mut audio_hdlr = vec![0u8; 24];
        audio_hdlr[8..12].copy_from_slice(b"soun");
        let mut meta_hdlr = vec![0u8; 24];
        meta_hdlr[8..12].copy_from_slice(b"mdir");
        let esds = [
            0, 0, 0, 0, 3, 128, 128, 128, 37, 0, 1, 0, 4, 128, 128, 128, 23, 64, 21, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 5, 128, 128, 128, 5, 0x12, 0x10, 86, 229, 0, 6, 128, 128, 128, 1, 2,
        ];
        let mut mp4a = vec![0; 28];
        mp4a[7] = 1;
        mp4a[17] = 2;
        mp4a[19] = 16;
        mp4a[24..28].copy_from_slice(&(44100u32 << 16).to_be_bytes());
        mp4a.extend(atom(b"esds", &esds));
        let stsd = atom(b"stsd", &cat(vec![words(&[0, 1]), atom(b"mp4a", &mp4a)]));
        let stbl = atom(
            b"stbl",
            &cat(vec![
                stsd,
                atom(b"stts", &words(&[0, 1, 3, 1024])),
                atom(b"stsc", &words(&[0, 1, 1, 3, 1])),
                atom(b"stsz", &words(&[0, 0, 3, 5, 7, 8])),
                atom(b"stco", &words(&[0, 1, offset])),
                atom(
                    b"sgpd",
                    &[
                        1, 0, 0, 0, b'r', b'o', b'l', b'l', 0, 0, 0, 2, 0, 0, 0, 1, 255, 255,
                    ],
                ),
                atom(
                    b"sbgp",
                    &cat(vec![words(&[0]), b"roll".to_vec(), words(&[1, 3, 1])]),
                ),
            ]),
        );
        let dinf = atom(
            b"dinf",
            &atom(
                b"dref",
                &cat(vec![words(&[0, 1]), atom(b"url ", &words(&[1]))]),
            ),
        );
        let minf = atom(b"minf", &cat(vec![atom(b"smhd", &[0; 8]), dinf, stbl]));
        let mdia = atom(
            b"mdia",
            &cat(vec![atom(b"mdhd", &mdhd), atom(b"hdlr", &audio_hdlr), minf]),
        );
        let edts = atom(
            b"edts",
            &atom(b"elst", &words(&[0, 1, 1025, 1024, 0x10000])),
        );
        let trak = atom(b"trak", &cat(vec![atom(b"tkhd", &tkhd), edts, mdia]));
        let ilst = atom(
            b"ilst",
            &atom(b"stik", &atom(b"data", &[0, 0, 0, 21, 0, 0, 0, 0, 2])),
        );
        let udta = atom(
            b"udta",
            &atom(
                b"meta",
                &cat(vec![words(&[0]), atom(b"hdlr", &meta_hdlr), ilst]),
            ),
        );
        let moov = atom(b"moov", &cat(vec![atom(b"mvhd", &mvhd), trak, udta]));
        let f = cat(vec![ftyp, free, mdat, moov]);
        assert_eq!(
            inspect(&mut std::io::Cursor::new(&f), f.len() as u64, 44100, 2),
            Some(Timing {
                sample_rate: 44100,
                channels: 2,
                samples: 1025,
                priming: 1024,
                padding: 1023,
                bitrate: 2,
                duration: 23
            })
        );
    }
    #[test]
    fn bounded_parser_refuses_invalid_headers_and_timing() {
        let mut huge = std::io::Cursor::new([0u8; 8]);
        assert!(inspect(&mut huge, u32::MAX as u64 + 1, 44100, 2).is_none());
        assert!(atoms(&[0, 0, 0, 0, b'm', b'o', b'o', b'v']).is_none());
        assert!(atoms(&[0, 0, 0, 32, b'm', b'o', b'o', b'v']).is_none());
        let bad = Timing {
            sample_rate: 44100,
            channels: 2,
            samples: u32::MAX,
            priming: 1024,
            padding: 1,
            bitrate: 1,
            duration: 97391548,
        };
        assert!(!bad.valid());
        let tiny = Timing {
            sample_rate: 44100,
            channels: 2,
            samples: 1,
            priming: 1024,
            padding: 1023,
            bitrate: 1,
            duration: 0,
        };
        assert!(!tiny.valid());
    }
    #[test]
    fn genuine_aac_book_controls_if_supplied() {
        let Ok(dir) = std::env::var("WAPITITUNE_BOOK_ORACLE_DIR") else {
            return;
        };
        let root = std::path::Path::new(&dir);
        for (filename, rate, ch, samples, padding, bitrate, duration) in [
            ("book.m4b", 44100, 2, 44100, 956, 2, 1000),
            ("bm2.m4b", 22050, 1, 44100, 956, 0, 2000),
            ("bs2.m4b", 48000, 2, 144000, 384, 2, 3000),
            ("qa.m4b", 44100, 1, 12345, 967, 1, 279),
            ("qb.m4b", 32000, 2, 7001, 167, 2, 218),
            ("qc.m4b", 48000, 2, 6144, 0, 3, 128),
            ("qe.m4b", 44100, 2, 1025, 1023, 4, 23),
            ("na.m4b", 44100, 2, 103219, 205, 126, 2340),
            ("nb.m4b", 22050, 1, 45678, 402, 48, 2071),
            ("nc.m4b", 48000, 2, 77777, 47, 189, 1620),
        ] {
            let bytes = std::fs::read(root.join(filename)).unwrap();
            let t = inspect(
                &mut std::io::Cursor::new(&bytes),
                bytes.len() as u64,
                rate,
                ch,
            )
            .expect(filename);
            assert_eq!(
                t,
                Timing {
                    sample_rate: rate,
                    channels: ch,
                    samples,
                    priming: 1024,
                    padding,
                    bitrate,
                    duration
                },
                "{filename}"
            );
            let mut mutated = bytes.clone();
            let off = mutated.windows(4).position(|s| s == b"elst").unwrap();
            mutated[off + 16..off + 20].copy_from_slice(&0u32.to_be_bytes());
            assert!(
                inspect(
                    &mut std::io::Cursor::new(&mutated),
                    mutated.len() as u64,
                    rate,
                    ch
                )
                .is_none()
            );
            assert!(
                inspect(
                    &mut std::io::Cursor::new(&bytes),
                    bytes.len() as u64 - 1,
                    rate,
                    ch
                )
                .is_none()
            );
            assert!(
                inspect(
                    &mut std::io::Cursor::new(&bytes),
                    bytes.len() as u64,
                    rate,
                    6
                )
                .is_none()
            );
            for (tag, other) in [
                (b"mp4a", b"enca"),
                (b"meta", b"chpl"),
                (b"udta", b"trak"),
                (b"stik", b"junk"),
            ] {
                let mut mutated = bytes.clone();
                let off = mutated.windows(4).position(|v| v == tag).unwrap();
                mutated[off..off + 4].copy_from_slice(other);
                assert!(
                    inspect(
                        &mut std::io::Cursor::new(&mutated),
                        mutated.len() as u64,
                        rate,
                        ch
                    )
                    .is_none()
                );
            }
            let mut mutated = bytes;
            let off = mutated.windows(4).position(|s| s == b"stco").unwrap();
            mutated[off + 12..off + 16].copy_from_slice(&u32::MAX.to_be_bytes());
            assert!(
                inspect(
                    &mut std::io::Cursor::new(&mutated),
                    mutated.len() as u64,
                    rate,
                    ch
                )
                .is_none()
            );
        }
        for (filename, rate, ch) in [
            ("bm.m4b", 22050, 1),
            ("bs.m4b", 48000, 2),
            ("qd.m4b", 48000, 2),
        ] {
            let bytes = std::fs::read(root.join(filename)).unwrap();
            assert!(
                inspect(
                    &mut std::io::Cursor::new(&bytes),
                    bytes.len() as u64,
                    rate,
                    ch
                )
                .is_none(),
                "{filename}"
            );
        }
    }
}
