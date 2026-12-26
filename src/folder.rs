// SPDX-License-Identifier: AGPL-3.0-only
//! Read-only local media metadata import. Does not decode/play, modify,
//! transfer or retrieve media from anywhere else.
use lofty::{
    config::ParseOptions,
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
    tag::{Accessor, ItemKey},
};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashSet,HashMap},
    fs::{self, Metadata, OpenOptions},
    io::{self, BufReader, Read, Seek, SeekFrom},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub struct ScanResult {
    pub library: Value,
    pub imported: usize,
    pub ignored: usize,
    pub existing_unchanged:usize,
    pub existing_changed:usize,
    pub existing_unverified:usize,
    pub warnings: Vec<Value>,
    pub recognized_unsupported:MediaOmissions,
    pub other_unscanned_files:usize,
}
/// Bounded exact URI examples plus complete count; examples are for review,
/// not an authorized import subset. A suffix is only a recognized media hint.
#[derive(Clone,Debug,Default,serde::Serialize)]
pub struct MediaOmissions{
    pub count:usize,
    pub examples:Vec<Value>,
}
impl MediaOmissions{
    pub(crate) fn record(&mut self,path:&Path,reason:&str){
        self.count+=1;
        if self.examples.len()<100{self.examples.push(json!({"uri":file_uri(path),"path":path.to_string_lossy(),"reason":reason}));}
    }
    pub(crate) fn refusal(&self)->String{
        format!("Native media selection refused: {} recognized potential media file(s) are not supported by native import; no ITL or copies written. Review compatible files separately. Examples (up to 100): {}",self.count,json!(self.examples))
    }
}
/// Local file identity and cheap change detector. This is not a content hash.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct SourceFingerprint {
    pub dev:u64,pub ino:u64,pub size:u64,pub mtime:i64,pub mtime_nsec:i64,pub ctime:i64,pub ctime_nsec:i64,
}
impl SourceFingerprint {
    pub(crate) fn from_metadata(m:&Metadata)->Self{Self{dev:m.dev(),ino:m.ino(),size:m.len(),mtime:m.mtime(),mtime_nsec:m.mtime_nsec(),ctime:m.ctime(),ctime_nsec:m.ctime_nsec()}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct KnownMedia {
    pub fingerprint:Option<SourceFingerprint>,
    pub size:Option<u64>,
}
#[derive(Default)]
struct ExistingCounts{unchanged:usize,changed:usize,unverified:usize}
fn skip_existing(path:&Path,meta:&Metadata,known:&HashMap<PathBuf,KnownMedia>,counts:&mut ExistingCounts,warnings:&mut Vec<Value>)->bool{
    let Some(previous)=known.get(path)else{return false};
    if let Some(fp)=&previous.fingerprint{
        if fp==&SourceFingerprint::from_metadata(meta){counts.unchanged+=1;}
        else{
            counts.changed+=1;
            if warnings.len()<1000{warnings.push(json!({"path":path.to_string_lossy(),"reason":"Identité, taille ou dates du fichier modifiées ; métadonnées du catalogue conservées"}))}
        }
    }else if previous.size.is_some_and(|size|size!=meta.len()){
        counts.changed+=1;
        if warnings.len()<1000{warnings.push(json!({"path":path.to_string_lossy(),"reason":"Taille du fichier modifiée ; métadonnées du catalogue conservées"}))}
    }else{counts.unverified+=1;}
    true
}
fn imported_at_utc() -> Option<String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let secs = libc::time_t::try_from(secs).ok()?;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: gmtime_r initializes caller-owned tm on success.
    let ptr = unsafe { libc::gmtime_r(&secs, tm.as_mut_ptr()) };
    if ptr.is_null() {
        return None;
    }
    let tm = unsafe { tm.assume_init() };
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    ))
}
fn stable_id(prefix: &[u8], path: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(prefix);
    h.update([0]);
    h.update(path);
    format!("{:X}", h.finalize())[..16].to_owned()
}
fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "mp3"
            | "flac"
            | "m4a"
            | "m4b"
            | "aac"
            | "alac"
            | "wav"
            | "wave"
            | "aif"
            | "aiff"
            | "aifc"
            | "ape"
            | "mpc"
            | "wv"
            | "ogg"
            | "oga"
            | "opus"
            | "spx"
    )
}
/// Recognized media-like suffixes the existing audio scanner does not
/// ingest. MP4 alone is ambiguous; do not infer actual video/codec or DRM.
pub(crate) fn recognized_unscanned_media(path:&Path)->bool{
    !supported(path)&&matches!(path.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),
        "mp4"|"m4v"|"mov"|"mkv"|"avi"|"webm"|"ogv"|"mpg"|"mpeg"|"wmv"|"flv"|"3gp"|"mts"|"m2ts"|"vob"|"ts"|
        "pdf"|"epub"|"ibooks"|"mobi"|"azw"|"azw3"|
        "m4p"|"m4r"|"aa"|"aax"|"mp2"|"mpga"|"mka"|"dsf"|"dff"|"ra"|"rm")
}
const UNSCANNED_MEDIA_REASON:&str="Recognized media-like suffix is not supported by this native scanner; content not examined";
fn file_uri(path: &Path) -> String {
    let mut result = String::from("file://localhost");
    use std::fmt::Write;
    for &b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            result.push(b as char)
        } else {
            write!(&mut result, "%{b:02X}").unwrap()
        }
    }
    result
}
// Lofty probes and parsers seek repeatedly within the same small header,
// ID3 and tail blocks. Plain BufReader::seek discards those buffered bytes,
// even for a rewind of one byte. Track the logical position and use
// seek_relative so in-buffer seeks do not trigger additional OS reads/seeks.
// The source is a validated regular descriptor; its size is snapshotted
// and the final fingerprint check still rejects any concurrent modification.
struct MetadataReader<R> {
    inner: BufReader<R>,
    pos: u64,
    len: u64,
}
impl<R: Read+Seek> MetadataReader<R> {
    fn new(inner:R,len:u64)->Self {
        Self{inner:BufReader::new(inner),pos:0,len}
    }
}
impl<R: Read+Seek> Read for MetadataReader<R> {
    fn read(&mut self,buf:&mut [u8])->io::Result<usize>{
        let n=self.inner.read(buf)?;
        self.pos+=n as u64;
        Ok(n)
    }
}
impl<R: Read+Seek> Seek for MetadataReader<R>{
    fn seek(&mut self,from:SeekFrom)->io::Result<u64>{
        let target=match from{
            SeekFrom::Start(n)=>Some(n),
            SeekFrom::Current(n)=>self.pos.checked_add_signed(n),
            SeekFrom::End(n)=>self.len.checked_add_signed(n),
        }.ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"invalid seek"))?;
        let delta=i128::from(target)-i128::from(self.pos);
        if let Ok(delta)=i64::try_from(delta){ self.inner.seek_relative(delta)?; }
        else { self.inner.seek(SeekFrom::Start(target))?; }
        self.pos=target;
        Ok(target)
    }
    fn stream_position(&mut self)->io::Result<u64>{Ok(self.pos)}
}
enum MetadataRead {
    Ready(Map<String,Value>),
    Recovery { file: fs::File, actual: Metadata, reason: String },
}
/// Preserve the explicit MP4 media-kind atom before Lofty converts the
/// container-specific tag to generic metadata. Absence, one typed integer,
/// and an unverified/ambiguous value are distinct. No additional disk read.
fn mp4_media_kind(mp4:&lofty::mp4::Mp4File)->Value{
    use lofty::mp4::{AtomData,AtomIdent};
    let Some(ilst)=mp4.ilst()else{return json!("absent")};
    let mut matches=ilst.into_iter().filter(|a|a.ident()==&AtomIdent::Fourcc(*b"stik"));
    let Some(atom)=matches.next()else{return json!("absent")};
    if matches.next().is_some(){return json!("invalid")}
    let mut values=atom.data();
    match (values.next(),values.next()){
        (Some(AtomData::SignedInteger(v)),None) if *v>=0=>json!(*v),
        (Some(AtomData::UnsignedInteger(v)),None)=>json!(*v),
        _=>json!("invalid"),
    }
}
fn media_metadata_first(path: &Path, expected: &Metadata) -> Result<MetadataRead, String> {
    // O_NOFOLLOW refuses a replaced final symlink; O_NONBLOCK avoids a
    // surprise blocking FIFO race. The opened file must still be the same
    // regular file whose metadata was enumerated.
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| e.to_string())?;
    let actual = f.metadata().map_err(|e| e.to_string())?;
    if !actual.is_file() || SourceFingerprint::from_metadata(&actual)!=SourceFingerprint::from_metadata(expected) {
        return Err("File changed while opening; skipped".into());
    }
    let options = ParseOptions::new().read_cover_art(false);
    let mut mp4_codec=None;let mut mp4_kind=None;let mut aac_book_timing=None;
    let tagged = match Probe::new(MetadataReader::new(&f,actual.len()))
        .guess_file_type()
        .map_err(|e| e.to_string())
        .and_then(|p| {
            if p.file_type()==Some(lofty::file::FileType::Mp4){
                let mut reader=p.into_inner();
                reader.seek(SeekFrom::Start(0)).map_err(|e|e.to_string())?;
                let mp4=lofty::mp4::Mp4File::read_from(&mut reader,options).map_err(|e|e.to_string())?;
                mp4_codec=mp4.properties().codec().map(|c|format!("{c:?}"));
                mp4_kind=Some(mp4_media_kind(&mp4));
                // Only the explicit, unprotected AAC-LC M4B profile is
                // eligible for exact timing interpretation. Other media
                // keep their read-only generic metadata as before.
                if path.extension().is_some_and(|e|e.eq_ignore_ascii_case("m4b"))&&mp4_kind==Some(json!(2))&&
                    mp4.properties().codec()==Some(lofty::mp4::Mp4Codec::AAC)&&
                    mp4.properties().audio_object_type()==Some(lofty::mp4::AudioObjectType::AacLowComplexity)&&!mp4.properties().is_drm_protected(){
                    if let (Some(rate),Some(channels))=(mp4.properties().sample_rate(),mp4.properties().channels()){
                        aac_book_timing=crate::aac_book::inspect(&mut reader,actual.len(),rate,channels);
                    }
                }
                Ok(mp4.into())
            }else{p.options(options).read().map_err(|e| e.to_string())}
        })
    {
        Ok(tagged) => tagged,
        Err(e) => {
            // FFprobe is an optional, strictly local MP3 metadata fallback.
            // The source is the same already validated read-only descriptor.
            if path
                .extension()
                .is_some_and(|v| v.eq_ignore_ascii_case("mp3"))
            {
                return Ok(MetadataRead::Recovery { file:f, actual, reason:e });
            }
            return Err(e.to_string());
        }
    };
    let mut m = Map::new();
    let primary = tagged.primary_tag().or_else(|| tagged.first_tag());
    let title = primary
        .and_then(|t| t.title().map(|v| v.into_owned()))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
    m.insert("Name".into(), json!(title));
    if let Some(tag) = primary {
        for (key, v) in [
            ("Artist", tag.artist()),
            ("Album", tag.album()),
            ("Genre", tag.genre()),
            ("Comments", tag.comment()),
        ] {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                m.insert(key.into(), json!(v));
            }
        }
        for (key, v) in [
            ("Track Number", tag.track()),
            ("Track Count", tag.track_total()),
            ("Disc Number", tag.disk()),
            ("Disc Count", tag.disk_total()),
        ] {
            if let Some(v) = v {
                m.insert(key.into(), json!(v));
            }
        }
        if let Some(d) = tag.date() {
            m.insert("Year".into(), json!(d.year));
            m.insert("RockDock Recording Date".into(), json!(d.to_string()));
        }
        for (key, item) in [
            ("Album Artist", ItemKey::AlbumArtist),
            ("Composer", ItemKey::Composer),
            ("Grouping", ItemKey::ContentGroup),
            ("Sort Name", ItemKey::TrackTitleSortOrder),
            ("Sort Artist", ItemKey::TrackArtistSortOrder),
            ("Sort Album", ItemKey::AlbumTitleSortOrder),
            ("Sort Album Artist", ItemKey::AlbumArtistSortOrder),
            ("Sort Composer", ItemKey::ComposerSortOrder),
        ] {
            if let Some(v) = tag.get_string(item) {
                m.insert(key.into(), json!(v));
            }
        }
        // Picard/Lofty distinguishes the recording ID from the release-track
        // ID; never substitute one for the other. Conflicting values are ignored.
        let ids=tag.get_strings(ItemKey::MusicBrainzRecordingId)
            .filter_map(crate::recommendations::mbid).collect::<std::collections::BTreeSet<_>>();
        if ids.len()==1{m.insert("MusicBrainz Recording ID".into(),json!(ids.iter().next()));}
        if let Some(lyrics) = tag
            .get_string(ItemKey::UnsyncLyrics)
            .or_else(|| tag.get_string(ItemKey::Lyrics))
            .filter(|s| s.len() <= 16384)
        {
            m.insert("Lyrics".into(), json!(lyrics));
        }
        if let Some(bpm) = tag
            .get_string(ItemKey::IntegerBpm)
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0 && *n <= 999)
        {
            m.insert("BPM".into(), json!(bpm));
        }
        if let Some(flag) = tag.get_string(ItemKey::FlagCompilation) {
            if ["1", "true", "yes"].contains(&flag.to_ascii_lowercase().as_str()) {
                m.insert("Compilation".into(), json!(true));
            }
        }
    }
    let p = tagged.properties();
    m.insert(
        "Total Time".into(),
        json!(u64::try_from(p.duration().as_millis()).unwrap_or(u64::MAX)),
    );
    for (key, v) in [
        ("Bit Rate", p.audio_bitrate()),
        ("Sample Rate", p.sample_rate()),
        ("Channels", p.channels().map(u32::from)),
        ("Bit Depth", p.bit_depth().map(u32::from)),
    ] {
        if let Some(v) = v {
            m.insert(key.into(), json!(v));
        }
    }
    m.insert("Size".into(), json!(actual.len()));
    m.insert("Location".into(), json!(file_uri(path)));
    m.insert("Kind".into(), json!(format!("{:?}", tagged.file_type())));
    if let Some(codec)=mp4_codec{m.insert("RockDock MP4 Codec".into(),json!(codec));}
    if let Some(kind)=mp4_kind{m.insert("RockDock MP4 Media Kind".into(),kind);}
    if let Some(timing)=aac_book_timing{
        m.insert("RockDock AAC Book Timing".into(),json!(timing));
        m.insert("RockDock AAC Book Source".into(),json!(file_uri(path)));
    }
    if SourceFingerprint::from_metadata(&f.metadata().map_err(|e|e.to_string())?)!=SourceFingerprint::from_metadata(&actual){
        return Err("File changed while parsing; skipped".into());
    }
    m.insert("RockDock Source Fingerprint".into(),json!(SourceFingerprint::from_metadata(&actual)));
    Ok(MetadataRead::Ready(m))
}
fn finish_metadata(read: &MetadataRead, path:&Path, cancel:&AtomicBool) -> Result<Map<String,Value>,String>{
    match read {
        MetadataRead::Ready(m)=>Ok(m.clone()),
        MetadataRead::Recovery{file,actual,reason}=>{
            let mut recovered = recover_mp3_metadata(file,path,actual,cancel).map_err(|_|reason.clone())?;
            if SourceFingerprint::from_metadata(&file.metadata().map_err(|e|e.to_string())?)!=SourceFingerprint::from_metadata(actual){
                return Err("File changed while parsing; skipped".into());
            }
            recovered.insert("RockDock Source Fingerprint".into(),json!(SourceFingerprint::from_metadata(actual)));
            recovered.insert("RockDock Metadata Fallback Reason".into(),json!(reason));
            Ok(recovered)
        }
    }
}
fn media_metadata(path:&Path, expected:&Metadata,cancel:&AtomicBool)->Result<Map<String,Value>,String>{
    match media_metadata_first(path,expected)? {
        MetadataRead::Ready(m)=>Ok(m),
        other=>finish_metadata(&other,path,cancel)
    }
}
/// A bounded optional recovery for malformed/nonstandard MP3 metadata.
/// No path argument based on media contents; no external protocols, no
/// playback, and no writes to the original descriptor.
fn recover_mp3_metadata(
    file: &fs::File,
    path: &Path,
    actual: &Metadata,
    cancel: &AtomicBool,
) -> Result<Map<String, Value>, String> {
    use std::io::{Read, Seek, SeekFrom};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    const MAX_OUTPUT: u64 = 256 * 1024;
    if cancel.load(Ordering::Relaxed) { return Err("Import annulé".into()); }
    let mut input = file.try_clone().map_err(|e| e.to_string())?;
    input.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut child = Command::new("/usr/bin/ffprobe")
        .args(["-v","error","-protocol_whitelist","file,pipe","-f","mp3","-probesize","8388608",
            "-analyzeduration","5000000","-select_streams","a:0","-show_entries",
            "format=format_name,duration,bit_rate:format_tags=title,artist,album,album_artist,genre,date,track,disc,composer,comment:stream=codec_name,sample_rate,channels,bit_rate",
            "-of","json","-i","/proc/self/fd/0"])
        .stdin(Stdio::from(input)).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "Optional ffprobe unavailable")?;
    let stdout = child.stdout.take().ok_or("No probe output")?;
    let reader = std::thread::spawn(move || -> Result<Vec<u8>, std::io::Error> {
        let mut bytes = Vec::new();
        stdout.take(MAX_OUTPUT + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    });
    let deadline = Instant::now() + Duration::from_secs(4);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if Instant::now() < deadline && !cancel.load(Ordering::Relaxed) => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break Err("MP3 probe timed out or failed");
            }
        }
    };
    let bytes = reader
        .join()
        .map_err(|_| "MP3 probe reader failed")?
        .map_err(|e| e.to_string())?;
    if !status?.success() || bytes.len() as u64 > MAX_OUTPUT {
        return Err("MP3 probe refused".into());
    }
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| "Invalid MP3 probe output")?;
    let stream = v["streams"]
        .as_array()
        .and_then(|a| a.first())
        .ok_or("No MP3 audio stream")?;
    if v["format"]["format_name"] != "mp3" || stream["codec_name"] != "mp3" {
        return Err("Not confirmed MP3".into());
    }
    let duration = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite() && *n > 0.0 && *n < 31_536_000.0)
        .ok_or("Invalid MP3 duration")?;
    let mut out = Map::new();
    let tags = v["format"]["tags"].as_object();
    let tag = |key: &str| -> Option<String> {
        tags?
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .and_then(|(_, v)| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 4096)
            .map(str::to_owned)
    };
    out.insert(
        "Name".into(),
        json!(tag("title").unwrap_or_else(|| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })),
    );
    for (key, target) in [
        ("artist", "Artist"),
        ("album", "Album"),
        ("album_artist", "Album Artist"),
        ("genre", "Genre"),
        ("composer", "Composer"),
        ("comment", "Comments"),
    ] {
        if let Some(value) = tag(key) {
            out.insert(target.into(), json!(value));
        }
    }
    for (key, num, total) in [
        ("track", "Track Number", "Track Count"),
        ("disc", "Disc Number", "Disc Count"),
    ] {
        if let Some(value) = tag(key) {
            let mut parts = value.split('/');
            if let Some(n) = parts
                .next()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|n| *n > 0)
            {
                out.insert(num.into(), json!(n));
            }
            if let Some(n) = parts
                .next()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|n| *n > 0)
            {
                out.insert(total.into(), json!(n));
            }
        }
    }
    if let Some(date) = tag("date") {
        if let Some(year) = date
            .get(..4)
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0 && *n <= 9999)
        {
            out.insert("Year".into(), json!(year));
        }
    }
    for (key, target) in [("sample_rate", "Sample Rate"), ("bit_rate", "Bit Rate")] {
        if let Some(n) = stream[key]
            .as_str()
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0)
        {
            out.insert(
                target.into(),
                json!(if key == "bit_rate" { n / 1000 } else { n }),
            );
        }
    }
    if let Some(n) = stream["channels"].as_u64().filter(|n| *n > 0 && *n <= 64) {
        out.insert("Channels".into(), json!(n));
    }
    out.insert(
        "Total Time".into(),
        json!((duration * 1000.0).round() as u64),
    );
    out.insert("Size".into(), json!(actual.len()));
    out.insert("Location".into(), json!(file_uri(path)));
    out.insert("Kind".into(), json!("Mpeg"));
    out.insert(
        "RockDock Metadata Source".into(),
        json!("ffprobe MP3 fallback"),
    );
    out.insert("RockDock Metadata Duration Verified".into(), json!(false));
    Ok(out)
}
// Ordinary Lofty reads stay serial; only exceptional, expensive FFprobe
// MP3 recovery is parallelized (default two workers). A small bounded queue
// preserves traversal order, file identities and deterministic Track IDs.
const METADATA_BATCH: usize = 32;
fn scan_workers() -> usize {
    let max=std::thread::available_parallelism().map_or(1,usize::from).min(4);
    std::env::var("ROCKDOCK_SCAN_WORKERS").ok().and_then(|v|v.parse::<usize>().ok())
        .unwrap_or(2).clamp(1,max)
}
struct PendingMedia { path:PathBuf, meta:Metadata, inspected:usize }
fn parse_batch(batch:&[PendingMedia],cancel:&AtomicBool,workers:usize)
    ->Result<Vec<Result<Map<String,Value>,String>>,String>
{
    let mut ordered=Vec::with_capacity(batch.len());
    let mut pending=Vec::new();
    for (i,item) in batch.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) { return Err("Import annulé; aucun catalogue créé".into()); }
        match media_metadata_first(&item.path,&item.meta) {
            Ok(MetadataRead::Ready(m))=>ordered.push(Some(Ok(m))),
            Ok(recovery)=>{pending.push((i,&item.path,recovery));ordered.push(None);}
            Err(e)=>ordered.push(Some(Err(e))),
        }
    }
    let recover=|(i,path,recovery):&(usize,&PathBuf,MetadataRead)|(*i,finish_metadata(recovery,path,cancel));
    if workers==1||pending.len()<2 {
        for item in &pending { let (i,outcome)=recover(item); ordered[i]=Some(outcome); }
    } else {
        std::thread::scope(|scope| {
            let size=pending.len().div_ceil(workers);
            let jobs=pending.chunks(size).map(|chunk|scope.spawn(||chunk.iter().map(recover).collect::<Vec<_>>())).collect::<Vec<_>>();
            for job in jobs {
                for (i,outcome) in job.join().map_err(|_|"Metadata recovery worker failed")? { ordered[i]=Some(outcome); }
            }
            Ok::<_,String>(())
        })?;
    }
    if cancel.load(Ordering::Relaxed) { return Err("Import annulé; aucun catalogue créé".into()); }
    ordered.into_iter().map(|item|item.ok_or_else(||"Missing metadata result".into())).collect()
}
/// Deterministic, recursive scan. Folder and file symlinks are skipped; hard
/// link aliases are deduplicated by device/inode. Distinct files, even with
/// equal titles or bytes, are retained; no expensive full audio hashing or
/// accidental deletion. Cancellation is checked between files/directories.
pub fn scan(
    root:&Path,cancel:&AtomicBool,progress:impl FnMut(usize,usize),
)->Result<ScanResult,String>{scan_with_known(root,cancel,&HashMap::new(),progress)}
/// Add-only scan: avoid opening already-referenced audio. Detect changes by
/// cheap identity/time/size metadata; do not update existing catalog tags.
pub fn scan_with_known(
    root:&Path,cancel:&AtomicBool,known:&HashMap<PathBuf,KnownMedia>,
    progress:impl FnMut(usize,usize),
)->Result<ScanResult,String>{scan_with_known_observed(root,cancel,known,progress,|_|Ok(()),false,None)}
/// Observe accepted rows only after metadata, fingerprint and stable IDs have
/// passed validation. Errors abort the scan; None is a successful terminal
/// barrier before any caller may publish an authoritative library.
pub fn scan_observed(
    root:&Path,cancel:&AtomicBool,progress:impl FnMut(usize,usize),
    observe:impl FnMut(Option<&Value>)->Result<(),String>,
)->Result<ScanResult,String>{scan_with_known_observed(root,cancel,&HashMap::new(),progress,observe,true,None)}
/// Bounded explicit review uses the parallel metadata scanner without
/// imposing a second full scan on normal native imports.
pub(crate) fn scan_native_review(root:&Path,cancel:&AtomicBool,progress:impl FnMut(usize,usize))->Result<ScanResult,String>{
    scan_with_known_observed(root,cancel,&HashMap::new(),progress,|_|Ok(()),false,Some(1_000_000))
}
fn scan_with_known_observed(
    root:&Path,cancel:&AtomicBool,known:&HashMap<PathBuf,KnownMedia>,
    mut progress:impl FnMut(usize,usize),mut observe:impl FnMut(Option<&Value>)->Result<(),String>,eager_first:bool,traversal_limit:Option<usize>,
)->Result<ScanResult,String>{
    if fs::symlink_metadata(root)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_symlink()
    {
        return Err("Choose the real directory, not a symbolic link".into());
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Source must be a directory".into());
    }
    let added = imported_at_utc();
    let namespace = stable_id(b"rockdock-folder-library-v1", root.as_os_str().as_bytes());
    let mut todo: Vec<PathBuf> = vec![root.clone()];
    let mut seen_dirs = HashSet::new();
    let mut seen_files = HashSet::new();
    let mut stable_ids = HashSet::new();
    let mut tracks = Map::new();
    let mut warnings = Vec::new();
    let mut recognized_unsupported=MediaOmissions::default();
    let mut other_unscanned_files=0usize;
    let mut ignored = 0usize;
    let mut inspected = 0usize;let mut traversed=0usize;
    let mut existing=ExistingCounts::default();
    let workers=scan_workers();
    let mut batch=Vec::with_capacity(METADATA_BATCH);
    macro_rules! flush {
        () => {
            for (item,outcome) in batch.iter().zip(parse_batch(&batch,cancel,workers)?) {
            match outcome {
                Ok(mut m) => {
                    let relative = item.path.strip_prefix(&root).map_err(|e| e.to_string())?;
                    let pid = stable_id(namespace.as_bytes(), relative.as_os_str().as_bytes());
                    if !stable_ids.insert(pid.clone()) {
                        return Err("Persistent ID collision; import aborted".into());
                    }
                    let id = tracks.len() + 1;
                    m.insert("Track ID".into(), json!(id));
                    if let Some(date) = &added {
                        m.insert("Date Added".into(), json!({"$type":"date","value":date}));
                    }
                    m.insert("Persistent ID".into(), json!(pid));
                    let row=Value::Object(m);observe(Some(&row))?;tracks.insert(id.to_string(),row);
                }
                Err(e) => warnings.push(json!({"path":item.path.to_string_lossy(),"uri":file_uri(&item.path),"reason":e})),
            }
            progress(item.inspected, tracks.len());
            }
            batch.clear();
        }
    }
    while let Some(dir) = todo.pop() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Import annulé; aucun catalogue créé".into());
        }
        flush!();
        let meta = match fs::symlink_metadata(&dir) {
            Ok(m) if m.is_dir() && !m.file_type().is_symlink() => m,
            _ => {
                warnings.push(json!({"path":dir.to_string_lossy(),"reason":"Directory became inaccessible or a symlink"}));
                continue;
            }
        };
        if !seen_dirs.insert((meta.dev(), meta.ino())) {
            continue;
        }
        if !dir.canonicalize().is_ok_and(|p| p.starts_with(&root)) {
            warnings.push(json!({"path":dir.to_string_lossy(),"reason":"Directory outside source root; skipped"}));
            continue;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) => {
                warnings.push(json!({"path":dir.to_string_lossy(),"reason":e.to_string()}));
                continue;
            }
        };
        let mut paths = Vec::new();
        for entry in entries {
            if cancel.load(Ordering::Relaxed){return Err("Import annulé; aucun catalogue créé".into())}
            if let Some(limit)=traversal_limit{traversed+=1;if traversed>limit{return Err("Compatibility review exceeded one million entries; choose a smaller folder".into())}}
            match entry {
                Ok(e) => paths.push(e.path()),
                Err(e) => {
                    warnings.push(json!({"path":dir.to_string_lossy(),"reason":e.to_string()}))
                }
            }
        }
        paths.sort();
        for path in paths {
            if cancel.load(Ordering::Relaxed) {
                return Err("Import annulé; aucun catalogue créé".into());
            }
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    flush!();
                    warnings.push(json!({"path":path.to_string_lossy(),"reason":e.to_string()}));
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                flush!();
                ignored += 1;
                warnings
                    .push(json!({"path":path.to_string_lossy(),"reason":"Symbolic link skipped"}));
                continue;
            }
            if meta.is_dir() {
                todo.push(path);
                continue;
            }
            if !meta.is_file() || !supported(&path) {
                if meta.is_file(){
                    if recognized_unscanned_media(&path){recognized_unsupported.record(&path,UNSCANNED_MEDIA_REASON)}
                    else{other_unscanned_files+=1}
                }
                ignored += 1;
                continue;
            }
            inspected += 1;
            if traversal_limit.is_some()&&inspected>100_000{return Err("Compatibility review exceeded 100000 audio candidates; choose a smaller folder".into())}
            let canonical=match path.canonicalize(){
                Ok(p) if p.starts_with(&root)=>p,
                _=>{flush!();warnings.push(json!({"path":path.to_string_lossy(),"reason":"File outside source root; skipped"}));continue}
            };
            if !seen_files.insert((meta.dev(), meta.ino())) {
                ignored += 1;
                continue;
            }
            if known.contains_key(&canonical) { flush!(); }
            if skip_existing(&canonical,&meta,known,&mut existing,&mut warnings){
                progress(inspected,tracks.len());continue;
            }
            batch.push(PendingMedia{path,meta,inspected});
            // Let the live preview see a first healthy row without waiting
            // for 32 cold HDD reads; keep ordinary/fallback batches intact.
            if batch.len()>=METADATA_BATCH || (eager_first&&tracks.is_empty()&&inspected<=4) { flush!(); }
        }
    }
    flush!();
    if cancel.load(Ordering::Relaxed) {
        return Err("Import annulé; aucun catalogue créé".into());
    }
    observe(None)?;
    if cancel.load(Ordering::Relaxed){return Err("Import annulé; aucun catalogue créé".into())}
    let imported = tracks.len();
    let recovered = tracks
        .values()
        .filter(|v| v["RockDock Metadata Source"] == "ffprobe MP3 fallback")
        .count();
    let library = json!({"Library Persistent ID":namespace,"Major Version":1,"Minor Version":1,
        "Application Version":"RockDock","Music Folder":file_uri(&root),"Tracks":tracks,
        "Playlists":[{"Name":"Musique","Playlist Persistent ID":stable_id(namespace.as_bytes(),b"music-root"),
            "Master":true,"Playlist Items":(1..=imported).map(|id|json!({"Track ID":id})).collect::<Vec<_>>() }],
        "RockDock Scan Warnings":warnings,"RockDock Metadata Recovery Count":recovered});
    Ok(ScanResult {
        library,
        imported,
        ignored,
        existing_unchanged:existing.unchanged,existing_changed:existing.changed,existing_unverified:existing.unverified,
        warnings,recognized_unsupported,other_unscanned_files,
    })
}

/// Copy/organize mode is explicitly opt-in. It requires a new destination
/// directory and a new catalog; original files are never moved or removed.
pub fn import_managed(
    source: &Path,
    media_dest: &Path,
    catalog_dest: &Path,
    cancel: &AtomicBool,
    progress: impl FnMut(&str, usize, usize),
) -> Result<ScanResult, String> {
    import_managed_observed(source,media_dest,catalog_dest,cancel,progress,|_|Ok(()))
}
pub fn import_managed_observed(
    source:&Path,media_dest:&Path,catalog_dest:&Path,cancel:&AtomicBool,
    mut progress:impl FnMut(&str,usize,usize),
    observe:impl FnMut(Option<&Value>)->Result<(),String>,
)->Result<ScanResult,String>{
    use std::os::unix::fs::DirBuilderExt;
    let mut scan = scan_observed(source, cancel, |a, b| progress("scan", a, b),observe)?;
    if scan.imported == 0 {
        return Err("Aucun fichier audio reconnu à copier".into());
    }
    let source = source.canonicalize().map_err(|e| e.to_string())?;
    let media_dest = resolve_new_output(media_dest)?;
    let catalog_dest = resolve_new_output(catalog_dest)?;
    if media_dest.starts_with(&source)
        || catalog_dest == media_dest
        || catalog_dest.starts_with(&media_dest)
    {
        return Err("Choisissez un nouveau dossier médias hors de la collection source, et une bibliothèque distincte.".into());
    }
    let media_parent = media_dest.parent().ok_or("Invalid media destination")?;
    let catalog_parent = catalog_dest.parent().ok_or("Invalid catalog destination")?;
    let tracks = scan.library["Tracks"]
        .as_object_mut()
        .ok_or("Invalid scan")?;
    let total = tracks.values().try_fold(0u64, |sum, track| {
        sum.checked_add(
            track
                .get("Size")
                .and_then(Value::as_u64)
                .ok_or("Missing size")?,
        )
        .ok_or("Media size exceeds supported range")
    })?;
    let reserve = 16 * 1024 * 1024u64;
    if free_bytes(media_parent)? < total.saturating_add(reserve) {
        return Err("Espace libre insuffisant pour copier la collection".into());
    }
    if free_bytes(catalog_parent)? < reserve {
        return Err("Espace libre insuffisant pour la bibliothèque".into());
    }
    let mut stage = None;
    for n in 0..100 {
        let path = media_parent.join(format!(".rockdock-media-{}-{n}.stage", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {
                stage = Some(path);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let stage = stage.ok_or("Unable to allocate staging directory")?;
    struct Stage(PathBuf, bool);
    impl Drop for Stage {
        fn drop(&mut self) {
            if self.1 {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
    }
    let mut staging = Stage(stage, true);
    let mut occupied = HashSet::new();
    let count = tracks.len();
    // Stage all copies and update only the derived metadata in memory.
    for (i, track) in tracks.values_mut().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Import annulé; aucune bibliothèque ni copie finale créée".into());
        }
        let old_uri = track["Location"]
            .as_str()
            .ok_or("Missing media path")?
            .to_owned();
        let path = crate::catalog::decode_local_file_uri(&old_uri)?;
        let canonical = path.canonicalize().map_err(|e| e.to_string())?;
        if !canonical.starts_with(&source)
            || canonical != path
            || fs::symlink_metadata(&path)
                .map_err(|e| e.to_string())?
                .file_type()
                .is_symlink()
        {
            return Err("Source moved or became a symbolic link after scan".into());
        }
        let artist = safe_segment(
            track["Artist"].as_str().unwrap_or("Artiste inconnu"),
            "Artiste inconnu",
        );
        let album = safe_segment(
            track["Album"].as_str().unwrap_or("Album inconnu"),
            "Album inconnu",
        );
        let stem = safe_segment(
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .as_ref(),
            "Morceau",
        );
        let ext = path
            .extension()
            .and_then(|v| v.to_str())
            .ok_or("Missing source extension")?;
        let mut rel = PathBuf::from(&artist)
            .join(&album)
            .join(format!("{stem}.{ext}"));
        if !occupied.insert(rel.to_string_lossy().to_lowercase()) {
            let pid = track["Persistent ID"]
                .as_str()
                .ok_or("Missing track identity")?;
            rel = PathBuf::from(&artist)
                .join(&album)
                .join(format!("{stem} ({pid}).{ext}"));
            if !occupied.insert(rel.to_string_lossy().to_lowercase()) {
                return Err("Unable to choose unique media name".into());
            }
        }
        let stage_file = staging.0.join(&rel);
        fs::create_dir_all(stage_file.parent().ok_or("Invalid staging path")?)
            .map_err(|e| e.to_string())?;
        let fingerprint:SourceFingerprint=serde_json::from_value(track["RockDock Source Fingerprint"].clone()).map_err(|_|"Missing source fingerprint")?;
        let hash=copy_verified(
            &canonical,
            &stage_file,
            track["Size"].as_u64().ok_or("Missing media size")?,
            &fingerprint,
            cancel,
        )?;
        track["RockDock Original Location"] = json!(old_uri);
        track["RockDock Original Source Fingerprint"]=json!(fingerprint);
        track["RockDock Managed Copy"]=json!(true);
        track["RockDock Copy SHA256"]=json!(hash);
        track["Location"] = json!(file_uri(&media_dest.join(&rel)));
        track["RockDock Source Fingerprint"]=json!(SourceFingerprint::from_metadata(&fs::metadata(&stage_file).map_err(|e|e.to_string())?));
        progress("copy", i + 1, count);
    }
    scan.library["Music Folder"] = json!(file_uri(&media_dest));
    scan.library["RockDock File Mode"] = json!("copy-organized");
    // Prepare a catalog in its destination filesystem before publishing
    // either output. Both are exclusively new names; no replacement.
    let mut temp_catalog = None;
    for n in 0..100 {
        let candidate = catalog_parent.join(format!(
            ".rockdock-catalog-{}-{n}.stage",
            std::process::id()
        ));
        if fs::symlink_metadata(&candidate).is_ok() {
            continue;
        }
        crate::catalog::build_catalog_cancellable(&scan.library, &candidate, cancel)?;
        temp_catalog = Some(candidate);
        break;
    }
    let temporary = temp_catalog.ok_or("Unable to allocate catalog staging file")?;
    struct TempFile(PathBuf);
    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }
    let temporary = TempFile(temporary);
    if cancel.load(Ordering::Relaxed) {
        return Err("Import annulé; aucun résultat final créé".into());
    }
    // Atomic no-replace rename of the new media directory. From this commit
    // point, cancellation no longer discards media. If the independent
    // catalog target is raced, retain the new verified media copies and
    // report their location instead of deleting a now-visible directory.
    rename_noreplace(&staging.0, &media_dest)?;
    staging.1 = false;
    fs::hard_link(&temporary.0,&catalog_dest).map_err(|e|format!("Copies vérifiées dans {} ; bibliothèque non publiée ({e}). Les originaux sont intacts.",media_dest.display()))?;
    Ok(scan)
}
fn resolve_new_output(path: &Path) -> Result<PathBuf, String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let name = path.file_name().ok_or("New destination name required")?;
    let result = parent.join(name);
    match fs::symlink_metadata(&result) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(result),
        Ok(_) => Err(format!(
            "Destination existe déjà; aucun écrasement: {}",
            result.display()
        )),
        Err(e) => Err(e.to_string()),
    }
}
fn safe_segment(value: &str, fallback: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.');
    if cleaned.is_empty() {
        return fallback.into();
    }
    let mut v = String::new();
    for ch in cleaned.chars() {
        if v.len() + ch.len_utf8() > 120 {
            break;
        }
        v.push(ch)
    }
    if v.is_empty() { fallback.into() } else { v }
}
fn free_bytes(parent: &Path) -> Result<u64, String> {
    let path = std::ffi::CString::new(parent.as_os_str().as_bytes()).map_err(|_| "Invalid path")?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: statvfs writes initialized storage on successful call.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let stats = unsafe { stats.assume_init() };
    Ok((stats.f_bavail as u64).saturating_mul(stats.f_frsize as u64))
}
fn rename_noreplace(from: &Path, to: &Path) -> Result<(), String> {
    let from =
        std::ffi::CString::new(from.as_os_str().as_bytes()).map_err(|_| "Invalid staging path")?;
    let to = std::ffi::CString::new(to.as_os_str().as_bytes())
        .map_err(|_| "Invalid destination path")?;
    // SAFETY: both paths are valid C strings. Linux RENAME_NOREPLACE prevents
    // even an empty destination directory from being replaced.
    if unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    } != 0
    {
        return Err(format!(
            "Media destination not published: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}
fn copy_verified(source: &Path, dest: &Path, size: u64, expected:&SourceFingerprint, cancel: &AtomicBool) -> Result<String, String> {
    use std::io::{Read, Write};
    let mut input = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(source)
        .map_err(|e| e.to_string())?;
    let before = input.metadata().map_err(|e| e.to_string())?;
    if !before.is_file() || before.len() != size || SourceFingerprint::from_metadata(&before)!=*expected {
        return Err("Source changed since folder scan".into());
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dest)
        .map_err(|e| e.to_string())?;
    let mut bytes = vec![0u8; 1024 * 1024];
    let mut source_hash = Sha256::new();
    let mut written = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Import annulé avant publication".into());
        }
        let n = input.read(&mut bytes).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        source_hash.update(&bytes[..n]);
        output.write_all(&bytes[..n]).map_err(|e| e.to_string())?;
        written = written.checked_add(n as u64).ok_or("Media size overflow")?;
    }
    let after = input.metadata().map_err(|e| e.to_string())?;
    if written != size
        || before.len() != after.len()
        || before.mtime() != after.mtime()
        || before.mtime_nsec() != after.mtime_nsec()
        || before.ctime() != after.ctime()
        || before.ctime_nsec() != after.ctime_nsec()
    {
        return Err("Source changed during copy; no output published".into());
    }
    output.sync_all().map_err(|e| e.to_string())?;
    let copy_fp=SourceFingerprint::from_metadata(&output.metadata().map_err(|e|e.to_string())?);
    drop(output);
    let mut verify=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(dest).map_err(|e|e.to_string())?;
    if SourceFingerprint::from_metadata(&verify.metadata().map_err(|e|e.to_string())?)!=copy_fp{return Err("Staged copy identity changed before verification".into())}
    let mut dest_hash = Sha256::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Import annulé avant publication".into());
        }
        let n = verify.read(&mut bytes).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        dest_hash.update(&bytes[..n]);
    }
    let source_hash=source_hash.finalize();
    if SourceFingerprint::from_metadata(&verify.metadata().map_err(|e|e.to_string())?)!=copy_fp||!fs::symlink_metadata(dest).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&SourceFingerprint::from_metadata(&m)==copy_fp){return Err("Staged copy identity changed during verification".into())}
    if source_hash != dest_hash.finalize() {
        return Err("Copy verification failed".into());
    }
    Ok(format!("{source_hash:x}"))
}

/// Explicitly selected individual audio files. Same read-only parsing and
/// identity checks as recursive folder import, without scanning siblings.
pub fn scan_files(paths:&[PathBuf],cancel:&AtomicBool,progress:impl FnMut(usize,usize))->Result<ScanResult,String>{
    scan_files_with_known(paths,cancel,&HashMap::new(),progress)
}
pub fn scan_files_with_known(
    paths:&[PathBuf],cancel:&AtomicBool,known:&HashMap<PathBuf,KnownMedia>,
    mut progress:impl FnMut(usize,usize),
)->Result<ScanResult,String>{
    if paths.is_empty() || paths.len() > 100_000 {
        return Err("Choose between 1 and 100000 files".into());
    }
    let mut tracks = Map::new();
    let mut warnings = Vec::new();
    let mut recognized_unsupported=MediaOmissions::default();
    let mut other_unscanned_files=0usize;
    let mut ignored = 0usize;
    let mut seen = HashSet::new();
    let mut existing=ExistingCounts::default();
    let added = imported_at_utc();
    for (i, path) in paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Import annulé".into());
        }
        let item: Result<Option<Map<String, Value>>, String> = (|| {
            let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
            if !meta.is_file() || meta.file_type().is_symlink() || !supported(path) {
                if meta.is_file()&&!meta.file_type().is_symlink(){
                    if recognized_unscanned_media(path){recognized_unsupported.record(path,UNSCANNED_MEDIA_REASON)}
                    else{other_unscanned_files+=1}
                }
                return Err("Not a supported regular audio file".into());
            }
            let canonical = path.canonicalize().map_err(|e| e.to_string())?;
            if !seen.insert((meta.dev(), meta.ino())) {
                return Ok(None);
            }
            if skip_existing(&canonical,&meta,known,&mut existing,&mut warnings){return Ok(None)}
            let mut raw = media_metadata(&canonical, &meta, cancel)?;
            let id = tracks.len() + 1;
            raw.insert("Track ID".into(), json!(id));
            raw.insert(
                "Persistent ID".into(),
                json!(stable_id(
                    b"rockdock-selected-file-v1",
                    canonical.as_os_str().as_bytes()
                )),
            );
            if let Some(date) = &added {
                raw.insert("Date Added".into(), json!({"$type":"date","value":date}));
            }
            Ok(Some(raw))
        })();
        match item {
            Ok(Some(raw)) => {
                tracks.insert((tracks.len() + 1).to_string(), Value::Object(raw));
            }
            Ok(None) => ignored += 1,
            Err(reason) => warnings.push(json!({"path":path.to_string_lossy(),"uri":file_uri(path),"reason":reason})),
        }
        progress(i + 1, tracks.len());
    }
    if cancel.load(Ordering::Relaxed) { return Err("Import annulé".into()); }
    let imported = tracks.len();
    let recovered = tracks
        .values()
        .filter(|v| v["RockDock Metadata Source"] == "ffprobe MP3 fallback")
        .count();
    Ok(ScanResult {
        library: json!({"Tracks":tracks,"RockDock Metadata Recovery Count":recovered,"RockDock Scan Warnings":warnings}),
        imported,
        ignored,
        existing_unchanged:existing.unchanged,existing_changed:existing.changed,existing_unverified:existing.unverified,
        warnings,recognized_unsupported,other_unscanned_files,
    })
}

// Managed incremental import. Each committed addition is an independent
// organized batch beneath the chosen media root; no merging into existing
// directories, no overwriting, and no modification to original files.
use std::os::fd::AsRawFd;
fn open_real_dir(path:&Path)->Result<fs::File,String>{
    OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC).open(path).map_err(|e|e.to_string())
}
fn pinned_path(dir:&fs::File)->PathBuf{PathBuf::from(format!("/proc/self/fd/{}",dir.as_raw_fd()))}
fn directory_identity(dir:&fs::File)->Result<(u64,u64),String>{
    let m=dir.metadata().map_err(|e|e.to_string())?;Ok((m.dev(),m.ino()))
}
fn path_has_identity(path:&Path,id:(u64,u64))->bool{
    fs::symlink_metadata(path).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==id)
}
fn media_root_path(path:&Path)->Result<PathBuf,String>{
    if !path.is_absolute(){return Err("Choose an absolute managed media root".into())}
    let par=path.parent().ok_or("Media root needs a parent")?.canonicalize().map_err(|e|e.to_string())?;
    let name=path.file_name().ok_or("Media root needs a directory name")?;
    let p=par.join(name);
    match fs::symlink_metadata(&p){
        Ok(m) if m.is_dir()&&!m.file_type().is_symlink()=>Ok(p),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(p),
        Ok(_)=>Err("Managed media root must be a real directory, not a symlink or file".into()),
        Err(e)=>Err(e.to_string())
    }
}
#[derive(Default)]
struct CreatedMediaDirs(Vec<(PathBuf,(u64,u64))>);
impl Drop for CreatedMediaDirs{
    fn drop(&mut self){
        // Only remove empty directories we made; never delete existing trees
        // or unknown content. Real paths are checked against creation inode.
        for (path,id) in self.0.iter().rev(){
            if path_has_identity(path,*id){let _=fs::remove_dir(path);}
        }
    }
}
fn open_or_create_media_dir(path:&Path,actual:&Path,created:&mut CreatedMediaDirs)->Result<fs::File,String>{
    use std::os::unix::fs::DirBuilderExt;
    let made=match fs::DirBuilder::new().mode(0o700).create(path){
        Ok(())=>true,
        Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>false,
        Err(e)=>return Err(e.to_string()),
    };
    let dir=open_real_dir(path)?;
    let identity=directory_identity(&dir)?;
    if !path_has_identity(actual,identity){return Err("Managed directory changed during open".into())}
    if made{created.0.push((actual.to_path_buf(),identity));}
    Ok(dir)
}
fn rename_child_noreplace(dir:&fs::File,from:&str,to:&str)->Result<(),String>{
    let from=std::ffi::CString::new(from).map_err(|_|"Invalid stage name")?;
    let to=std::ffi::CString::new(to).map_err(|_|"Invalid batch name")?;
    let fd=dir.as_raw_fd();
    // Both names are generated simple path components; pinned parent and
    // RENAME_NOREPLACE prevent symlink parent races and overwrite.
    if unsafe{libc::renameat2(fd,from.as_ptr(),fd,to.as_ptr(),libc::RENAME_NOREPLACE)}!=0{
        return Err(format!("Managed batch not published: {}",std::io::Error::last_os_error()))
    }
    Ok(())
}
struct ManagedBatch {
    parent:fs::File,parent_path:PathBuf,parent_id:(u64,u64),
    stage_name:String,final_name:String,stage_id:(u64,u64),
    published:bool,committed:bool,
    files:HashMap<PathBuf,SourceFingerprint>,
    dirs:HashSet<PathBuf>,
}
impl ManagedBatch{
    fn new(parent:fs::File,parent_path:PathBuf)->Result<Self,String>{
        use std::os::unix::fs::DirBuilderExt;
        let parent_id=directory_identity(&parent)?;
        let epoch=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
        let base=pinned_path(&parent);
        for n in 0..100{
            let final_name=format!("Lot-{epoch}-{}-{n}",std::process::id());
            let stage_name=format!(".rockdock-{final_name}.stage");
            match fs::symlink_metadata(base.join(&final_name)){
                Ok(_)=>continue,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.to_string())
            }
            match fs::DirBuilder::new().mode(0o700).create(base.join(&stage_name)){
                Ok(())=>{
                    let stage=open_real_dir(&base.join(&stage_name))?;
                    return Ok(Self{parent,parent_path,parent_id,stage_name,final_name,stage_id:directory_identity(&stage)?,published:false,committed:false,files:HashMap::new(),dirs:HashSet::new()})
                }
                Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                Err(e)=>return Err(e.to_string()),
            }
        }
        Err("Cannot allocate unique managed copy batch".into())
    }
    fn stage_path(&self)->PathBuf{pinned_path(&self.parent).join(&self.stage_name)}
    fn final_path(&self)->PathBuf{self.parent_path.join(&self.final_name)}
    fn current_path(&self)->PathBuf{pinned_path(&self.parent).join(if self.published{&self.final_name}else{&self.stage_name})}
    fn register_file(&mut self,relative:&Path)->Result<(),String>{
        let fp=SourceFingerprint::from_metadata(&fs::symlink_metadata(self.stage_path().join(relative)).map_err(|e|e.to_string())?);
        self.files.insert(relative.to_path_buf(),fp);
        let mut dir=relative.parent();
        while let Some(p)=dir{
            if p.as_os_str().is_empty(){break}
            self.dirs.insert(p.to_path_buf());dir=p.parent();
        }
        Ok(())
    }
    fn intact(&self)->bool{
        let root=self.current_path();
        if !path_has_identity(&root,self.stage_id){return false}
        let mut stack=vec![PathBuf::new()];let(mut found_files,mut found_dirs)=(0usize,0usize);
        while let Some(relative)=stack.pop(){
            let Ok(entries)=fs::read_dir(root.join(&relative))else{return false};
            for entry in entries{
                let Ok(entry)=entry else{return false};
                let p=relative.join(entry.file_name());let Ok(m)=fs::symlink_metadata(root.join(&p))else{return false};
                if m.file_type().is_symlink(){return false}
                if m.is_dir(){if !self.dirs.contains(&p){return false}found_dirs+=1;stack.push(p);}
                else if m.is_file()&&self.files.get(&p)==Some(&SourceFingerprint::from_metadata(&m)){found_files+=1;}
                else{return false}
            }
        }
        found_files==self.files.len()&&found_dirs==self.dirs.len()
    }
    fn publish(&mut self)->Result<(),String>{
        if !path_has_identity(&self.parent_path,self.parent_id)||!self.intact(){return Err("Managed destination or staged copies changed; no batch published".into())}
        // Persist file entries before directory publication; copies' payloads
        // have already been fsynced by copy_verified.
        for rel in &self.dirs{open_real_dir(&self.stage_path().join(rel))?.sync_all().map_err(|e|e.to_string())?}
        open_real_dir(&self.stage_path())?.sync_all().map_err(|e|e.to_string())?;
        rename_child_noreplace(&self.parent,&self.stage_name,&self.final_name)?;
        self.published=true;
        self.parent.sync_all().map_err(|e|e.to_string())?;
        if !path_has_identity(&self.parent_path,self.parent_id)||!self.intact(){return Err("Managed batch changed immediately after publication".into())}
        Ok(())
    }
    fn rollback_published(&mut self)->Result<(),String>{
        if !self.published{return Ok(())}
        if !self.intact(){return Err(format!("Batch retained (external change detected): {}",self.final_path().display()))}
        rename_child_noreplace(&self.parent,&self.final_name,&self.stage_name).map_err(|e|format!("Batch retained at {}: {e}",self.final_path().display()))?;
        self.published=false;
        // Check again after publication is withdrawn. If some other process
        // changed the batch, never recursively delete their new content.
        if !self.intact(){
            if rename_child_noreplace(&self.parent,&self.stage_name,&self.final_name).is_ok(){
                self.published=true;return Err(format!("Batch retained (changed during rollback): {}",self.final_path().display()))
            }
            self.committed=true;return Err(format!("Recovery directory retained: {}",self.parent_path.join(&self.stage_name).display()))
        }
        self.parent.sync_all().map_err(|e|e.to_string())?;
        Ok(())
    }
}
impl Drop for ManagedBatch{
    fn drop(&mut self){
        if !self.committed&&!self.published&&path_has_identity(&self.stage_path(),self.stage_id){
            // Private unpublished staging with exclusively created files.
            let _=fs::remove_dir_all(self.stage_path());
        }
    }
}
fn managed_scan_report(scan:&ScanResult,mut report:Value)->Value{
    report["mode"]=json!("copy-organized");
    report["unchanged"]=json!(scan.existing_unchanged);report["changed"]=json!(scan.existing_changed);
    report["unverified"]=json!(scan.existing_unverified);report["warning_count"]=json!(scan.warnings.len());
    report["warnings"]=json!(scan.warnings.iter().take(100).cloned().collect::<Vec<_>>());
    report
}
fn append_managed_scan(
    catalog:&Path,media_root:&Path,mut scan:ScanResult,snapshot:&crate::catalog::ReferenceSnapshot,cancel:&AtomicBool,
    mut progress:impl FnMut(&str,usize,usize)
)->Result<Value,String>{
    let check=||if cancel.load(Ordering::Relaxed){Err::<(),String>("Ajout annulé; catalogue et originaux intacts".into())}else{Ok(())};
    check()?;
    if scan.imported==0{
        let count=crate::catalog::page(catalog,1,0,"")?["library_count"].clone();
        return Ok(managed_scan_report(&scan,json!({"added":0,"duplicates":0,"library_count":count,"copied_bytes":0,"batch":null})))
    }
    let root_path=media_root_path(media_root)?;
    let tracks=scan.library["Tracks"].as_object_mut().ok_or("Missing scan tracks")?;
    let total=tracks.values().try_fold(0u64,|s,t|s.checked_add(t["Size"].as_u64().ok_or("Missing file size")?).ok_or("Media size overflow"))?;
    let mut created=CreatedMediaDirs::default();
    let root=open_or_create_media_dir(&root_path,&root_path,&mut created)?;
    let additions=root_path.join("Ajouts");
    let parent=open_or_create_media_dir(&pinned_path(&root).join("Ajouts"),&additions,&mut created)?;
    let reserve=16*1024*1024u64;
    if free_bytes(&pinned_path(&parent))?<total.saturating_add(reserve){return Err("Espace libre insuffisant pour le lot de copies".into())}
    if free_bytes(catalog.parent().ok_or("Missing catalog directory")?)?<reserve{return Err("Espace libre insuffisant pour le catalogue".into())}
    let mut batch=ManagedBatch::new(parent,additions)?;
    let count=tracks.len();let mut occupied=HashSet::new();
    let mut source_checks=Vec::new();
    for (i,track) in tracks.values_mut().enumerate(){
        check()?;
        let old=track["Location"].as_str().ok_or("Missing source path")?.to_owned();
        let source=crate::catalog::decode_local_file_uri(&old)?;
        let canonical=source.canonicalize().map_err(|e|e.to_string())?;
        if canonical!=source||canonical.starts_with(&root_path)||fs::symlink_metadata(&source).map_err(|e|e.to_string())?.file_type().is_symlink(){return Err("Source is inside managed root or became a symbolic link; select reference mode or another root".into())}
        let fp:SourceFingerprint=serde_json::from_value(track["RockDock Source Fingerprint"].clone()).map_err(|_|"Missing scanned source fingerprint")?;
        let artist=safe_segment(track["Album Artist"].as_str().filter(|s|!s.is_empty()).or_else(||track["Artist"].as_str()).unwrap_or("Artiste inconnu"),"Artiste inconnu");
        let album=safe_segment(track["Album"].as_str().unwrap_or("Album inconnu"),"Album inconnu");
        let stem=safe_segment(source.file_stem().unwrap_or_default().to_string_lossy().as_ref(),"Morceau");
        let ext=source.extension().and_then(|v|v.to_str()).ok_or("Missing source extension")?;
        let mut rel=PathBuf::from(&artist).join(&album).join(format!("{stem}.{ext}"));
        if !occupied.insert(rel.to_string_lossy().to_lowercase()){
            let pid=track["Persistent ID"].as_str().ok_or("Missing track identity")?;
            rel=PathBuf::from(&artist).join(&album).join(format!("{stem} ({pid}).{ext}"));
            if !occupied.insert(rel.to_string_lossy().to_lowercase()){return Err("Unique managed media name collision".into())}
        }
        let target=batch.stage_path().join(&rel);
        fs::create_dir_all(target.parent().ok_or("Missing stage parent")?).map_err(|e|e.to_string())?;
        let hash=copy_verified(&source,&target,track["Size"].as_u64().ok_or("Missing size")?,&fp,cancel)?;
        batch.register_file(&rel)?;
        track["RockDock Original Location"]=json!(old);
        track["RockDock Original Source Fingerprint"]=json!(fp);
        track["RockDock Managed Copy"]=json!(true);
        track["RockDock Copy SHA256"]=json!(hash);
        track["RockDock Source Fingerprint"]=json!(batch.files.get(&rel).ok_or("Missing copy fingerprint")?);
        track["Location"]=json!(file_uri(&batch.final_path().join(&rel)));
        source_checks.push((source,fp));
        progress("copy",i+1,count);
    }
    check()?;
    // A concurrent catalog add or source mutation fails before publication.
    let result=crate::catalog::append_managed_references_checked(catalog,&scan.library,cancel,snapshot,||{
        check()?;
        for (source,fp) in &source_checks{
            let m=fs::symlink_metadata(source).map_err(|e|e.to_string())?;
            if !m.is_file()||m.file_type().is_symlink()||SourceFingerprint::from_metadata(&m)!=*fp{return Err("Source changed after copy; no batch published".into())}
        }
        batch.publish()
    });
    match result{
        Ok(mut report)=>{
            batch.committed=true;report["batch"]=json!(batch.final_path().to_string_lossy());report["copied_bytes"]=json!(total);
            Ok(managed_scan_report(&scan,report))
        }
        Err(e)=>{
            if let Err(recovery)=batch.rollback_published(){return Err(format!("{e}. {recovery}. Les originaux sont intacts."))}
            Err(e)
        }
    }
}
pub fn append_managed_folder(
    catalog:&Path,source:&Path,media_root:&Path,cancel:&AtomicBool,mut progress:impl FnMut(&str,usize,usize)
)->Result<Value,String>{
    let root=media_root_path(media_root)?;
    if !fs::symlink_metadata(source).map_err(|e|e.to_string())?.file_type().is_dir(){return Err("Source must be a real directory, not a symbolic link".into())}
    let source=source.canonicalize().map_err(|e|e.to_string())?;
    if root.starts_with(&source)||source.starts_with(&root){return Err("Managed destination and source must be separate folders".into())}
    let snapshot=crate::catalog::reference_snapshot(catalog)?;
    let scan=scan_with_known(&source,cancel,&snapshot.paths,|a,b|progress("scan",a,b))?;
    append_managed_scan(catalog,&root,scan,&snapshot,cancel,progress)
}
pub fn append_managed_files(
    catalog:&Path,files:&[PathBuf],media_root:&Path,cancel:&AtomicBool,mut progress:impl FnMut(&str,usize,usize)
)->Result<Value,String>{
    let root=media_root_path(media_root)?;
    let snapshot=crate::catalog::reference_snapshot(catalog)?;
    let scan=scan_files_with_known(files,cancel,&snapshot.paths,|a,b|progress("scan",a,b))?;
    append_managed_scan(catalog,&root,scan,&snapshot,cancel,progress)
}

#[cfg(test)]
mod managed_append_transaction_tests {
    use super::*;
    fn silence(path:&Path){
        let mut fmt=Vec::new();fmt.extend(1u16.to_le_bytes());fmt.extend(1u16.to_le_bytes());fmt.extend(8000u32.to_le_bytes());fmt.extend(16000u32.to_le_bytes());fmt.extend(2u16.to_le_bytes());fmt.extend(16u16.to_le_bytes());
        let mut body=b"WAVEfmt ".to_vec();body.extend((fmt.len()as u32).to_le_bytes());body.extend(fmt);body.extend(b"data");body.extend(16000u32.to_le_bytes());body.extend([0u8;16000]);
        let mut out=b"RIFF".to_vec();out.extend((body.len()as u32).to_le_bytes());out.extend(body);fs::write(path,out).unwrap();
    }
    #[test]
    fn real_sqlite_commit_lock_rolls_back_published_batch(){
        let d=std::env::temp_dir().join(format!("rockdock-managed-commit-lock-{}",std::process::id()));fs::create_dir(&d).unwrap();
        let src=d.join("song.wav");silence(&src);let bytes=fs::read(&src).unwrap();let db=d.join("catalog.sqlite");crate::catalog::create_empty_library(&db,"Test").unwrap();
        let before=fs::read(&db).unwrap();let reader=crate::catalog::Db::open(&db,1).unwrap();
        reader.exec("BEGIN").unwrap();reader.prepare("SELECT COUNT(*) FROM tracks").unwrap().run(&[],1).unwrap();
        let media=d.join("Managed");
        let result=append_managed_files(&db,&[src.clone()],&media,&AtomicBool::new(false),|_,_,_|{});
        let error=result.unwrap_err();assert!(error.contains("database is locked"),"unexpected failure: {error}");assert!(!media.exists(),"published batch was withdrawn and empty directories cleaned");
        reader.exec("COMMIT").unwrap();drop(reader);
        assert_eq!(fs::read(&db).unwrap(),before);assert_eq!(fs::read(&src).unwrap(),bytes);
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn external_file_after_publication_is_never_removed_by_rollback(){
        let d=std::env::temp_dir().join(format!("rockdock-managed-external-{}",std::process::id()));fs::create_dir(&d).unwrap();
        let mut batch=ManagedBatch::new(open_real_dir(&d).unwrap(),d.clone()).unwrap();
        fs::write(batch.stage_path().join("our-copy.wav"),b"verified fixture").unwrap();batch.register_file(Path::new("our-copy.wav")).unwrap();
        batch.publish().unwrap();let path=batch.final_path();fs::write(path.join("unrelated.txt"),b"keep").unwrap();
        assert!(batch.rollback_published().unwrap_err().contains("retained"));drop(batch);
        assert_eq!(fs::read(path.join("unrelated.txt")).unwrap(),b"keep");assert_eq!(fs::read(path.join("our-copy.wav")).unwrap(),b"verified fixture");
        fs::remove_dir_all(d).unwrap();
    }
}

/// Expand an explicit local drag/drop selection, including mixed files and
/// multiple folders, without opening any audio. Follow no symlink and never
/// leave the canonical root of a dropped directory. The actual metadata scan
/// and atomic append/copy happen only after the explicit drop.
pub fn expand_dropped_paths(paths:&[PathBuf],cancel:&AtomicBool)->Result<Vec<PathBuf>,String>{
    Ok(expand_paths(paths,cancel,false)?.files)
}
pub(crate) struct ExpandedNativeSelection{pub files:Vec<PathBuf>,pub recognized_unsupported:MediaOmissions,pub other_unscanned_files:usize}
/// Same bounded selection traversal, but refuse even one recognized media
/// suffix that would otherwise be filtered before the native validator.
pub(crate) fn expand_native_paths(paths:&[PathBuf],cancel:&AtomicBool)->Result<ExpandedNativeSelection,String>{
    let expanded=expand_paths(paths,cancel,true)?;
    if expanded.recognized_unsupported.count>0{return Err(expanded.recognized_unsupported.refusal())}
    if expanded.files.is_empty(){return Err("No supported audio in selected folders".into())}
    Ok(expanded)
}
pub(crate) fn expand_native_preview(paths:&[PathBuf],cancel:&AtomicBool)->Result<ExpandedNativeSelection,String>{expand_paths(paths,cancel,true)}
fn expand_paths(paths:&[PathBuf],cancel:&AtomicBool,native:bool)->Result<ExpandedNativeSelection,String>{
    if paths.is_empty()||paths.len()>1000{return Err("Drop 1–1000 local audio files or folders".into())}
    let mut todo=Vec::new();let mut files=Vec::new();let mut dirs=HashSet::new();
    let mut count=0usize;let mut recognized_unsupported=MediaOmissions::default();let mut other_unscanned_files=0usize;
    for path in paths{
        if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
        if !path.is_absolute(){return Err("Only absolute local paths can be dropped".into())}
        let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
        if meta.file_type().is_symlink(){return Err("Choose the actual file or folder, not a symbolic link".into())}
        let canonical=path.canonicalize().map_err(|e|e.to_string())?;
        if meta.is_dir(){todo.push((canonical.clone(),canonical))}
        else if meta.is_file()&&supported(path){files.push(canonical)}
        else if native&&meta.is_file()&&recognized_unscanned_media(path){recognized_unsupported.record(&canonical,UNSCANNED_MEDIA_REASON)}
        else{return Err("A dropped item is not an audio file or folder".into())}
    }
    while let Some((dir,root))=todo.pop(){
        if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
        let meta=fs::symlink_metadata(&dir).map_err(|e|e.to_string())?;
        if !meta.is_dir()||meta.file_type().is_symlink(){continue}
        if !dirs.insert((meta.dev(),meta.ino())){continue}
        if !dir.canonicalize().is_ok_and(|p|p.starts_with(&root)){continue}
        let mut entries=Vec::new();
        for item in fs::read_dir(&dir).map_err(|e|e.to_string())?{
            if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
            count+=1;if count>1_000_000{return Err("Dropped folders exceed the traversal limit".into())}
            entries.push(item.map_err(|e|e.to_string())?.path());
        }
        entries.sort();
        for path in entries{
            let meta=fs::symlink_metadata(&path).map_err(|e|e.to_string())?;
            if meta.file_type().is_symlink(){continue}
            let canonical=path.canonicalize().map_err(|e|e.to_string())?;
            if !canonical.starts_with(&root){continue}
            if meta.is_dir(){todo.push((canonical,root.clone()))}
            else if meta.is_file()&&supported(&path){files.push(canonical);}
            else if meta.is_file()&&native{
                if recognized_unscanned_media(&path){recognized_unsupported.record(&canonical,UNSCANNED_MEDIA_REASON)}
                else{other_unscanned_files+=1}
            }
            if files.len()>100_000{return Err("Dropped selection exceeds 100000 audio files".into())}
        }
    }
    files.sort();files.dedup();
    if files.is_empty()&&!native{return Err("No supported audio in dropped folders".into())}
    Ok(ExpandedNativeSelection{files,recognized_unsupported,other_unscanned_files})
}

#[cfg(test)]
mod metadata_reader_tests {
    use super::*;
    use std::{cell::Cell, io::Cursor, rc::Rc};
    #[derive(Clone,Default)]
    struct Counts(Rc<Cell<(usize,usize,usize)>>);
    impl Counts {
        fn add(&self,reads:usize,seeks:usize,bytes:usize){
            let (r,s,b)=self.0.get();
            self.0.set((r+reads,s+seeks,b+bytes));
        }
    }
    struct Counted<R>{source:R,counts:Counts}
    impl<R:Read> Read for Counted<R>{
        fn read(&mut self,out:&mut [u8])->io::Result<usize>{
            let n=self.source.read(out)?;
            self.counts.add(1,0,n);
            Ok(n)
        }
    }
    impl<R:Seek> Seek for Counted<R>{
        fn seek(&mut self,pos:SeekFrom)->io::Result<u64>{
            self.counts.add(0,1,0);
            self.source.seek(pos)
        }
    }
    #[test]
    fn metadata_reader_matches_cursor_for_rewinds_tail_and_beyond_eof(){
        let content=(0..100_000).map(|n|(n%251) as u8).collect::<Vec<_>>();
        let mut plain=Cursor::new(content.clone());
        let mut cached=MetadataReader::new(Cursor::new(content.clone()),content.len() as u64);
        for pos in [SeekFrom::Start(8),SeekFrom::Current(13),SeekFrom::Current(-7),
            SeekFrom::End(-12),SeekFrom::Start(8191),SeekFrom::Current(-512),
            SeekFrom::Start(99_990),SeekFrom::End(20),SeekFrom::Start(0)]{
            assert_eq!(cached.seek(pos).unwrap(),plain.seek(pos).unwrap());
            let mut expected=[0;17];let mut actual=[0;17];
            // read_exact and read_to_end are allowed to consume partial bytes.
            let n=(plain.get_ref().len() as u64).saturating_sub(plain.position()).min(17) as usize;
            plain.read_exact(&mut expected[..n]).unwrap();
            cached.read_exact(&mut actual[..n]).unwrap();
            assert_eq!(&actual[..n],&expected[..n]);
            assert_eq!(cached.stream_position().unwrap(),plain.position());
        }
        assert!(cached.seek(SeekFrom::Current(-1000)).is_err());
    }
    #[test]
    fn repeated_short_rewinds_avoid_underlying_reads_and_seeks(){
        let fixture=vec![0u8;64*1024];
        fn exercise(r:&mut (impl Read+Seek)){
            for _ in 0..20 {
                r.seek(SeekFrom::Start(0)).unwrap();
                r.read_exact(&mut [0;36]).unwrap();
                r.seek(SeekFrom::Current(-4)).unwrap();
                r.read_exact(&mut [0;4]).unwrap();
                assert_eq!(r.stream_position().unwrap(),36);
            }
        }
        let counts=Counts::default();
        let mut plain=BufReader::new(Counted{source:Cursor::new(fixture.clone()),counts:counts.clone()});
        exercise(&mut plain);
        let old=counts.0.get();
        let counts=Counts::default();
        let mut cached=MetadataReader::new(Counted{source:Cursor::new(fixture),counts:counts.clone()},64*1024);
        exercise(&mut cached);
        let new=counts.0.get();
        eprintln!("short rewind sample (reads,seeks,bytes): {old:?} -> {new:?}");
        assert!(new.0<old.0&&new.1<old.1&&new.2<old.2);
    }

    #[test]
    #[ignore = "Synthetic profiling fixture generated explicitly; no personal audio"]
    fn profile_healthy_synthetic_fixture(){
        use std::time::{Duration,Instant};
        let root=PathBuf::from(std::env::var_os("ROCKDOCK_SYNTHETIC_SCAN_FIXTURE").expect("synthetic fixture required"));
        assert!(root.ends_with("bench/healthy"),"only the generated fixture");
        fn collect(root:&Path,out:&mut Vec<PathBuf>){
            let mut entries=fs::read_dir(root).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();
            entries.sort();
            for path in entries{
                if path.is_dir(){collect(&path,out)}else if supported(&path){out.push(path)}
            }
        }
        let t=Instant::now();let mut paths=Vec::new();collect(&root,&mut paths);let walk=t.elapsed();
        println!("healthy files {}, walk/sort {:.3}ms",paths.len(),walk.as_secs_f64()*1000.);
        for new in [false,true,true,false,true,false] {
            let mut path_time=Duration::ZERO;let mut open_time=Duration::ZERO;let mut parse_time=Duration::ZERO;let mut post_time=Duration::ZERO;
            let counts=Counts::default();
            for path in &paths {
                let t=Instant::now();
                let metadata=fs::symlink_metadata(path).unwrap();let canonical=path.canonicalize().unwrap();
                path_time+=t.elapsed();
                let t=Instant::now();
                let file=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(canonical).unwrap();
                let actual=file.metadata().unwrap();assert_eq!(SourceFingerprint::from_metadata(&metadata),SourceFingerprint::from_metadata(&actual));
                open_time+=t.elapsed();
                let t=Instant::now();let input=Counted{source:&file,counts:counts.clone()};
                let options=ParseOptions::new().read_cover_art(false);
                let data=if new {
                    Probe::new(MetadataReader::new(input,actual.len())).guess_file_type().unwrap().options(options).read().unwrap()
                }else{
                    Probe::new(BufReader::new(input)).guess_file_type().unwrap().options(options).read().unwrap()
                };
                assert!(data.properties().duration().as_millis()>0);
                parse_time+=t.elapsed();
                let t=Instant::now();
                assert_eq!(SourceFingerprint::from_metadata(&file.metadata().unwrap()),SourceFingerprint::from_metadata(&actual));
                post_time+=t.elapsed();
            }
            println!("reader={} path/stat={:.3}ms open/fstat={:.3}ms probe/tag+properties={:.3}ms final fstat={:.3}ms underlying(read,seek,bytes)={:?}",if new{"new"}else{"old"},path_time.as_secs_f64()*1000.,open_time.as_secs_f64()*1000.,parse_time.as_secs_f64()*1000.,post_time.as_secs_f64()*1000.,counts.0.get());
        }
    }
}

// Native ITL managed addition staging. This is only a filesystem stage;
// the authoritative ITL transaction and provenance marker authorize publish.
pub(crate) const NATIVE_COPY_LAYOUT:&str="Ajouts-ITL";
#[derive(Clone,Debug)]
pub(crate) struct NativeManagedCopy{
    pub original_uri:String,pub copy_uri:String,pub sha256:String,pub size:u64,
    source:PathBuf,fingerprint:SourceFingerprint,
}
impl NativeManagedCopy{
    pub(crate) fn matches_scanned_source(&self,path:&Path,fingerprint:&SourceFingerprint)->bool{
        self.source==path&&self.fingerprint==*fingerprint
    }
}
pub(crate) fn stable_media_digest(path:&Path,cancel:&AtomicBool)->Result<(String,SourceFingerprint),String>{
    use std::io::Read;
    if cancel.load(Ordering::Relaxed){return Err("Ajout annulé avant vérification".into())}
    if !path.is_absolute()||path.canonicalize().map_err(|e|e.to_string())?!=path{return Err("Media path changed or is not canonical".into())}
    let pm=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if !pm.is_file()||pm.file_type().is_symlink(){return Err("Media is not a real regular file".into())}
    let fp=SourceFingerprint::from_metadata(&pm);
    let mut f=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|e|e.to_string())?;
    if SourceFingerprint::from_metadata(&f.metadata().map_err(|e|e.to_string())?)!=fp{return Err("Media identity changed before hash".into())}
    let mut hash=Sha256::new();let mut n=0u64;let mut buf=vec![0;1024*1024];
    loop{if cancel.load(Ordering::Relaxed){return Err("Ajout annulé pendant vérification".into())}let count=f.read(&mut buf).map_err(|e|e.to_string())?;if count==0{break}n=n.checked_add(count as u64).ok_or("Media size overflow")?;hash.update(&buf[..count]);}
    if n!=fp.size||SourceFingerprint::from_metadata(&f.metadata().map_err(|e|e.to_string())?)!=fp||!source_matches(path,&fp){return Err("Media changed during content verification".into())}
    Ok((format!("{:x}",hash.finalize()),fp))
}
fn source_matches(path:&Path,fp:&SourceFingerprint)->bool{
    path.canonicalize().is_ok_and(|p|p==path)&&fs::symlink_metadata(path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&SourceFingerprint::from_metadata(&m)==*fp)
}
pub(crate) fn native_media_root(path:&Path)->Result<PathBuf,String>{media_root_path(path)}
pub(crate) fn native_batch_path(path:&Path,pid:&str)->Option<PathBuf>{
    // Detect our reserved layout, including after an ITL file is copied away
    // from its provenance marker. No assumption about chosen media root.
    let file=path.file_name()?;if file.is_empty(){return None}
    let album=path.parent()?;let artist=album.parent()?;let batch=artist.parent()?;
    let id=batch.parent()?;let layout=id.parent()?;
    if id.file_name()?.to_str()?!=pid||layout.file_name()?.to_str()?!=NATIVE_COPY_LAYOUT||!batch.file_name()?.to_str()?.starts_with("Lot-"){return None}
    Some(batch.to_path_buf())
}
fn validate_native_batch_parent(root:&Path,pid:&str,expected:&HashSet<PathBuf>,transient:Option<(&Path,(u64,u64))>)->Result<(),String>{
    let layout=root.join(NATIVE_COPY_LAYOUT);let parent=layout.join(pid);
    for d in [root,&layout,&parent]{
        match fs::symlink_metadata(d){Ok(m) if m.is_dir()&&!m.file_type().is_symlink()=>{},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{if expected.is_empty()&&transient.is_none(){return Ok(())}return Err("Expected previous managed ITL directory is missing; review required".into())},_=>return Err("Managed ITL directory is not a real directory".into())}
    }
    let mut found=HashSet::new();let mut transient_found=false;
    for entry in fs::read_dir(&parent).map_err(|e|e.to_string())?{
        let p=entry.map_err(|e|e.to_string())?.path();
        if transient.is_some_and(|(allowed,id)|p==allowed&&path_has_identity(&p,id)){transient_found=true;continue}
        if !expected.contains(&p)||!fs::symlink_metadata(&p).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()){return Err(format!("Unknown managed ITL batch retained for review: {}",p.display()))}
        found.insert(p);
    }
    if found!=*expected||transient.is_some()!=transient_found{return Err("Missing or changed managed ITL batch; review required".into())}
    Ok(())
}
pub(crate) fn validate_native_empty_batch_root(root:&Path,pid:&str)->Result<(),String>{
    validate_native_batch_parent(root,pid,&HashSet::new(),None)
}
pub(crate) struct NativeManagedStage{
    batch:Option<ManagedBatch>,_created:CreatedMediaDirs,root:PathBuf,pid:String,expected_batches:HashSet<PathBuf>,dir_ids:HashMap<PathBuf,(u64,u64)>,
    pub scan:ScanResult,pub copies:Vec<NativeManagedCopy>,pub duplicate_bytes:usize,
}
impl NativeManagedStage{
    fn directory_manifest_intact(&self)->bool{self.batch.as_ref().is_none_or(|b|self.dir_ids.iter().all(|(rel,id)|path_has_identity(&b.current_path().join(rel),*id)))}
    pub fn batch_path(&self)->Option<PathBuf>{self.batch.as_ref().map(ManagedBatch::final_path)}
    pub fn publish(&mut self,cancel:&AtomicBool)->Result<(),String>{
        if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé avant publication".into())}
        if !self.directory_manifest_intact(){return Err("Staged native media directory identity changed".into())}
        let batch=self.batch.as_mut().ok_or("No staged media batch")?;
        let stage_real=batch.parent_path.join(&batch.stage_name);
        validate_native_batch_parent(&self.root,&self.pid,&self.expected_batches,Some((&stage_real,batch.stage_id)))?;
        if self.copies.iter().any(|e|!source_matches(&e.source,&e.fingerprint)){return Err("Source changed after verified copy; no publication".into())}
        batch.publish()?;self.verify_published()
    }
    pub fn verify_published(&self)->Result<(),String>{
        let batch=self.batch.as_ref().ok_or("No staged media batch")?;
        if !batch.published||!path_has_identity(&batch.parent_path,batch.parent_id)||!batch.intact()||!self.directory_manifest_intact(){return Err("Published managed ITL batch changed; keep for recovery".into())}
        let final_path=batch.final_path();validate_native_batch_parent(&self.root,&self.pid,&self.expected_batches,Some((&final_path,batch.stage_id)))?;
        if self.copies.iter().any(|e|!source_matches(&e.source,&e.fingerprint)){return Err("Source changed before ITL commit; no write".into())}
        Ok(())
    }
    pub fn rollback(&mut self)->Result<(),String>{
        if !self.directory_manifest_intact(){if let Some(batch)=self.batch.as_mut(){batch.committed=true;return Err(format!("Managed directory identity changed; batch retained for review: {}",batch.current_path().display()))}}
        if let Some(batch)=self.batch.as_mut(){batch.rollback_published()?;if !batch.intact(){batch.committed=true;return Err(format!("Uncertain private staging retained for recovery: {}",batch.parent_path.join(&batch.stage_name).display()))}}
        if !self.directory_manifest_intact(){if let Some(batch)=self.batch.as_mut(){batch.committed=true;return Err(format!("Uncertain directory retained for recovery: {}",batch.current_path().display()))}}
        Ok(())
    }
    pub fn commit(&mut self){if let Some(batch)=self.batch.as_mut(){batch.committed=true}}
    pub fn retain(&mut self){self.commit()}
}
impl Drop for NativeManagedStage{
    fn drop(&mut self){
        // Legacy ManagedBatch removes private unpublished staging on Drop.
        // Native copy additionally requires a complete recorded file/dir
        // identity match; any unregistered/replaced content is retained.
        let dirs_ok=self.directory_manifest_intact();if let Some(batch)=self.batch.as_mut(){if !batch.committed&&!batch.published&&(!batch.intact()||!dirs_ok){batch.committed=true}}
    }
}
fn native_stage_subdir(parent:&fs::File,relative:&Path,root:&Path,ids:&mut HashMap<PathBuf,(u64,u64)>,directories:&mut HashSet<PathBuf>)->Result<fs::File,String>{
    use std::os::unix::fs::DirBuilderExt;
    let name=relative.file_name().ok_or("Missing staged directory component")?;
    let actual=root.join(relative);let pinned=pinned_path(parent).join(name);
    if ids.contains_key(relative){
        let dir=open_real_dir(&pinned)?;let id=directory_identity(&dir)?;
        if ids.get(relative)!=Some(&id)||!path_has_identity(&actual,id){return Err("Known staged media directory replaced".into())}return Ok(dir)
    }
    // New stage directories are ours only if exclusive mkdir succeeds. Do
    // not follow or reuse any unregistered existing directory/symlink.
    fs::DirBuilder::new().mode(0o700).create(&pinned).map_err(|e|format!("Staged directory not exclusively created: {e}"))?;
    let dir=open_real_dir(&pinned)?;let id=directory_identity(&dir)?;
    if !path_has_identity(&actual,id){return Err("New staged directory moved before validation".into())}
    ids.insert(relative.to_path_buf(),id);directories.insert(relative.to_path_buf());Ok(dir)
}
pub(crate) fn stage_native_managed_media(
    media_root:&Path,pid:&str,mut scan:ScanResult,known_hashes:&HashMap<String,PathBuf>,expected_batches:HashSet<PathBuf>,cancel:&AtomicBool,
    mut progress:impl FnMut(&str,usize,usize)
)->Result<NativeManagedStage,String>{
    if pid.len()!=16||!pid.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid managed library identity".into())}
    let root=media_root_path(media_root)?;
    validate_native_batch_parent(&root,pid,&expected_batches,None)?;
    let tracks=scan.library["Tracks"].as_object_mut().ok_or("Missing scanned music")?;
    let mut selected=Vec::new();let mut hashes=HashSet::new();let mut duplicate_bytes=0usize;
    for (key,row) in tracks.iter(){
        if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé".into())}
        let location=row["Location"].as_str().ok_or("Missing source location")?;
        let source=crate::catalog::decode_local_file_uri(location)?;
        if source.starts_with(&root){return Err("Source already lies inside managed destination; choose reference mode or another root".into())}
        let fp:SourceFingerprint=serde_json::from_value(row["RockDock Source Fingerprint"].clone()).map_err(|_|"Missing source fingerprint")?;
        let (hash,actual)=stable_media_digest(&source,cancel)?;
        if actual!=fp||row["Size"].as_u64()!=Some(fp.size){return Err("Source changed since metadata scan".into())}
        if let Some(copy)=known_hashes.get(&hash){
            let (actual,_)=stable_media_digest(copy,cancel)?;
            if actual!=hash{return Err("Existing managed copy content changed; review required".into())}
            duplicate_bytes+=1;continue
        }
        if !hashes.insert(hash.clone()){duplicate_bytes+=1;continue}
        selected.push((key.clone(),source,fp,hash));
    }
    let keep=selected.iter().map(|v|v.0.clone()).collect::<HashSet<_>>();tracks.retain(|k,_|keep.contains(k));scan.imported=selected.len();
    let mut stage=NativeManagedStage{batch:None,_created:CreatedMediaDirs::default(),root:root.clone(),pid:pid.into(),expected_batches,dir_ids:HashMap::new(),scan,copies:Vec::new(),duplicate_bytes};
    if selected.is_empty(){return Ok(stage)}
    let root_dir=open_or_create_media_dir(&root,&root,&mut stage._created)?;
    let layout=root.join(NATIVE_COPY_LAYOUT);let layout_dir=open_or_create_media_dir(&pinned_path(&root_dir).join(NATIVE_COPY_LAYOUT),&layout,&mut stage._created)?;
    let parent=layout.join(pid);let parent_dir=open_or_create_media_dir(&pinned_path(&layout_dir).join(pid),&parent,&mut stage._created)?;
    let total=selected.iter().try_fold(0u64,|n,(_,_,fp,_)|n.checked_add(fp.size).ok_or("Media size overflow"))?;
    if free_bytes(&pinned_path(&parent_dir))?<total.saturating_add(16*1024*1024){return Err("Espace libre insuffisant pour les copies ITL".into())}
    stage.batch=Some(ManagedBatch::new(parent_dir,parent)?);
    let result=(||->Result<(),String>{
        let batch=stage.batch.as_mut().ok_or("Missing managed batch")?;
        let rows=stage.scan.library["Tracks"].as_object_mut().ok_or("Missing prepared scan")?;
        let stage_path=batch.stage_path();let root_fd=open_real_dir(&stage_path)?;if directory_identity(&root_fd)?!=batch.stage_id{return Err("Native stage replaced".into())}
        let mut occupied=HashSet::new();let count=selected.len();
        for (i,(key,source,fp,expected_hash)) in selected.into_iter().enumerate(){
            if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé".into())}
            let row=rows.get_mut(&key).ok_or("Missing selected row")?;
            let old=row["Location"].as_str().ok_or("Missing selected source")?.to_owned();
            let artist=safe_segment(row["Album Artist"].as_str().filter(|s|!s.is_empty()).or_else(||row["Artist"].as_str()).unwrap_or("Artiste inconnu"),"Artiste inconnu");
            let album=safe_segment(row["Album"].as_str().unwrap_or("Album inconnu"),"Album inconnu");
            let stem=safe_segment(source.file_stem().unwrap_or_default().to_string_lossy().as_ref(),"Morceau");
            let ext=source.extension().and_then(|x|x.to_str()).ok_or("Missing source extension")?;
            let mut rel=PathBuf::from(&artist).join(&album).join(format!("{stem}.{ext}"));
            if !occupied.insert(rel.to_string_lossy().to_lowercase()){
                rel=PathBuf::from(&artist).join(&album).join(format!("{stem} ({}).{ext}",&expected_hash[..12]));
                if !occupied.insert(rel.to_string_lossy().to_lowercase()){return Err("Unique managed ITL filename collision".into())}
            }
            // Create/open each owned directory through its pinned parent FD;
            // never let a symlink or substituted ancestor redirect copies.
            let artist_rel=PathBuf::from(&artist);let artist_fd=native_stage_subdir(&root_fd,&artist_rel,&stage_path,&mut stage.dir_ids,&mut batch.dirs)?;
            let album_rel=artist_rel.join(&album);let album_fd=native_stage_subdir(&artist_fd,&album_rel,&stage_path,&mut stage.dir_ids,&mut batch.dirs)?;
            let target=pinned_path(&album_fd).join(rel.file_name().ok_or("Missing native copy filename")?);
            let hash=copy_verified(&source,&target,fp.size,&fp,cancel)?;
            let actual=batch.stage_path().join(&rel);let pinned_fp=SourceFingerprint::from_metadata(&fs::symlink_metadata(&target).map_err(|e|e.to_string())?);
            if !path_has_identity(&batch.stage_path(),batch.stage_id)||![&artist_rel,&album_rel].iter().all(|r|stage.dir_ids.get(*r).is_some_and(|id|path_has_identity(&stage_path.join(r),*id)))||!fs::symlink_metadata(&actual).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&SourceFingerprint::from_metadata(&m)==pinned_fp){return Err("Native stage directory/file moved during verified copy".into())}
            batch.register_file(&rel)?;
            if hash!=expected_hash{return Err("Source/copy content changed between planning and copy".into())}
            let final_uri=file_uri(&batch.final_path().join(&rel));row["Location"]=json!(final_uri);
            stage.copies.push(NativeManagedCopy{original_uri:old,copy_uri:final_uri,sha256:hash,size:fp.size,source,fingerprint:fp});
            progress("copy",i+1,count);
        }
        Ok(())
    })();
    if let Err(e)=result{
        let dirs_ok=stage.directory_manifest_intact();if let Some(batch)=stage.batch.as_mut(){if !batch.intact()||!dirs_ok{batch.committed=true;return Err(format!("{e}; private staging retained for recovery: {}",batch.parent_path.join(&batch.stage_name).display()))}}
        return Err(e)
    }
    Ok(stage)
}
