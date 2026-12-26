// SPDX-License-Identifier: AGPL-3.0-only
//! Version-gated, lab-only independent ITL construction. All records are
//! synthesized from metadata; no Apple-generated seed, audio or original
//! library is read or embedded. Not an in-place writer or device-sync API.
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,HashMap,HashSet},fs,io::{Read,Write},path::Path,os::unix::fs::OpenOptionsExt};
const VERSION:&[u8]=b"12.10.11.2";
const MAX_TRACKS:usize=50_000;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct TrackSpec{
    pub source_id:u32,pub persistent_id:Option<String>,pub name:String,pub artist:String,pub album:String,
    #[serde(default)]pub album_artist:String,#[serde(default)]pub genre:String,#[serde(default)]pub composer:String,#[serde(default)]pub comments:String,
    pub location:String,pub native_path:String,pub format:String,
    pub size:u32,pub duration:u32,#[serde(default)]pub year:u16,#[serde(default)]pub track:u16,#[serde(default)]pub track_count:u16,
    #[serde(default)]pub disc:u16,#[serde(default)]pub disc_count:u16,#[serde(default)]pub bitrate:u16,#[serde(default)]pub sample_rate:u32,
    #[serde(default)]pub play_count:u32,#[serde(default)]pub rating:u8,#[serde(default)]pub date_added:Option<u32>,
    /// Not accepted from caller-supplied metadata-only JSON; scanner-only proof.
    #[serde(skip)]pub audiobook:Option<VerifiedAacBook>,
}
#[derive(Clone,Debug)]
pub struct VerifiedAacBook{
    timing:crate::aac_book::Timing,source:std::path::PathBuf,fingerprint:crate::folder::SourceFingerprint,
}
impl VerifiedAacBook{
    fn revalidate(&self)->Result<(),String>{
        use std::os::unix::fs::OpenOptionsExt;
        let path=&self.source;
        if path.canonicalize().map_err(|_|"Audiobook source unavailable")?!=*path{return Err("Audiobook source moved; rescan".into())}
        let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK|libc::O_CLOEXEC).open(path).map_err(|_|"Audiobook source unavailable; rescan")?;
        let md=f.metadata().map_err(|_|"Audiobook source unavailable; rescan")?;
        let now=fs::symlink_metadata(path).map_err(|_|"Audiobook source unavailable; rescan")?;
        if !md.is_file()||!now.is_file()||now.file_type().is_symlink()||
            crate::folder::SourceFingerprint::from_metadata(&md)!=self.fingerprint||
            crate::folder::SourceFingerprint::from_metadata(&now)!=self.fingerprint{return Err("Audiobook source changed since validated scan; rescan".into())}
        Ok(())
    }
}
fn verify_book_sources(sources:&[VerifiedAacBook])->Result<(),String>{for source in sources{source.revalidate()?;}Ok(())}
fn book_spec_valid(t:&TrackSpec)->bool{
    let Some(book)=&t.audiobook else{return true};
    book.timing.valid()&&t.format=="aac"&&t.sample_rate==book.timing.sample_rate&&t.duration==book.timing.duration&&
        t.bitrate==book.timing.bitrate&&t.size as u64==book.fingerprint.size&&t.play_count==0&&t.rating==0&&
        t.disc==0&&t.disc_count==0&&!t.name.trim().is_empty()&&!t.artist.trim().is_empty()&&!t.album.trim().is_empty()&&
        t.album_artist.is_empty()&&t.composer.is_empty()&&
        Path::new(&t.native_path).extension().is_some_and(|x|x.eq_ignore_ascii_case("m4b"))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PlaylistSpec{pub name:String,pub persistent_id:Option<String>,pub members:Vec<u32>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LibrarySpec{pub name:String,#[serde(default)]pub library_persistent_id:Option<String>,pub management_uri:String,pub tracks:Vec<TrackSpec>,#[serde(default)]pub playlists:Vec<PlaylistSpec>}
#[derive(Clone,Copy)]
struct Format{kind:&'static str,code:[u8;4],tag:u32,flags:u32,aac:bool}
fn format(s:&str)->Option<Format>{
    Some(match s.to_ascii_lowercase().as_str(){
        "mp3"=>Format{kind:"MPEG audio file",code:*b" 3PM",tag:12,flags:0x02000003,aac:false},
        "aac"=>Format{kind:"AAC audio file",code:*b" A4M",tag:51,flags:1,aac:true},
        "m4a"=>Format{kind:"M4A audio file",code:*b" A4M",tag:51,flags:1,aac:true},
        "alac"=>Format{kind:"Apple Lossless audio file",code:*b" A4M",tag:60,flags:1,aac:true},
        // These are explicitly metadata reference candidates, not a claim
        // that legacy iTunes can decode or synchronize them.
        "flac"=>Format{kind:"FLAC audio file",code:*b"CALF",tag:52,flags:0x02000003,aac:false},
        "wav"=>Format{kind:"WAV audio file",code:*b" EVA",tag:53,flags:1,aac:false},
        "ogg"|"vorbis"=>Format{kind:"Ogg Vorbis audio file",code:*b" GGO",tag:54,flags:1,aac:false},
        "opus"=>Format{kind:"Opus audio file",code:*b"SUPO",tag:55,flags:1,aac:false},
        "aiff"|"aif"=>Format{kind:"AIFF audio file",code:*b"FFIA",tag:56,flags:1,aac:false},
        _=>return None
    })
}
fn le(v:u32)->[u8;4]{v.to_le_bytes()}
fn put(b:&mut[u8],at:usize,v:u32){b[at..at+4].copy_from_slice(&le(v));}
fn put16(b:&mut[u8],at:usize,v:u16){b[at..at+2].copy_from_slice(&v.to_le_bytes());}
fn put64(b:&mut[u8],at:usize,v:u64){b[at..at+8].copy_from_slice(&v.to_le_bytes());}
fn master(tag:&[u8;4],n:usize,count:u32)->Vec<u8>{let mut b=vec![0;n];b[..4].copy_from_slice(tag);put(&mut b,4,n as u32);put(&mut b,8,count);b}
fn section(kind:u32,body:&[u8])->Vec<u8>{let mut b=master(b"msdh",96,(96+body.len()) as u32);put(&mut b,12,kind);b.extend(body);b}
fn opaque(kind:u32,intern:u32,body:&[u8])->Vec<u8>{let mut b=master(b"mhoh",24,(24+body.len()) as u32);put(&mut b,12,kind);put(&mut b,16,intern);b.extend(body);b}
fn text(kind:u32,intern:u32,value:&str,uri:bool)->Vec<u8>{
    let (tag,bytes):(u32,Vec<u8>)=if uri{(2,value.as_bytes().to_vec())}
    else if value.is_ascii() && kind!=0x1fc{(3,value.as_bytes().to_vec())}else{(1,value.encode_utf16().flat_map(|n|n.to_le_bytes()).collect())};
    let mut payload=Vec::with_capacity(16+bytes.len());payload.extend(le(tag));payload.extend(le(bytes.len() as u32));payload.extend([0;8]);payload.extend(bytes);
    opaque(kind,intern,&payload)
}
#[derive(Default)]
struct Interns(HashMap<u32,HashMap<String,u32>>);
fn intern_namespace(kind:u32)->u32{match kind{0x12c=>3,0x190=>4,0x12d|0x12e|0x1b|0xc=>4,_=>kind}}
impl Interns{
    fn id(&mut self,kind:u32,v:&str)->u32{
        // Native iTunes shares the text table between tracks and their
        // album/artist association records. Separate fresh numbering for
        // each mhoh subtype is invalid when order differs.
        let namespace=intern_namespace(kind);
        let m=self.0.entry(namespace).or_default();let n=m.len() as u32+1;
        *m.entry(v.to_owned()).or_insert(n)
    }
}
struct Pids{random:fs::File,used:HashSet<u64>}
impl Pids{
    fn new()->Result<Self,String>{Ok(Self{random:fs::File::open("/dev/urandom").map_err(|e|e.to_string())?,used:HashSet::new()})}
    fn create(&mut self)->Result<u64,String>{loop{let mut r=[0;8];self.random.read_exact(&mut r).map_err(|e|e.to_string())?;let v=u64::from_le_bytes(r);if v!=0&&self.used.insert(v){return Ok(v)}}}
    fn reserve(&mut self,p:Option<&str>)->Result<u64,String>{
        if let Some(v)=p{let n=u64::from_str_radix(v,16).map_err(|_|"Invalid persistent ID")?;if v.len()!=16||n==0||!self.used.insert(n){return Err("Duplicate/invalid persistent ID".into())}Ok(n)}else{self.create()}
    }
}
fn association(tag:&[u8;4],size:usize,id:u32,pid:u64,fields:Vec<Vec<u8>>,flags:u32)->Vec<u8>{
    let mut b=master(tag,size,(size+fields.iter().map(Vec::len).sum::<usize>()) as u32);
    put(&mut b,12,fields.len() as u32);put(&mut b,16,id);put64(&mut b,20,pid);put(&mut b,28,flags);
    for f in fields{b.extend(f)}b
}
fn occurrence(track_id:u32,number:u32,pid:u64)->Vec<u8>{let mut b=master(b"mtph",84,84);put(&mut b,16,number);put(&mut b,24,track_id);put(&mut b,32,number);put64(&mut b,68,pid);b}
fn playlist(pid:u64,numeric:u32,title:&str,flags:u32,dist:u32,intern:u32,date:u32,items:Vec<Vec<u8>>,master_flag:bool)->Vec<u8>{
    let fields=[text(0x64,intern,title,false),opaque(0x6c,0,&[0;196])];
    let mut b=master(b"miph",3500,(3500+fields.iter().map(Vec::len).sum::<usize>()+items.iter().map(Vec::len).sum::<usize>()) as u32);
    put(&mut b,12,2);put(&mut b,16,items.len() as u32);put(&mut b,20,if master_flag{0x10000}else{0});put(&mut b,24,flags);put(&mut b,28,date);
    put(&mut b,436,0x008c0000);put64(&mut b,440,pid);put(&mut b,568,dist);put(&mut b,628,if master_flag{0}else{date});put(&mut b,1844,if dist==0xa01{0}else{0x01000000});put(&mut b,3392,numeric);
    for f in fields{b.extend(f)}for it in items{b.extend(it)}b
}
fn track(spec:&TrackSpec,id:u32,pid:u64,album:u32,artist:u32,secondary:u32,date:u32,interns:&mut Interns)->Result<Vec<u8>,String>{
    let fmt=format(&spec.format).ok_or("Unsupported reference format; constructor refused")?;
    if !book_spec_valid(spec){return Err("Unsupported AAC audiobook profile; constructor refused".into())}
    let mut fields=vec![];
    for (k,v) in [(2,spec.name.as_str()),(4,&spec.artist),(0x1b,&spec.album_artist),(3,&spec.album),(5,&spec.genre),(6,fmt.kind),(0xc,&spec.composer),(8,&spec.comments)]{
        if !v.is_empty(){fields.push(text(k,interns.id(k,v),v,false))}
    }
    fields.push(text(0xd,1,&spec.native_path,false));fields.push(text(0xb,2,&spec.location,true));
    let mut b=master(b"mith",756,(756+fields.iter().map(Vec::len).sum::<usize>()) as u32);
    put(&mut b,12,fields.len() as u32);put(&mut b,16,id);put(&mut b,20,1);
    for (o,v) in [(24,if fmt.aac{0}else{0x10000}),(32,date),(36,spec.size),(40,spec.duration),(80,fmt.tag),(92,u32::MAX),(120,spec.date_added.unwrap_or(date)),(144,0xffff0000),(152,(spec.sample_rate as f32).to_bits()),(200,if fmt.aac{0x100}else{0}),(220,album),(240,if spec.format=="alac"{0}else if fmt.aac{0x400}else{0x210}),(244,0x15d20),(256,if spec.format=="alac"{0}else if fmt.aac{0x378}else{0x450}),(260,fmt.flags),(288,if fmt.aac{0}else{0x73ea}),(296,if spec.format=="alac"{0x102}else if fmt.aac{0x100}else{0x10000}),(324,spec.size),(332,0x80808080),(336,0x8080),(476,if fmt.aac{0x100}else{0}),(480,artist),(500,secondary),(520,if spec.format=="alac"{0}else{0x20000}),(628,1),(736,0x10000),(76,spec.play_count)]{put(&mut b,o,v)}
    put16(&mut b,44,spec.track);put16(&mut b,48,spec.track_count);put16(&mut b,52,spec.year);put16(&mut b,56,spec.bitrate);put16(&mut b,104,spec.disc);put16(&mut b,106,spec.disc_count);
    b[108]=spec.rating;put64(&mut b,128,pid);b[140..144].copy_from_slice(&fmt.code);
    if let Some(book)=&spec.audiobook{
        let timing=&book.timing;b[140..144].copy_from_slice(b" B4M");
        for (o,v) in [(80,0x20033),(200,0x01000100),(232,1),(240,timing.priming),(244,timing.samples),(256,timing.padding),
            (260,1),(520,(timing.channels as u32)<<16),(628,8),(736,0)]{put(&mut b,o,v)}
    }
    for f in fields{b.extend(f)}Ok(b)
}
const SYSTEM:&[(u32,&str,u32,u32,u32)]=&[
 (69,"####!####",0x10007,0,0),(72,"Downloaded",0x10007,0x4100,4),(75,"Music",0x10007,0x400,4),
 (78,"Music Videos",0x10007,0x2f00,4),(81,"TV & Movies",0x10007,0x4000,4),(84,"Rentals",0x10030,0x700,4),
 (87,"Downloaded",0x10005,0x4200,4),(90,"Movies",0x10005,0x200,4),(93,"Home Videos",0x10005,0x3000,4),
 (96,"Downloaded",0x10026,0x4300,4),(99,"TV Shows",0x10026,0x300,4),(102,"Podcasts",0x10020,0xa01,5),
 (109,"Audiobooks",0x10007,0x500,4),(112,"Genius",0x10007,0x1a00,4)];
/// Fully independent record constructor, only for isolated candidate tests.
pub fn build_candidate(spec:&LibrarySpec)->Result<(Vec<u8>,Value),String>{
    if spec.tracks.len()>MAX_TRACKS||spec.playlists.len()>2000{return Err("Constructor laboratory limit exceeded".into())}
    if !spec.management_uri.starts_with("file://localhost/")||!spec.management_uri.ends_with('/')||spec.management_uri.contains(['\0','\n','\r']){
        return Err("Explicit distinct absolute management-folder file URI required".into());
    }
    let mut source_ids=HashSet::new();let mut pids=Pids::new()?;
    // Same-name cross-category author/album groupings are not verified.
    let has_books=spec.tracks.iter().any(|t|t.audiobook.is_some());
    let mut artist_category=HashMap::<String,bool>::new();
    let mut assigned=Vec::with_capacity(spec.tracks.len());
    for t in &spec.tracks{
        let effective=if t.album_artist.is_empty(){&t.artist}else{&t.album_artist};
        let category=t.audiobook.is_some();
        if has_books&&artist_category.insert(effective.clone(),category).is_some_and(|prior|prior!=category){return Err("Cross-category music/audiobook artist group is unverified".into())}
        if !book_spec_valid(t)||t.audiobook.as_ref().is_some_and(|b|b.source!=Path::new(&t.native_path)){return Err("Unsupported AAC audiobook profile/source".into())}
        if !source_ids.insert(t.source_id)||t.source_id==0||t.name.is_empty()||t.size==0||t.rating>100||
            t.location.starts_with(&spec.management_uri)||!t.location.starts_with("file://localhost/")||t.location.contains(['\0','\n','\r'])||
            t.native_path.contains(['\0','\n','\r'])||t.native_path.is_empty()||format(&t.format).is_none(){
            return Err("Invalid, unsupported or managed-root source track; no ITL generated".into())
        }
        if [&t.name,&t.artist,&t.album,&t.album_artist,&t.genre,&t.composer,&t.comments,&t.location,&t.native_path].iter().any(|v|v.len()>16_384){return Err("Metadata field exceeds limit".into())}
        assigned.push(pids.reserve(t.persistent_id.as_deref())?);
    }
    let library_pid=pids.reserve(spec.library_persistent_id.as_deref())?;
    let date=itl_rs::unix_to_apple(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs() as i64);
    let mut numeric=150u32;let mut next=||{numeric+=1;numeric};
    let mut track_ids=HashMap::new();for t in &spec.tracks{track_ids.insert(t.source_id,next());}
    let mut albums:BTreeMap<(String,String),(u32,u64)>=BTreeMap::new();let mut artists:BTreeMap<String,(u32,u64)>=BTreeMap::new();let mut explicit_album_artists=HashSet::new();
    for t in &spec.tracks{
        let album_artist=if t.album_artist.is_empty(){&t.artist}else{&t.album_artist};
        let k=(t.album.clone(),album_artist.clone());
        if !t.album_artist.is_empty(){explicit_album_artists.insert(k.clone());}
        if !albums.contains_key(&k){albums.insert(k,(next(),pids.create()?));}
        if !artists.contains_key(album_artist){artists.insert(album_artist.clone(),(next(),pids.create()?));}
    }
    let mut interns=Interns::default();
    let mut album_section=master(b"mlah",92,albums.len() as u32);put(&mut album_section,12,1);
    for ((name,artist),(id,pid)) in &albums{
        let mut fields=vec![text(0x12c,interns.id(0x12c,name),name,false),text(0x12d,interns.id(0x12d,artist),artist,false)];
        if explicit_album_artists.contains(&(name.clone(),artist.clone())){fields.push(text(0x12e,interns.id(0x12e,artist),artist,false));}
        let mut a=association(b"miah",88,*id,*pid,fields,0x10002);
        if artist_category.get(artist)==Some(&true){put(&mut a,40,0x2000)}
        album_section.extend(a);
    }
    let mut artist_section=master(b"mlih",100,artists.len() as u32);
    for (name,(id,pid)) in &artists{artist_section.extend(association(b"miih",100,*id,*pid,vec![text(0x190,interns.id(0x190,name),name,false)],2));}
    let mut track_section=master(b"mlth",92,spec.tracks.len() as u32);
    let mut track_report=Vec::new();
    for (t,pid) in spec.tracks.iter().zip(assigned){
        let k=(t.album.clone(),if t.album_artist.is_empty(){t.artist.clone()}else{t.album_artist.clone()});
        let id=track_ids[&t.source_id];let secondary=next();
        track_section.extend(track(t,id,pid,albums[&k].0,artists[&k.1].0,secondary,date,&mut interns)?);
        track_report.push(json!({"source_id":t.source_id,"track_id":id,"persistent_id":format!("{pid:016X}"),"location":t.location}));
    }
    let mut lists=master(b"mlph",92,(SYSTEM.len()+spec.playlists.len()) as u32);
    let mut playlist_report=Vec::new();
    for (i,(number,title,flags,dist,intern)) in SYSTEM.iter().enumerate(){
        let mut items=vec![];
        if i<3||(i==12&&has_books){for t in &spec.tracks{
            if i==0||((i==1||i==2)&&t.audiobook.is_none())||(i==12&&t.audiobook.is_some()){
                items.push(occurrence(track_ids[&t.source_id],next(),pids.create()?));
            }
        }}
        lists.extend(playlist(pids.create()?,*number,title,*flags,*dist,*intern,date,items,i==0));
    }
    for l in &spec.playlists{
        if l.name.is_empty()||l.name.len()>16_384||l.members.len()>250_000{return Err("Invalid ordinary playlist".into())}
        let pid=pids.reserve(l.persistent_id.as_deref())?;let number=next();let mut items=vec![];let mut members=vec![];
        for m in &l.members{let id=*track_ids.get(m).ok_or("Playlist references an absent track")?;items.push(occurrence(id,next(),pids.create()?));members.push(id);}
        lists.extend(playlist(pid,number,&l.name,0x10001,0,4,date,items,false));
        playlist_report.push(json!({"name":l.name,"persistent_id":format!("{pid:016X}"),"members":members}));
    }
    let mut info=master(b"mhgh",280,3);
    for (o,v) in [(12,0x002c0000),(40,0x10000),(48,0x10000),(52,0x03000100),(60,0x01000000),(72,2),(100,0x02000000),(148,0x10000),(168,86400),(180,date),(208,0x06000000),(212,u32::MAX),(216,u32::MAX),(220,0x103),(228,0x20002),(248,0x10000)]{put(&mut info,o,v)}
    let mut id_blob=vec![0,1,0,60];id_blob.extend(pids.create()?.to_le_bytes());id_blob.extend(pids.create()?.to_le_bytes());
    info.extend(opaque(0x1f7,0,&id_blob));info.extend(text(0x1fc,0,&spec.name,false));info.extend(opaque(0x205,0,&[1,1,1,0,0,0,1,2,0,0,0,0,0,0,0,0]));
    let mut sections=vec![];
    for (kind,data) in [(12,info),(9,album_section),(11,artist_section),(1,track_section),(13,master(b"mlth",92,0)),(23,master(b"stsh",96,0)),(2,lists),(14,master(b"mlph",92,0)),(21,master(b"mlsh",44,0)),(4,spec.management_uri.as_bytes().to_vec())]{sections.extend(section(kind,&data))}
    let mut h=[0u8;144];h[..4].copy_from_slice(b"hdfm");h[4..8].copy_from_slice(&144u32.to_be_bytes());
    h[12..16].copy_from_slice(&[0,63,0,1]);h[16]=10;h[17..27].copy_from_slice(VERSION);
    for (o,v) in [(48,11u32),(60,111),(68,spec.tracks.len() as u32),(72,(SYSTEM.len()+spec.playlists.len()) as u32),(76,albums.len() as u32),(84,artists.len() as u32),(88,100),(92,102400),(112,date)]{h[o..o+4].copy_from_slice(&v.to_be_bytes())}
    h[52..60].copy_from_slice(&library_pid.to_be_bytes());h[64..68].copy_from_slice(&[2,2,0,1]);h[80..84].copy_from_slice(&[0,56,1,0]);h[100..104].copy_from_slice(&(-18000i32).to_be_bytes());
    let mut inner=h;inner[..4].copy_from_slice(b"mfdh");
    for o in [4usize,8,48,60,68,72,76,84,88,92,100,112]{inner[o..o+4].reverse()}
    inner[12..16].copy_from_slice(&[63,0,1,0]);inner[52..60].copy_from_slice(&library_pid.to_le_bytes());inner[64..68].copy_from_slice(&[2,2,0,0]);inner[80..84].copy_from_slice(&[56,0,1,0]);
    put(&mut inner,8,(144+240+sections.len()) as u32);
    let mut payload=section(16,&inner);payload.extend(sections);
    let bytes=itl_rs::wrap_1210_candidate_experimental(h,&payload).map_err(|e|e.to_string())?;
    Ok((bytes,json!({"version":"12.10.11.2","library_persistent_id":format!("{library_pid:016X}"),"tracks":track_report,"playlists":playlist_report,"media_copied":false,"constructor_experimental":true})))
}
pub fn write_new_candidate(spec:&LibrarySpec,dest:&Path)->Result<Value,String>{
    write_new_candidate_cancellable(spec,dest,&std::sync::atomic::AtomicBool::new(false))
}
pub fn write_new_candidate_cancellable(spec:&LibrarySpec,dest:&Path,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if cancel.load(Ordering::Relaxed){return Err("Construction cancelled".into())}
    let book_sources=spec.tracks.iter().filter_map(|t|t.audiobook.clone()).collect::<Vec<_>>();verify_book_sources(&book_sources)?;
    let (bytes,report)=build_candidate(spec)?;
    let parent=dest.parent().unwrap_or(Path::new("."));
    if fs::symlink_metadata(dest).is_ok(){return Err("New ITL output already exists; no overwrite".into())}
    let mut pids=Pids::new()?;let stage=parent.join(format!(".wapititune-constructor-{:016x}.itl",pids.create()?));
    let result=(||{
        let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&stage).map_err(|e|e.to_string())?;
        f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
        let parsed=crate::itl::import_experimental(&stage)?;
        verify_projection(spec,&report,&parsed)?;
        if !book_sources.is_empty(){NativeGraph::parse(&bytes)?;verify_book_sources(&book_sources)?;}
        if cancel.load(Ordering::Relaxed){return Err("Construction cancelled; no ITL published".into())}
        fs::hard_link(&stage,dest).map_err(|e|e.to_string())?;
        if let Err(e)=verify_book_sources(&book_sources){
            use std::os::unix::fs::MetadataExt;
            let own=fs::symlink_metadata(&stage).ok().zip(fs::symlink_metadata(dest).ok()).is_some_and(|(a,b)|!b.file_type().is_symlink()&&a.dev()==b.dev()&&a.ino()==b.ino());
            if own{fs::remove_file(dest).map_err(|r|format!("{e}; cannot withdraw our new read-only candidate: {r}"))?;}
            else{return Err(format!("{e}; destination identity changed, preserve read-only recovery"))}
            return Err(e)
        }
        fs::File::open(parent).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;
        Ok(report)
    })();
    let _=fs::remove_file(&stage);result
}

// Verify independently parsed identities, source references, names and every
// occurrence before publishing. Unknown metadata is never silently treated as
// verified. No filesystem access to media is necessary.
fn same_reference(parsed:&Value,expected:&str)->bool{
    let Some(actual)=parsed.as_str()else{return false};
    actual==expected||match (crate::catalog::decode_local_file_uri(actual),crate::catalog::decode_local_file_uri(expected)){
        (Ok(a),Ok(b))=>a==b,_=>false
    }
}
fn verify_projection(spec:&LibrarySpec, report:&Value, parsed:&Value)->Result<(),String>{
    if parsed["Library Persistent ID"]!=report["library_persistent_id"] || parsed["Tracks"].as_object().map(|t|t.len())!=Some(spec.tracks.len()){return Err("Candidate library identity/count differs".into())}
    for (t,r) in spec.tracks.iter().zip(report["tracks"].as_array().ok_or("Missing track report")?){
        let id=r["track_id"].as_u64().ok_or("Missing generated track ID")?.to_string();
        let row=&parsed["Tracks"][&id];
        if t.audiobook.is_some()&&(row["RockDock ITL Inferred Category"]!="audiobooks"||
            row["Kind"]!="AAC audio file"||row["Bit Rate"]!=t.bitrate||row["Sample Rate"]!=t.sample_rate){return Err("Audiobook native category/rates differ on readback".into())}
        if row["Persistent ID"]!=r["persistent_id"]||!same_reference(&row["Location"],&t.location)||row["Name"]!=t.name||row["Size"]!=t.size||row["Total Time"]!=t.duration {
            return Err(format!("Read-back track identity/location/name/size/duration differs (source ID {})",t.source_id))
        }
        for (field,expected) in [("Artist",&t.artist),("Album",&t.album),("Album Artist",&t.album_artist),("Genre",&t.genre),("Composer",&t.composer),("Comments",&t.comments)]{
            if row[field].as_str().unwrap_or("")!=expected{return Err(format!("Read-back {field} differs (source ID {})",t.source_id))}
        }
        for (field,expected) in [("Year",u64::from(t.year)),("Track Number",u64::from(t.track)),("Track Count",u64::from(t.track_count)),("Disc Number",u64::from(t.disc)),("Disc Count",u64::from(t.disc_count)),("Play Count",u64::from(t.play_count)),("Rating",u64::from(t.rating))]{
            if row[field].as_u64().unwrap_or(0)!=expected{return Err(format!("Read-back {field} differs (source ID {})",t.source_id))}
        }
    }
    if spec.tracks.iter().any(|t|t.audiobook.is_some()){
        let all=report["tracks"].as_array().ok_or("Missing report tracks")?;
        for i in [0,1,2,12]{
            let wanted=spec.tracks.iter().zip(all).filter(|(t,_)|i==0||((i==1||i==2)&&t.audiobook.is_none())||(i==12&&t.audiobook.is_some()))
                .map(|(_,r)|json!({"Track ID":r["track_id"]})).collect::<Vec<_>>();
            if parsed["Playlists"][i]["Playlist Items"]!=json!(wanted){return Err("Audiobook system membership differs on readback".into())}
        }
    }
    for r in report["playlists"].as_array().ok_or("Missing list report")?{
        let row=parsed["Playlists"].as_array().ok_or("Missing parsed playlists")?.iter().find(|p|p["Playlist Persistent ID"]==r["persistent_id"]).ok_or("Generated playlist ID missing")?;
        let members=row["Playlist Items"].as_array().ok_or("No parsed membership")?.iter().map(|v|v["Track ID"].clone()).collect::<Vec<_>>();
        if row["Name"]!=r["name"]||json!(members)!=r["members"]{return Err("Generated playlist differs".into())}
    }
    Ok(())
}

/// Convert only supported container/codec rows to the independently verified
/// native representation. Scanner-generated IDs are retained for initial
/// creation; append allocates fresh IDs from the existing native graph.
struct NativeScanAssessment{
    tracks:Vec<TrackSpec>, omitted_fields:BTreeMap<String,usize>, reasons:BTreeMap<String,usize>, rejected:crate::folder::MediaOmissions,
}
fn assess_scan_track_specs(scan:&crate::folder::ScanResult,retain_pid:bool,cancel:&std::sync::atomic::AtomicBool)->Result<NativeScanAssessment,String>{
    use std::sync::atomic::Ordering;
    let rows=scan.library["Tracks"].as_object().ok_or("Missing scanned tracks")?;
    let mut counts=BTreeMap::<String,usize>::new();
    let mut rejected=crate::folder::MediaOmissions::default();
    let mut omitted_fields=BTreeMap::<String,usize>::new();
    let mut tracks=Vec::new();
    let represented=["Track ID","Persistent ID","Name","Artist","Album","Album Artist","Genre","Composer","Comments","Location","Kind","Size","Total Time","Year","Track Number","Track Count","Disc Number","Disc Count","Bit Rate","Sample Rate","Play Count","Rating","Date Added"];
    for row in rows.values(){
        if cancel.load(Ordering::Relaxed){return Err("Scan cancelled; no ITL created".into())}
        let field=|k:&str|row[k].as_str().unwrap_or("").to_owned();
        let number=|k:&str|row[k].as_u64().unwrap_or(0);
        let kind=field("Kind");
        let loc=field("Location");
        let path=crate::catalog::decode_local_file_uri(&loc)?;
        let ext=path.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
        // The music-only ITL writer must not turn a suffix-only or
        // explicit audiobook/video/etc. into a Music playlist occurrence.
        // Scanner's typed native ilst evidence is available before generic
        // metadata conversion. A missing/ambiguous field is not proof.
        let media_kind=&row["RockDock MP4 Media Kind"];
        let audiobook=if ext=="m4b"&&kind=="Mp4"&&media_kind.as_u64()==Some(2)&&row["RockDock MP4 Codec"]=="AAC"{
            let timing:Option<crate::aac_book::Timing>=serde_json::from_value(row["RockDock AAC Book Timing"].clone()).ok();
            let binding=timing.zip(serde_json::from_value::<crate::folder::SourceFingerprint>(row["RockDock Source Fingerprint"].clone()).ok())
                .zip(row["RockDock AAC Book Source"].as_str().and_then(|uri|crate::catalog::decode_local_file_uri(uri).ok()))
                .map(|((timing,fingerprint),source)|VerifiedAacBook{timing,fingerprint,source});
            binding.filter(|b|b.timing.valid()&&number("Size")==b.fingerprint.size&&!field("Name").trim().is_empty()&&!field("Artist").trim().is_empty()&&!field("Album").trim().is_empty()&&
                field("Album Artist").is_empty()&&field("Composer").is_empty()&&number("Disc Number")==0&&number("Disc Count")==0&&number("Play Count")==0&&number("Rating")==0)
        }else{None};
        if audiobook.is_none()&&(ext=="m4b" || (kind=="Mp4" && *media_kind!=json!("absent") && media_kind.as_u64()!=Some(1))){
            let reason="M4B / catégorie MP4 non musicale ou indéterminée : profil natif AAC-LC strict non validé ; lecture locale conservée";
            *counts.entry(reason.into()).or_default()+=1;rejected.record(&path,reason);
            continue
        }
        // Lofty reports container types, not the specific MP4/Ogg codec.
        // The M4A/Ogg labels are intentionally generic reference metadata.
        let fmt=match (kind.as_str(),ext.as_str()){
            ("Mp4","m4b") if audiobook.is_some()=>"aac",
            ("Mpeg","mp3")=>"mp3",("Flac","flac")=>"flac",
            ("Mp4","m4a"|"mp4") if row["RockDock MP4 Codec"]=="AAC"=>"aac",
            ("Mp4","m4a"|"mp4") if row["RockDock MP4 Codec"]=="ALAC"=>"alac",
            ("Wav","wav")=>"wav",("Vorbis","ogg"|"oga")=>"vorbis",
            ("Opus","opus"|"ogg"|"oga")=>"opus",("Aiff","aiff"|"aif"|"aifc")=>"aiff",
            _=>{let reason=format!("{kind}/{ext}/{}",row["RockDock MP4 Codec"].as_str().unwrap_or("?"));rejected.record(&path,&reason);*counts.entry(reason).or_default()+=1;continue}
        };
        if ["Size","Total Time","Track ID","Sample Rate","Play Count"].iter().any(|k|number(k)>u32::MAX as u64)||["Year","Track Number","Track Count","Disc Number","Disc Count","Bit Rate"].iter().any(|k|number(k)>u16::MAX as u64)||number("Rating")>100{
            let reason="metadata exceeds native field capacity";*counts.entry(reason.into()).or_default()+=1;rejected.record(&path,reason);continue
        }
        for k in row.as_object().ok_or("Invalid scan row")?.keys(){
            if !represented.contains(&k.as_str())&&!k.starts_with("RockDock "){*omitted_fields.entry(k.clone()).or_default()+=1;}
        }
        let Some(native_path)=path.to_str()else{let reason="Non-UTF8 media path is not yet supported by this ITL writer";*counts.entry(reason.into()).or_default()+=1;rejected.record(&path,reason);continue};
        tracks.push(TrackSpec{source_id:number("Track ID") as u32,persistent_id:if retain_pid{row["Persistent ID"].as_str().map(str::to_owned)}else{None},
            name:field("Name"),artist:field("Artist"),album:field("Album"),album_artist:field("Album Artist"),genre:field("Genre"),composer:field("Composer"),comments:field("Comments"),
            location:loc,native_path:native_path.to_owned(),format:fmt.into(),size:number("Size") as u32,duration:audiobook.as_ref().map(|b|b.timing.duration).unwrap_or(number("Total Time") as u32),
            year:u16::try_from(number("Year")).unwrap_or(0),track:u16::try_from(number("Track Number")).unwrap_or(0),track_count:u16::try_from(number("Track Count")).unwrap_or(0),
            disc:u16::try_from(number("Disc Number")).unwrap_or(0),disc_count:u16::try_from(number("Disc Count")).unwrap_or(0),bitrate:audiobook.as_ref().map(|b|b.timing.bitrate).unwrap_or(u16::try_from(number("Bit Rate")).unwrap_or(0)),sample_rate:audiobook.as_ref().map(|b|b.timing.sample_rate).unwrap_or(number("Sample Rate") as u32),
            play_count:number("Play Count") as u32,rating:number("Rating") as u8,date_added:None,audiobook});
    }
    if !retain_pid{tracks.sort_by_key(|t|t.source_id);}
    Ok(NativeScanAssessment{tracks,omitted_fields,reasons:counts,rejected})
}
fn scan_track_specs(scan:&crate::folder::ScanResult,retain_pid:bool,cancel:&std::sync::atomic::AtomicBool)->Result<(Vec<TrackSpec>,BTreeMap<String,usize>),String>{
    if scan.recognized_unsupported.count>0{return Err(scan.recognized_unsupported.refusal())}
    let assessed=assess_scan_track_specs(scan,retain_pid,cancel)?;
    if !assessed.reasons.is_empty(){return Err(format!("Native media selection refused: {} tracks scanned; no ITL written because these formats/fields are unverified: {}. Rejected paths (up to 100): {}",scan.imported,json!(assessed.reasons),json!(assessed.rejected.examples)))}
    Ok((assessed.tracks,assessed.omitted_fields))
}
/// Explicit source-only compatibility report. Uses the actual scanner and
/// exact same profile validator as native writes; no library destination,
/// managed media staging, token, or automatic subset. Profile eligibility
/// is not a guarantee that an existing native graph can accept associations,
/// that the files stay unchanged, or that a physical device supports them.
pub fn preview_native_media(paths:&[std::path::PathBuf],recursive:bool,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if paths.is_empty()||paths.len()>1000||(recursive&&paths.len()!=1){return Err("Choose one folder or up to 1000 selected files/folders".into())}
    let scan=if recursive {crate::folder::scan_native_review(&paths[0],cancel,|a,b|progress(a,b))?}else{
        let expanded=crate::folder::expand_native_preview(paths,cancel)?;
        let mut scan=if expanded.files.is_empty(){empty_native_scan()}else{crate::folder::scan_files(&expanded.files,cancel,|a,b|progress(a,b))?};
        scan.recognized_unsupported.count+=expanded.recognized_unsupported.count;
        scan.recognized_unsupported.examples.extend(expanded.recognized_unsupported.examples);scan.recognized_unsupported.examples.truncate(100);
        scan.other_unscanned_files+=expanded.other_unscanned_files;
        scan.ignored+=expanded.other_unscanned_files+expanded.recognized_unsupported.count;
        scan
    };
    if cancel.load(Ordering::Relaxed){return Err("Compatibility review cancelled; no files changed".into())}
    let assessed=assess_scan_track_specs(&scan,false,cancel)?;
    let candidate_examples=assessed.tracks.iter().take(100).map(|t|json!({"uri":t.location,"path":t.native_path,"format":t.format,"category":if t.audiobook.is_some(){"audiobooks"}else{"music"}})).collect::<Vec<_>>();
    if cancel.load(Ordering::Relaxed){return Err("Compatibility review cancelled; no files changed".into())}
    Ok(json!({"read_only":true,"complete_metadata_fidelity":false,"examples_limit_per_group":100,"audio_rows_scanned":scan.imported,
        "eligible_profile_count":assessed.tracks.len(),"eligible_profile_examples":candidate_examples,"recognized_unscanned_media":scan.recognized_unsupported,
        "native_profile_rejected":assessed.rejected,"native_profile_reasons":assessed.reasons,"other_unscanned_files":scan.other_unscanned_files,"ignored_entries":scan.ignored,
        "metadata_warning_count":scan.warnings.len(),"metadata_warning_examples":scan.warnings.iter().take(100).collect::<Vec<_>>(),
        "omitted_metadata_fields":assessed.omitted_fields,"native_format_blocked":scan.recognized_unsupported.count>0||assessed.rejected.count>0}))
}


/// Folder scan to a new, experimental ITL, preserving external references.
pub fn scan_to_new_itl(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    scan_to_new_itl_observed(source,dest,cancel,progress,|_|Ok(()))
}
pub fn scan_to_new_itl_observed(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<Value,String>{
    if fs::symlink_metadata(edit_marker(dest)?).is_ok(){return Err("Destination has an existing ownership marker".into())}
    let (mut report,_)=scan_to_new_itl_inner(source,dest,None,false,cancel,progress,observe)?;
    // A failed marker can never grant edit access. Keep a newly generated
    // valid ITL as read-only with an explicit diagnostic; no silent loss.
    match mark_new_native_library(dest){
        Ok(())=>report["native_editable"]=json!(true),
        Err(e)=>{report["native_editable"]=json!(false);report["native_edit_warning"]=json!(e);}
    }
    Ok(report)
}
fn scan_to_new_itl_inner(source:&Path,dest:&Path,library_pid:Option<String>,owned_empty:bool,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<(Value,Vec<VerifiedAacBook>),String>{
    use std::sync::atomic::Ordering;
    if dest.extension().and_then(|v|v.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("itl"){return Err("Choose a new .itl file".into())}
    if fs::symlink_metadata(dest).is_ok(){return Err("Choose a new file; existing library will not be overwritten".into())}
    let parent=dest.parent().ok_or("Missing ITL destination folder")?.canonicalize().map_err(|e|e.to_string())?;
    let source=source.canonicalize().map_err(|e|e.to_string())?;
    if source.starts_with(&parent){return Err("Choose music outside the management directory".into())}
    if !owned_empty && parent.starts_with(&source) && fs::read_dir(&parent).map_err(|e|e.to_string())?.next().is_some(){
        return Err("When scanning the parent music directory, the new management directory must be empty".into())
    }
    let scan=crate::folder::scan_observed(&source,cancel,|a,b|progress(a,b),observe)?;
    if cancel.load(Ordering::Relaxed){return Err("Scan cancelled; no ITL created".into())}
    let (tracks,omitted_fields)=scan_track_specs(&scan,true,cancel)?;
    if tracks.is_empty(){return Err("No recognized media; no ITL created".into())}
    let management_uri=format!("{}/",crate::media_map::uri(&parent).replacen("file:///","file://localhost/",1).trim_end_matches('/'));
    let spec=LibrarySpec{name:if owned_empty{"Wapititune Library".into()}else{dest.file_stem().and_then(|v|v.to_str()).unwrap_or("Wapititune Preview").into()},library_persistent_id:library_pid,management_uri,tracks,playlists:vec![]};
    let book_sources=spec.tracks.iter().filter_map(|t|t.audiobook.clone()).collect::<Vec<_>>();
    let mut report=write_new_candidate_cancellable(&spec,dest,cancel)?;
    report["scan"]=json!({"imported":scan.imported,"ignored":scan.ignored,"other_unscanned_files":scan.other_unscanned_files,"warning_count":scan.warnings.len(),"warnings":scan.warnings.iter().take(100).collect::<Vec<_>>(),"omitted_metadata_fields":omitted_fields,"complete_metadata_fidelity":false});
    Ok((report,book_sources))
}


/// Default OOBE path. Create the directory only after confirmation; if the
/// operation fails remove only empty directories that this operation created.
pub fn scan_to_default_itl(source:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<(std::path::PathBuf,Value),String>{
    scan_to_default_itl_observed(source,cancel,progress,|_|Ok(()))
}
pub fn scan_to_default_itl_observed(source:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<(std::path::PathBuf,Value),String>{
    let dest=crate::itunes_folder::default_itl_path()?;
    if is_owned_empty(&dest){fill_owned_default_observed(source,&dest,cancel,progress,observe).map(|v|(dest,v))}
    else{scan_to_default_path_observed(source,&dest,cancel,progress,observe).map(|v|(dest,v))}
}
pub fn scan_to_default_path(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    scan_to_default_path_observed(source,dest,cancel,progress,|_|Ok(()))
}
fn scan_to_default_path_observed(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if cancel.load(Ordering::Relaxed){return Err("Scan cancelled; no folder created".into())}
    let folder=dest.parent().ok_or("Missing default folder")?;
    if fs::symlink_metadata(dest).is_ok(){return Err("Existing default library; open it or choose another location".into())}
    let mut created=Vec::new();
    let result=(||{
        prepare_default_folder(folder,&mut created)?;
        scan_to_new_itl_observed(source,dest,cancel,progress,observe)
    })();
    if result.is_err()&&!dest.exists(){for p in created.iter().rev(){let _=fs::remove_dir(p);}}
    result
}


fn prepare_default_folder(folder:&Path,created:&mut Vec<std::path::PathBuf>)->Result<(),String>{
    let mut missing=Vec::new();let mut current=folder;
    loop{
        match fs::symlink_metadata(current){
            Ok(m) if m.is_dir()&&!m.file_type().is_symlink()=>break,
            Ok(_)=>return Err("Default management path is not a real directory".into()),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{missing.push(current.to_owned());current=current.parent().ok_or("Invalid default directory")?;},
            Err(e)=>return Err(e.to_string())
        }
    }
    for p in missing.into_iter().rev(){
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&p).map_err(|e|e.to_string())?;
        created.push(p);
    }
    Ok(())
}
fn marker(dest:&Path)->std::path::PathBuf{dest.with_file_name(".wapititune-empty-owner.json")}
fn file_hash(path:&Path)->Result<String,String>{
    use sha2::{Sha256,Digest};
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|e|e.to_string())?;
    let md=f.metadata().map_err(|e|e.to_string())?;
    if !md.is_file()||md.len()>2*1024*1024{return Err("Not an owned empty library".into())}
    let mut data=Vec::new();f.take(2*1024*1024+1).read_to_end(&mut data).map_err(|e|e.to_string())?;
    if data.len() as u64!=md.len(){return Err("Empty library changed".into())}
    Ok(format!("{:x}",Sha256::digest(&data)))
}
fn owned_empty_pid(dest:&Path)->Result<String,String>{
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(marker(dest)).map_err(|_|"No owned empty library marker")?;
    if !f.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Invalid marker".into())}
    let mut text=String::new();f.take(4096).read_to_string(&mut text).map_err(|e|e.to_string())?;
    let v:Value=serde_json::from_str(&text).map_err(|e|e.to_string())?;
    if v["sha256"].as_str()!=Some(&file_hash(dest)?){return Err("Empty library changed; no replacement permitted".into())}
    let parsed=crate::itl::import_experimental(dest)?;
    if parsed["Tracks"].as_object().map(|x|x.len())!=Some(0)||parsed["Library Persistent ID"]!=v["library_persistent_id"]{return Err("Not an owned empty library".into())}
    Ok(v["library_persistent_id"].as_str().ok_or("Missing library ID")?.to_owned())
}
pub fn is_owned_empty(dest:&Path)->bool{owned_empty_pid(dest).is_ok()}
pub fn open_or_create_default_empty()->Result<std::path::PathBuf,String>{
    let dest=crate::itunes_folder::default_itl_path()?;
    if fs::symlink_metadata(&dest).is_ok(){return Ok(dest)}
    create_empty_at(&dest)
}
/// Explicit custom-library creation. Existing files are never opened as new,
/// overwritten or touched; the caller may choose Open separately.
pub fn create_empty_at(dest:&Path)->Result<std::path::PathBuf,String>{
    if dest.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("itl"){return Err("New .itl file required".into())}
    if fs::symlink_metadata(dest).is_ok(){return Err("That ITL already exists; open it or use a different folder".into())}
    let parent=dest.parent().ok_or("Missing library folder")?;
    let mut created=Vec::new();
    let result=(||{
        prepare_default_folder(parent,&mut created)?;
        if fs::symlink_metadata(marker(&dest)).is_ok(){return Err("An earlier empty-library marker exists; choose an alternate library".into())}
        let management_uri=format!("{}/",crate::media_map::uri(parent).replacen("file:///","file://localhost/",1).trim_end_matches('/'));
        let spec=LibrarySpec{name:"Wapititune Library".into(),library_persistent_id:None,management_uri,tracks:vec![],playlists:vec![]};
        let report=write_new_candidate(&spec,&dest)?;
        let v=json!({"sha256":file_hash(&dest)?,"library_persistent_id":report["library_persistent_id"]});
        let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(marker(&dest)).map_err(|e|e.to_string())?;
        f.write_all(v.to_string().as_bytes()).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
        Ok(dest.to_owned())
    })();
    if result.is_err()&&!dest.exists(){for p in created.iter().rev(){let _=fs::remove_dir(p);}}
    result
}
/// Only an exact Wapititune-owned empty candidate may be filled. Keep the
/// displaced original as a separately named backup. Linux atomic exchange
/// means even a concurrent external replacement is never silently destroyed.
pub fn fill_owned_default(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    fill_owned_default_observed(source,dest,cancel,progress,|_|Ok(()))
}
pub fn fill_owned_default_observed(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<Value,String>{
    use std::{ffi::CString,os::unix::ffi::OsStrExt,sync::atomic::Ordering};
    let pid=owned_empty_pid(dest)?;let old_hash=file_hash(dest)?;
    let mut ids=Pids::new()?;
    let token=ids.create()?;
    let candidate=dest.with_file_name(format!(".wapititune-initial-fill-{token:016x}.itl"));
    let marker_stage=dest.with_file_name(format!(".wapititune-initial-owner-{token:016x}.json"));
    let owner=edit_marker(dest)?;
    if fs::symlink_metadata(&owner).is_ok(){return Err("Existing edit ownership marker prevents initial fill".into())}
    let lock=dest.with_file_name(".wapititune-initial-fill.lock");
    let _guard=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&lock).map_err(|_|"Another initial import is in progress")?;
    let result=(||{
        let (report,book_sources)=scan_to_new_itl_inner(source,&candidate,Some(pid.clone()),true,cancel,progress,observe)?;
        if cancel.load(Ordering::Relaxed){return Err("Import cancelled; initial library intact".into())}
        if owned_empty_pid(dest)?!=pid||file_hash(dest)?!=old_hash{return Err("Initial library changed; candidate not installed".into())}
        let raw=regular_bytes(&candidate)?;NativeGraph::parse(&raw)?;
        let projection=crate::itl::import_experimental_bytes(&raw)?;
        write_exclusive(&marker_stage,marker_data(&raw,&projection).to_string().as_bytes())?;
        if cancel.load(Ordering::Relaxed){return Err("Import cancelled; initial library intact".into())}
        if owned_empty_pid(dest)?!=pid||file_hash(dest)?!=old_hash{return Err("Initial library changed; candidate not installed".into())}

        let a=CString::new(candidate.as_os_str().as_bytes()).map_err(|_|"Invalid destination")?;
        let b=CString::new(dest.as_os_str().as_bytes()).map_err(|_|"Invalid destination")?;
        let exchange=||if unsafe{libc::renameat2(libc::AT_FDCWD,a.as_ptr(),libc::AT_FDCWD,b.as_ptr(),libc::RENAME_EXCHANGE)}==0{Ok(())}else{Err(std::io::Error::last_os_error().to_string())};
        verify_book_sources(&book_sources)?;
        exchange()?;
        if file_hash(&candidate).ok().as_deref()!=Some(old_hash.as_str()){
            exchange().map_err(|e|format!("Unexpected concurrent change; recover both files: {e}"))?;
            return Err("Initial library changed concurrently; original restored".into())
        }
        if let Err(e)=verify_book_sources(&book_sources){
            if regular_bytes(dest).ok().as_deref()==Some(raw.as_slice())&&file_hash(&candidate).ok().as_deref()==Some(old_hash.as_str()){
                exchange().map_err(|r|format!("{e}; cannot restore original, retain both files: {r}"))?;
            }else{return Err(format!("{e}; native revision uncertain, preserve recovery"))}
            return Err(e)
        }
        if let Err(e)=fs::hard_link(&marker_stage,&owner){
            // Never overwrite a marker. The original empty ITL can be
            // restored if both names still match the verified transaction.
            if regular_bytes(dest).ok().as_deref()==Some(raw.as_slice()){exchange().map_err(|r|format!("Edit ownership installation failed: {e}; rollback failed: {r}"))?;}
            return Err(format!("Edit ownership installation failed; original preserved: {e}"))
        }
        // The original survives at the unique hidden candidate path. No
        // deletion is attempted after a successful exchange.
        let _=fs::remove_file(marker(dest));
        fs::File::open(dest.parent().ok_or("Missing parent")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;
        let mut report=report;report["native_editable"]=json!(true);Ok(report)
    })();
    let _=fs::remove_file(&marker_stage);
    let _=fs::remove_file(&lock);
    if result.is_err(){
        // Avoid deleting the displaced original on an ambiguous exchange.
        if file_hash(dest).ok().as_deref()==Some(old_hash.as_str()){let _=fs::remove_file(&candidate);}
    }
    result
}


// Strict raw edit of our own synthesized 12.10.11.2 graph, not a generic
// native iTunes editor. Preserve every track and playlist record except
// the known shared intern/artist-reference fields; no metadata reconstruction.
fn get32(b:&[u8],o:usize)->Result<u32,String>{b.get(o..o+4).and_then(|v|v.try_into().ok()).map(u32::from_le_bytes).ok_or("Truncated record".into())}
fn get64(b:&[u8],o:usize)->Result<u64,String>{b.get(o..o+8).and_then(|v|v.try_into().ok()).map(u64::from_le_bytes).ok_or("Truncated record".into())}
fn split_records(body:&[u8],master_tag:&[u8;4],master_size:usize,tag:&[u8;4],record_size:usize)->Result<(Vec<u8>,Vec<Vec<u8>>),String>{
    if body.get(..4)!=Some(master_tag)||get32(body,4)? as usize!=master_size{return Err("Unexpected master record".into())}
    let count=get32(body,8)? as usize;if count>250_000{return Err("Record limit exceeded".into())}
    let mut at=master_size;let mut records=Vec::with_capacity(count);
    for _ in 0..count{
        let header=body.get(at..).ok_or("Missing record")?;
        if header.get(..4)!=Some(tag)||get32(header,4)? as usize!=record_size{return Err("Unexpected record layout".into())}
        let len=get32(header,8)? as usize;
        if len<record_size{return Err("Invalid record length".into())}
        let end=at.checked_add(len).ok_or("Record overflow")?;
        records.push(body.get(at..end).ok_or("Truncated record")?.to_vec());at=end;
    }
    if at!=body.len(){return Err("Unexpected trailing record bytes".into())}
    Ok((body[..master_size].to_vec(),records))
}
fn join_records(mut master:Vec<u8>,records:Vec<Vec<u8>>)->Vec<u8>{
    put(&mut master,8,records.len() as u32);for r in records{master.extend(r)}master
}
fn field_offsets(record:&[u8],header_size:usize)->Result<(Vec<(usize,u32)>,usize),String>{
    let count=get32(record,12)? as usize;if count>1024{return Err("Invalid field count".into())}
    let mut fields=Vec::new();let mut at=header_size;
    for _ in 0..count{
        let field=record.get(at..).ok_or("Missing data field")?;
        if field.get(..4)!=Some(b"mhoh")||get32(field,4)?!=24{return Err("Unsupported data field layout".into())}
        let len=get32(field,8)? as usize;let kind=get32(field,12)?;
        if len<24||at.checked_add(len).is_none_or(|end|end>record.len()){return Err("Truncated field".into())}
        fields.push((at,kind));at+=len;
    }
    Ok((fields,at))
}
fn field_text(record:&[u8],offset:usize)->Result<String,String>{
    let len=get32(record,offset+8)? as usize;
    if len<40{return Err("Truncated text field".into())}
    let encoding=get32(record,offset+24)?;
    let n=get32(record,offset+28)? as usize;
    if n!=len-40{return Err("Unexpected string field length".into())}
    let bytes=record.get(offset+40..offset+40+n).ok_or("Truncated text")?;
    match encoding{
        1 if n%2==0=>String::from_utf16(&bytes.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect::<Vec<_>>()).map_err(|_|"Invalid UTF-16".into()),
        3 if bytes.is_ascii()=>String::from_utf8(bytes.to_vec()).map_err(|_|"Invalid ASCII".into()),
        _=>Err("Unexpected constructor string encoding".into())
    }
}
fn text_kind(record:&[u8],fields:&[(usize,u32)],kind:u32)->Result<Option<String>,String>{
    let mut found=fields.iter().filter(|(_,k)|*k==kind);
    let v=found.next().map(|(at,_)|field_text(record,*at)).transpose()?;
    if found.next().is_some(){return Err("Duplicate text field".into())}
    Ok(v)
}
fn patch_interns(record:&mut[u8],fields:&[(usize,u32)],interns:&mut Interns)->Result<usize,String>{
    let mut changed=0;
    for (at,kind) in fields{
        if matches!(kind,3|4|0xc|0x1b|0x12c|0x12d|0x12e|0x190){
            let v=field_text(record,*at)?;
            let id=interns.id(*kind,&v);
            if get32(record,*at+16)?!=id{put(record,*at+16,id);changed+=1;}
        }
    }
    Ok(changed)
}
#[derive(Debug)]
struct RepairTrack{effective_artist:String}

/// Repair ONLY a known Wapititune-generated copy with the shared-intern bug.
/// Returns corrected bytes, preserving all track/playlist fields, library PID
/// and track/playlist PIDs. The caller independently validates projection.
pub fn repair_own_candidate_bytes(raw:&[u8])->Result<(Vec<u8>,Value),String>{
    let (mut header,inner)=itl_rs::unwrap_1210_candidate_experimental(raw).map_err(|e|e.to_string())?;
    // Match the exact version and independent-constructor envelope flags.
    if header[64..68]!=[2,2,0,1]||header[80..84]!=[0,56,1,0]{return Err("Not a recognized independent constructor candidate".into())}
    let mut sections=BTreeMap::<u32,Vec<u8>>::new();let mut order=Vec::new();let mut at=0;
    while at<inner.len(){
        let header=inner.get(at..).ok_or("Missing section")?;
        if header.get(..4)!=Some(b"msdh")||get32(header,4)?!=96{return Err("Unexpected section layout".into())}
        let len=get32(header,8)? as usize;let kind=get32(header,12)?;
        if len<96||at.checked_add(len).is_none_or(|end|end>inner.len()){return Err("Invalid section length".into())}
        if sections.insert(kind,inner[at+96..at+len].to_vec()).is_some(){return Err("Duplicate constructor section".into())}
        order.push(kind);at+=len;
    }
    if order!=[16,12,9,11,1,13,23,2,14,21,4]{return Err("Unexpected constructor section order".into())}
    let (track_master,mut tracks)=split_records(&sections[&1],b"mlth",92,b"mith",756)?;
    let (album_master,mut albums)=split_records(&sections[&9],b"mlah",92,b"miah",88)?;
    let (artist_master,artists)=split_records(&sections[&11],b"mlih",100,b"miih",100)?;
    let (_,lists)=split_records(&sections[&2],b"mlph",92,b"miph",3500)?;
    let mut max_numeric=112u32;let mut pids=Pids::new()?;
    let libpid=u64::from_be_bytes(header[52..60].try_into().unwrap());
    if libpid==0{return Err("Invalid library ID".into())}
    pids.used.insert(libpid);
    let mut remember_pid=|pid:u64|if pid!=0&&pids.used.insert(pid){Ok(())}else{Err("Nonunique constructor PID".to_owned())};
    for r in &tracks{max_numeric=max_numeric.max(get32(r,16)?).max(get32(r,500)?);remember_pid(get64(r,128)?)?}
    for r in albums.iter().chain(artists.iter()){max_numeric=max_numeric.max(get32(r,16)?);remember_pid(get64(r,20)?)?}
    for r in &lists{
        max_numeric=max_numeric.max(get32(r,3392)?);remember_pid(get64(r,440)?)?;
        let (_,mut pos)=field_offsets(r,3500)?;let n=get32(r,16)? as usize;
        if n>250_000{return Err("Occurrence count limit".into())}
        for _ in 0..n{
            if r.get(pos..pos+4)!=Some(b"mtph")||get32(r,pos+4)?!=84||get32(r,pos+8)?!=84{return Err("Unknown occurrence".into())}
            max_numeric=max_numeric.max(get32(r,pos+16)?).max(get32(r,pos+32)?);remember_pid(get64(r,pos+68)?)?;pos+=84;
        }
        if pos!=r.len(){return Err("Unexpected playlist trailing bytes".into())}
    }
    let mut interns=Interns::default();let mut info=Vec::with_capacity(tracks.len());let mut groups=BTreeMap::<u32,(String,String,bool)>::new();let mut changes=0usize;
    for r in &mut tracks{
        let (fields,end)=field_offsets(r,756)?;if end!=r.len(){return Err("Unexpected track trailing bytes".into())}
        let a=text_kind(r,&fields,4)?.unwrap_or_default();let aa=text_kind(r,&fields,0x1b)?.unwrap_or_default();
        let effective=if aa.is_empty(){a}else{aa.clone()};
        let album=text_kind(r,&fields,3)?.unwrap_or_default();let id=get32(r,220)?;let explicit=!aa.is_empty();
        if let Some(g)=groups.get_mut(&id){if g.0!=album||g.1!=effective{return Err("Album association groups disagree with track metadata".into())}g.2|=explicit;}
        else{groups.insert(id,(album.clone(),effective.clone(),explicit));}
        info.push(RepairTrack{effective_artist:effective});
        changes+=patch_interns(r,&fields,&mut interns)?;
    }
    // Reuse existing artist records/PIDs by exact name; introduce only
    // missing effective album artists, retire old unreferenced records.
    let mut existing=BTreeMap::new();
    for r in artists{
        let (fields,end)=field_offsets(&r,100)?;
        if end!=r.len()||fields.len()!=1||fields[0].1!=0x190{return Err("Unexpected generated artist record".into())}
        let name=text_kind(&r,&fields,0x190)?.ok_or("Missing artist name")?;
        if existing.insert(name,r).is_some(){return Err("Duplicate artist association".into())}
    }
    let before_artist_count=existing.len();
    let names=info.iter().map(|t|t.effective_artist.clone()).collect::<std::collections::BTreeSet<_>>();
    let mut artist_ids=BTreeMap::<String,u32>::new();let mut new_artists=Vec::new();let mut new_count=0;
    for name in names{
        let mut r=if let Some(r)=existing.remove(&name){r}else{
            max_numeric=max_numeric.checked_add(1).ok_or("Artist ID overflow")?;
            new_count+=1;
            association(b"miih",100,max_numeric,pids.create()?,vec![text(0x190,interns.id(0x190,&name),&name,false)],2)
        };
        let (fields,_)=field_offsets(&r,100)?;changes+=patch_interns(&mut r,&fields,&mut interns)?;
        artist_ids.insert(name,get32(&r,16)?);new_artists.push(r);
    }
    let retired=existing.len();
    let mut artist_refs_changed=0;
    for (r,t) in tracks.iter_mut().zip(&info){
        let expected=artist_ids[&t.effective_artist];
        if get32(r,480)?!=expected{put(r,480,expected);artist_refs_changed+=1;}
    }
    let mut observed=HashSet::new();let mut added_album_fields=0;
    for r in &mut albums{
        let id=get32(r,16)?;
        if !observed.insert(id){return Err("Duplicate album association ID".into())}
        let (fields,end)=field_offsets(r,88)?;if end!=r.len(){return Err("Unexpected album trailing bytes".into())}
        let group=groups.get(&id).ok_or("Unreferenced album")?;
        if text_kind(r,&fields,0x12c)?.as_deref()!=Some(group.0.as_str())||text_kind(r,&fields,0x12d)?.as_deref()!=Some(group.1.as_str()){
            return Err("Album record text disagrees".into())
        }
        changes+=patch_interns(r,&fields,&mut interns)?;
        if group.2&&!fields.iter().any(|(_,k)|*k==0x12e){
            let n=get32(r,12)?;r.extend(text(0x12e,interns.id(0x12e,&group.1),&group.1,false));
            let len=r.len() as u32;put(r,8,len);put(r,12,n+1);added_album_fields+=1;
        }
    }
    if observed.len()!=groups.len(){return Err("Unresolved album reference".into())}
    let corrected_artists=new_artists.len();
    sections.insert(9,join_records(album_master,albums));sections.insert(11,join_records(artist_master,new_artists));
    sections.insert(1,join_records(track_master,tracks));
    let total=sections.values().try_fold(0usize,|n,s|n.checked_add(96+s.len()).ok_or("Section size overflow"))?;
    let inner_header=sections.get_mut(&16).ok_or("Missing inner header")?;
    if inner_header.len()!=144||inner_header.get(..4)!=Some(b"mfdh"){return Err("Unexpected inner header layout".into())}
    put(inner_header,8,(total+144).try_into().map_err(|_|"Total size overflow")?);
    put(inner_header,84,corrected_artists as u32);header[84..88].copy_from_slice(&(corrected_artists as u32).to_be_bytes());
    let mut out=Vec::with_capacity(total);
    for kind in order{out.extend(section(kind,&sections[&kind]))}
    let corrected=itl_rs::wrap_1210_candidate_experimental(header,&out).map_err(|e|e.to_string())?;
    Ok((corrected,json!({"library_pid":format!("{libpid:016X}"),"tracks":info.len(),"playlists":lists.len(),"intern_fields_changed":changes,"track_artist_refs_changed":artist_refs_changed,
        "artist_records_before":before_artist_count,"artist_records_after":corrected_artists,"artist_records_new":new_count,"artist_records_retired":retired,"album_artist_fields_added":added_album_fields})))
}

/// Write a corrected NEW candidate, preserving input and projection exactly.
pub fn repair_own_candidate_copy(source:&Path,dest:&Path)->Result<Value,String>{
    use sha2::{Sha256,Digest};
    if fs::symlink_metadata(dest).is_ok(){return Err("New repair path already exists".into())}
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(source).map_err(|e|e.to_string())?;
    let md=f.metadata().map_err(|e|e.to_string())?;if !md.is_file()||md.len()>128*1024*1024{return Err("Invalid repair source".into())}
    let mut raw=Vec::new();f.take(128*1024*1024+1).read_to_end(&mut raw).map_err(|e|e.to_string())?;
    if raw.len() as u64!=md.len(){return Err("Repair source changed".into())}
    let before=crate::itl::import_experimental(source)?;
    if before["Tracks"].as_object().is_some_and(|rows|rows.values().any(|r|crate::media_categories::category(r).0=="audiobooks")){
        return Err("Association repair for mixed audiobook libraries is not yet verified".into())
    }
    let (corrected,mut report)=repair_own_candidate_bytes(&raw)?;
    let mut ids=Pids::new()?;let stage=dest.with_file_name(format!(".wapititune-repair-{:016x}.itl",ids.create()?));
    let result=(||{
        let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&stage).map_err(|e|e.to_string())?;
        f.write_all(&corrected).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
        let after=crate::itl::import_experimental(&stage)?;
        for key in ["Library Persistent ID","Application Version","Tracks","Playlists"]{
            if before[key]!=after[key]{return Err(format!("Repair projected {key} changed; no output"))}
        }
        if fs::read(source).map_err(|e|e.to_string())?!=raw{return Err("Original changed during repair; no output".into())}
        fs::hard_link(&stage,dest).map_err(|e|e.to_string())?;
        report["source_sha256"]=json!(format!("{:x}",Sha256::digest(&raw)));report["candidate_sha256"]=json!(format!("{:x}",Sha256::digest(&corrected)));
        report["all_projected_tracks_playlists_unchanged"]=json!(true);Ok(report)
    })();
    let _=fs::remove_file(&stage);result
}

#[cfg(test)]
mod shared_table_tests {
    use super::*;
    #[test]
    fn album_artist_composer_share_native_interns(){
        let mut i=Interns::default();
        assert_eq!(i.id(4,"Z"),i.id(0x190,"Z"));
        assert_eq!(i.id(0x12d,"Various"),i.id(0x1b,"Various"));
        assert_eq!(i.id(0x12e,"Various"),i.id(0xc,"Various"));
        assert_ne!(i.id(4,"Z"),i.id(0x1b,"Various"));
        assert_eq!(i.id(3,"Album"),i.id(0x12c,"Album"));
    }
}

// ── Explicitly adopted independent test copies: transactional native edits ──
// Unknown sections and unmodified record bytes are preserved. No historical
// library, even one with a recognized version, is writable without a marker
// issued for a NEW independent copy by this module.
/// Strictly version-gated, one-rule frozen music snapshots. No live rules,
/// unknown operators or generic Apple rule bytes are accepted from callers.
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="field",rename_all="snake_case",deny_unknown_fields)]
pub enum StaticSmartRule { GenreIs{value:String}, YearGreaterThan{value:u16} }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="op",rename_all="snake_case")]
pub enum NativeEdit {
    CreatePlaylist {name:String, members:Vec<u32>},
    CreateStaticSmartPlaylist {name:String,rule:StaticSmartRule,accept_frozen:bool},
    CreatePlaylistFolder {name:String,parent:Option<String>},
    MovePlaylist {pid:String,expected_parent:Option<String>,parent:Option<String>},
    RenamePlaylist {pid:String,name:String},
    ReplacePlaylistMembers {pid:String, expected:Vec<u32>, members:Vec<u32>},
    DeletePlaylist {pid:String},
    ReorderOccurrences {pid:String, expected:Vec<u32>, positions:Vec<usize>},
    TrackMetadata {ids:Vec<u32>, patch:Value},
    AppendTracks {tracks:Vec<TrackSpec>},
}
struct NativeGraph {
    header:[u8;144],
    sections:Vec<(u32,Vec<u8>,Vec<u8>)>,
    track_master:Vec<u8>, tracks:Vec<Vec<u8>>,
    playlist_master:Vec<u8>, lists:Vec<Vec<u8>>,
    next:u32,pids:Pids,
}
fn regular_bytes(path:&Path)->Result<Vec<u8>,String>{
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(|e|e.to_string())?;
    let md=f.metadata().map_err(|e|e.to_string())?;
    if !md.is_file()||md.len()>128*1024*1024{return Err("Invalid ITL file".into())}
    let mut raw=Vec::new();f.take(128*1024*1024+1).read_to_end(&mut raw).map_err(|e|e.to_string())?;
    if raw.len() as u64!=md.len(){return Err("ITL changed while reading".into())}Ok(raw)
}
fn native_sha(raw:&[u8])->String{use sha2::{Sha256,Digest};format!("{:x}",Sha256::digest(raw))}
fn write_exclusive(path:&Path,raw:&[u8])->Result<(),String>{
    let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).map_err(|e|e.to_string())?;
    f.write_all(raw).and_then(|_|f.sync_all()).map_err(|e|e.to_string())
}
// First-fill artifacts can be withdrawn only if they are the exact files
// created by this transaction, never inferred from a generated filename.
#[derive(Clone)]
struct NativeArtifact{path:std::path::PathBuf,id:(u64,u64),sha:String}
impl NativeArtifact{
    fn capture(path:&Path,raw:&[u8])->Result<Self,String>{
        use std::os::unix::fs::MetadataExt;
        let m=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
        if !m.is_file()||m.file_type().is_symlink()||regular_bytes(path)?!=raw{return Err("Native artifact changed during creation".into())}
        Ok(Self{path:path.to_owned(),id:(m.dev(),m.ino()),sha:native_sha(raw)})
    }
    fn at(&self,path:&Path)->bool{
        use std::os::unix::fs::MetadataExt;
        fs::symlink_metadata(path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==self.id)
            &&regular_bytes(path).is_ok_and(|b|native_sha(&b)==self.sha)
    }
    fn withdraw(&self){if self.at(&self.path){let _=fs::remove_file(&self.path);}}
}
fn write_tracked(path:&Path,raw:&[u8])->Result<NativeArtifact,String>{
    use std::os::unix::fs::MetadataExt;
    let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).map_err(|e|e.to_string())?;
    let m=f.metadata().map_err(|e|e.to_string())?;
    f.write_all(raw).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
    let artifact=NativeArtifact{path:path.to_owned(),id:(m.dev(),m.ino()),sha:native_sha(raw)};
    if !artifact.at(path){return Err("Native artifact changed during creation".into())}
    Ok(artifact)
}
fn absent_native_path(path:&Path)->bool{fs::symlink_metadata(path).is_err_and(|e|e.kind()==std::io::ErrorKind::NotFound)}
fn edit_marker(path:&Path)->Result<std::path::PathBuf,String>{
    let name=path.file_name().ok_or("Missing library filename")?.to_str().ok_or("Non UTF-8 library name")?;
    Ok(path.with_file_name(format!(".{name}.wapititune-edit-owner.json")))
}
fn marker_data(raw:&[u8],projection:&Value)->Value{
    json!({"schema":1,"sha256":native_sha(raw),"library_persistent_id":projection["Library Persistent ID"],"format":"independent-1210-test-copy"})
}
const MAX_COPY_LEDGER_BYTES:u64=16*1024*1024;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct NativeCopyProof{original_uri:String,copy_uri:String,sha256:String,size:u64,track_pid:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct NativeCopyLedger{schema:u32,library_pid:String,entries:Vec<NativeCopyProof>}
struct NativeMarkerState{marker:Value,digest:Option<String>,ledger:Option<NativeCopyLedger>}
fn valid_digest(v:&str)->bool{v.len()==64&&v.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn valid_pid(v:&str)->bool{v.len()==16&&v.bytes().all(|b|b.is_ascii_hexdigit())}
fn marker_for_digest(mut marker:Value,digest:Option<&str>)->Value{
    if let Some(digest)=digest{marker["schema"]=json!(2);marker["managed_copy_ledger_sha256"]=json!(digest)}marker
}
fn native_copy_path(path:&Path,digest:&str)->Result<std::path::PathBuf,String>{
    if !valid_digest(digest){return Err("Invalid native copy provenance digest".into())}
    let name=path.file_name().and_then(|p|p.to_str()).ok_or("Missing UTF-8 library filename")?;
    Ok(path.with_file_name(format!(".{name}.wapititune-copy-{digest}.json")))
}
fn checked_local_copy_uri(uri:&str)->Result<std::path::PathBuf,String>{
    if uri.len()>16_384||uri.contains(['\0','\r','\n']){return Err("Invalid copy provenance URI".into())}
    let p=crate::catalog::decode_local_file_uri(uri)?;
    if !p.is_absolute()||p.components().any(|c|matches!(c,std::path::Component::ParentDir|std::path::Component::CurDir)){return Err("Invalid absolute copy reference".into())}Ok(p)
}
impl NativeCopyLedger{
    fn validate(&self,projection:&Value)->Result<(),String>{
        if self.schema!=1||!valid_pid(&self.library_pid)||projection["Library Persistent ID"]!=self.library_pid||self.entries.is_empty()||self.entries.len()>MAX_TRACKS{return Err("Invalid managed copy provenance library identity/size".into())}
        let tracks=projection["Tracks"].as_object().ok_or("No projected tracks for copy provenance")?;
        let mut by_pid=HashMap::new();let mut reserved=HashSet::new();
        for t in tracks.values(){
            let pid=t["Persistent ID"].as_str().ok_or("Missing track PID")?;
            if by_pid.insert(pid,t).is_some(){return Err("Duplicate native track PID".into())}
            let location=t["Location"].as_str().ok_or("Missing native location")?;
            let p=checked_local_copy_uri(location)?;
            if crate::folder::native_batch_path(&p,&self.library_pid).is_some(){reserved.insert(pid);}
        }
        let(mut origins,mut copies,mut hashes,mut pids)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());
        for e in &self.entries{
            let source=checked_local_copy_uri(&e.original_uri)?;let copy=checked_local_copy_uri(&e.copy_uri)?;
            if source==copy||e.size==0||!valid_digest(&e.sha256)||!valid_pid(&e.track_pid)||!origins.insert(source)||!copies.insert(copy.clone())||!hashes.insert(&e.sha256)||!pids.insert(e.track_pid.as_str())||crate::folder::native_batch_path(&copy,&self.library_pid).is_none(){return Err("Invalid/duplicate managed copy provenance entry".into())}
            let track=by_pid.get(e.track_pid.as_str()).ok_or("Managed copy track no longer belongs to this ITL")?;
            if !same_reference(&track["Location"],&e.copy_uri)||track["Size"].as_u64()!=Some(e.size){return Err("Managed copy provenance no longer matches native track".into())}
        }
        if reserved!=pids{return Err("Unproven native managed paths; provenance review required".into())}
        Ok(())
    }
}
fn read_copy_ledger(path:&Path,digest:&str)->Result<NativeCopyLedger,String>{
    use std::os::unix::fs::MetadataExt;
    let file=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(native_copy_path(path,digest)?).map_err(|_|"Managed copy provenance file missing or inaccessible")?;
    let md=file.metadata().map_err(|e|e.to_string())?;
    if !md.is_file()||md.uid()!=unsafe{libc::geteuid()}||md.mode()&0o077!=0||md.len()>MAX_COPY_LEDGER_BYTES{return Err("Managed copy provenance must be private, bounded and regular".into())}
    let mut bytes=Vec::new();file.take(MAX_COPY_LEDGER_BYTES+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len() as u64!=md.len()||native_sha(&bytes)!=digest{return Err("Managed copy provenance hash changed".into())}
    serde_json::from_slice(&bytes).map_err(|_|"Invalid managed copy provenance JSON".into())
}
fn store_copy_ledger(path:&Path,ledger:&NativeCopyLedger)->Result<String,String>{store_copy_ledger_tracked(path,ledger).map(|v|v.0)}
fn store_copy_ledger_tracked(path:&Path,ledger:&NativeCopyLedger)->Result<(String,Option<NativeArtifact>),String>{
    let bytes=serde_json::to_vec(ledger).map_err(|e|e.to_string())?;
    if bytes.len() as u64>MAX_COPY_LEDGER_BYTES{return Err("Managed copy provenance size limit".into())}
    let digest=native_sha(&bytes);let target=native_copy_path(path,&digest)?;
    if fs::symlink_metadata(&target).is_ok(){if read_copy_ledger(path,&digest)?!=*ledger{return Err("Managed copy provenance conflict".into())}return Ok((digest,None))}
    // Immutable, content-addressed publication. Never replace an existing
    // sidecar. An abandoned sidecar alone is harmless and not authority.
    let stage=path.with_file_name(format!(".wapititune-copy-stage-{:016x}.json",Pids::new()?.create()?));
    let stage_record=write_tracked(&stage,&bytes)?;
    let linked=fs::hard_link(&stage,&target);
    let own=if linked.is_ok()&&stage_record.at(&target){Some(NativeArtifact{path:target.clone(),..stage_record.clone()})}else{None};
    stage_record.withdraw();
    if linked.is_err()&&fs::symlink_metadata(&target).is_err(){return Err("Failed to publish copy provenance".into())}
    if read_copy_ledger(path,&digest)?!=*ledger{return Err("Published copy provenance differs".into())}
    fs::File::open(path.parent().ok_or("Missing library directory")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;Ok((digest,own))
}
fn read_native_marker(path:&Path)->Result<Value,String>{
    let mark=edit_marker(path)?;
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(mark).map_err(|_|"Not an explicitly created Wapititune editing copy")?;
    if !f.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Invalid ownership marker".into())}
    let mut s=String::new();f.take(4097).read_to_string(&mut s).map_err(|e|e.to_string())?;
    if s.len()>4096{return Err("Invalid marker size".into())}
    serde_json::from_str(&s).map_err(|_|"Invalid ownership marker".into())
}
fn has_reserved_native_paths(projection:&Value)->Result<bool,String>{
    let library=projection["Library Persistent ID"].as_str().ok_or("Missing library identity")?;
    for row in projection["Tracks"].as_object().ok_or("Missing projected tracks")?.values(){
        if let Some(loc)=row["Location"].as_str(){if let Ok(path)=checked_local_copy_uri(loc){if crate::folder::native_batch_path(&path,library).is_some(){return Ok(true)}}}
    }Ok(false)
}
fn marker_state(path:&Path,raw:&[u8],projection:&Value)->Result<NativeMarkerState,String>{
    if !absent_native_path(&marker(path)){return Err("Empty and edit markers coexist or empty marker inaccessible; native ownership needs recovery".into())}
    let marker=read_native_marker(path)?;
    let digest=match marker["schema"].as_u64(){Some(1)=>None,Some(2)=>Some(marker["managed_copy_ledger_sha256"].as_str().filter(|v|valid_digest(v)).ok_or("Invalid managed marker digest")?.to_owned()),_=>return Err("Unsupported native ownership marker".into())};
    if marker!=marker_for_digest(marker_data(raw,projection),digest.as_deref()){return Err("ITL or ownership marker changed externally; reopen read-only".into())}
    let ledger=if let Some(d)=digest.as_deref(){let ledger=read_copy_ledger(path,d)?;ledger.validate(projection)?;Some(ledger)}else{if has_reserved_native_paths(projection)?{return Err("Managed ITL references without provenance; reopen read-only".into())}None};
    Ok(NativeMarkerState{marker,digest,ledger})
}
fn validate_marker(path:&Path,raw:&[u8],projection:&Value)->Result<(),String>{marker_state(path,raw,projection).map(|_|())}
/// UI hint only, not authorization: schema2 also checks the bounded ledger
/// content hash but leaves full projection validation to the real edit lock.
pub fn is_native_editable_revision(path:&Path,sha:&str,library_pid:&str)->bool{
    if sha.len()!=64||!valid_pid(library_pid)||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return false}
    if !absent_native_path(&marker(path)){return false}
    let Ok(marker)=read_native_marker(path)else{return false};
    let expected=json!({"schema":1,"sha256":sha,"library_persistent_id":library_pid,"format":"independent-1210-test-copy"});
    match marker["schema"].as_u64(){Some(1)=>marker==expected,Some(2)=>{let Some(digest)=marker["managed_copy_ledger_sha256"].as_str().filter(|v|valid_digest(v))else{return false};marker==marker_for_digest(expected,Some(digest))&&read_copy_ledger(path,digest).is_ok_and(|v|v.schema==1&&v.library_pid==library_pid&&v.entries.len()<=MAX_TRACKS&&!v.entries.is_empty())},_=>false}
}
fn playlist_parts(r:&[u8])->Result<(Vec<(usize,u32)>,usize,Vec<Vec<u8>>),String>{
    let (fields,start)=field_offsets(r,3500)?;let count=get32(r,16)? as usize;
    if count>250_000||start.checked_add(count*84)!=Some(r.len()){return Err("Unexpected occurrence layout".into())}
    let mut entries=Vec::with_capacity(count);
    for chunk in r[start..].chunks_exact(84){
        if chunk.get(..4)!=Some(b"mtph")||get32(chunk,4)?!=84||get32(chunk,8)?!=84{return Err("Unknown occurrence".into())}
        entries.push(chunk.to_vec());
    }Ok((fields,start,entries))
}
fn check_ordinary(r:&[u8])->Result<(),String>{
    let (fields,_,_)=playlist_parts(r)?;
    if get32(r,20)?!=0||get32(r,24)?!=0x10001||get32(r,568)?!=0||
       fields.iter().map(|(_,k)|*k).collect::<Vec<_>>()!=[0x64,0x6c]||get32(r,12)?!=2{
        return Err("Not a supported ordinary independent playlist".into())
    }Ok(())
}
// Layout observed from genuine 12.10.11.2 empty, ordinary-child and
// nested-folder records. This is only the folder relation, not a general
// smart-playlist rules writer. View-column descriptors are not constructed.
const FOLDER_MAX_DEPTH:usize=32;
const FOLDER_MAX_AGGREGATE:usize=250_000;
fn folder_info()->Vec<u8>{
    let mut v=vec![0;112];v[..4].copy_from_slice(&[1,1,0,3]);
    v[4..8].copy_from_slice(&2u32.to_be_bytes());
    v[8..12].copy_from_slice(&25u32.to_be_bytes());
    v[16..20].copy_from_slice(&7u32.to_be_bytes());v
}
fn folder_criteria(children:&[u64])->Result<Vec<u8>,String>{
    if children.len()>2000||children.iter().any(|p|*p==0)||children.iter().collect::<HashSet<_>>().len()!=children.len(){return Err("Invalid folder child identities".into())}
    let mut v=vec![0;136+124*children.len()];
    v[..4].copy_from_slice(b"SLst");v[4..8].copy_from_slice(&0x0001_0001u32.to_be_bytes());
    v[8..12].copy_from_slice(&(children.len() as u32).to_be_bytes());v[12..16].copy_from_slice(&1u32.to_be_bytes());
    for (pid,r) in children.iter().zip(v[136..].chunks_exact_mut(124)){
        r[0..4].copy_from_slice(&0x28u32.to_be_bytes());r[4..8].copy_from_slice(&1u32.to_be_bytes());
        r[52..56].copy_from_slice(&68u32.to_be_bytes());r[56..64].copy_from_slice(&pid.to_be_bytes());
        r[76..80].copy_from_slice(&1u32.to_be_bytes());r[80..88].copy_from_slice(&pid.to_be_bytes());
        r[100..104].copy_from_slice(&1u32.to_be_bytes());
    }Ok(v)
}
fn folder_field<'a>(r:&'a[u8],fields:&[(usize,u32)],kind:u32)->Result<&'a[u8],String>{
    let (at,_)=fields.iter().find(|(_,k)|*k==kind).ok_or("Missing folder field")?;
    let n=get32(r,*at+8)? as usize;
    r.get(at+24..at+n).ok_or("Truncated folder field".into())
}
fn folder_children(r:&[u8])->Result<Vec<u64>,String>{
    let (fields,_,_)=playlist_parts(r)?;
    if r.get(522)!=Some(&1)||r.get(465)!=Some(&0)||get32(r,20)?!=0||get32(r,24)?!=0x10007||get32(r,568)?!=0||get32(r,3188)?!=0x100||
        fields.iter().map(|(_,k)|*k).collect::<Vec<_>>()!=[0x64,0x66,0x65,0x6c]{
        return Err("Not a supported independent 12.10 folder".into())
    }
    if folder_field(r,&fields,0x66)?!=folder_info()||folder_field(r,&fields,0x6c)?!=[0u8;196]{return Err("Unexpected folder descriptor".into())}
    let v=folder_field(r,&fields,0x65)?;
    if v.len()<136||(v.len()-136)%124!=0||(v.len()-136)/124>2000{return Err("Invalid folder criteria length".into())}
    let ids=v[136..].chunks_exact(124).map(|r|u64::from_be_bytes(r[56..64].try_into().unwrap())).collect::<Vec<_>>();
    if folder_criteria(&ids)?!=v{return Err("Unexpected folder criteria, native editing refused".into())}
    Ok(ids)
}
fn is_owned_folder(r:&[u8])->bool{r.get(522)==Some(&1)}
fn folder_record(pid:u64,numeric:u32,name:&str,parent:u64,date:u32)->Result<Vec<u8>,String>{
    let mut r=playlist(pid,numeric,name,0x10007,0,4,date,vec![],false);r.truncate(3500);
    r[522]=1;put64(&mut r,528,parent);put(&mut r,3188,0x100);put(&mut r,12,4);
    for field in [text(0x64,4,name,false),opaque(0x66,0,&folder_info()),opaque(0x65,0,&folder_criteria(&[])?),opaque(0x6c,0,&[0;196])]{r.extend(field)}
    let n=r.len() as u32;put(&mut r,8,n);Ok(r)
}
// Only the independently observed 12.10.11.2 single visible static rule
// representation. The hidden Match music group is an exact observed scope;
// its use is restricted to the constructor's independently known audio graph.
fn smart_group(rules:&[Vec<u8>],any:bool)->Vec<u8>{
    let mut b=vec![0;136];b[..4].copy_from_slice(b"SLst");b[4..8].copy_from_slice(&0x0001_0001u32.to_be_bytes());
    b[8..12].copy_from_slice(&(rules.len() as u32).to_be_bytes());b[12..16].copy_from_slice(&(any as u32).to_be_bytes());
    for r in rules{b.extend(r)}b
}
fn smart_nested(payload:&[u8])->Vec<u8>{let mut b=vec![0;56];b[4..8].copy_from_slice(&1u32.to_be_bytes());b[8..12].copy_from_slice(&0x0100_0000u32.to_be_bytes());b[52..56].copy_from_slice(&(payload.len() as u32).to_be_bytes());b.extend(payload);b}
fn smart_number(field:u32,action:u32,value:u64)->Vec<u8>{
    let mut r=vec![0;124];r[..4].copy_from_slice(&field.to_be_bytes());r[4..8].copy_from_slice(&action.to_be_bytes());r[52..56].copy_from_slice(&68u32.to_be_bytes());
    r[56..64].copy_from_slice(&value.to_be_bytes());r[76..80].copy_from_slice(&1u32.to_be_bytes());r[80..88].copy_from_slice(&value.to_be_bytes());r[100..104].copy_from_slice(&1u32.to_be_bytes());r
}
fn static_smart_info()->Vec<u8>{let mut v=folder_info();v[0]=0;v}
fn static_smart_criteria(rule:&StaticSmartRule)->Result<Vec<u8>,String>{
    let visible=match rule{
        StaticSmartRule::GenreIs{value}=>{
            if value.is_empty()||value.len()>128||value.trim()!=value||!value.bytes().all(|c|c.is_ascii_graphic()||c==b' '){return Err("Native static genre rule requires a bounded plain ASCII value".into())}
            let bytes=value.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<_>>();let mut r=vec![0;56];
            r[..4].copy_from_slice(&8u32.to_be_bytes());r[4..8].copy_from_slice(&0x0100_0001u32.to_be_bytes());r[52..56].copy_from_slice(&(bytes.len() as u32).to_be_bytes());r.extend(bytes);r
        }
        StaticSmartRule::YearGreaterThan{value}=>{
            if *value==0||*value>9999{return Err("Invalid static year threshold".into())}
            smart_number(7,0x10,u64::from(*value))
        }
    };
    let hidden=smart_group(&[smart_number(0x3c,1,1),smart_number(0x3c,1,0x20)],true);
    Ok(smart_group(&[smart_nested(&hidden),smart_nested(&smart_group(&[visible],false))],false))
}
fn parse_static_smart_criteria(v:&[u8])->Result<StaticSmartRule,String>{
    if v.len()<824||v.len()>1080{return Err("Unknown static smart criterion length".into())}
    let r=&v[768..];let be=|at:usize|u32::from_be_bytes(r[at..at+4].try_into().unwrap());
    let rule=match (be(0),be(4)){
        (8,0x0100_0001)=>{
            let n=be(52) as usize;if n==0||n>256||n%2!=0||r.len()!=56+n{return Err("Unknown static genre rule".into())}
            let code=r[56..].chunks_exact(2).map(|c|u16::from_be_bytes(c.try_into().unwrap())).collect::<Vec<_>>();
            let value=String::from_utf16(&code).map_err(|_|"Invalid static genre rule")?;StaticSmartRule::GenreIs{value}
        }
        (7,0x10)=>{
            if r.len()!=124{return Err("Unknown static year rule".into())}
            let value=u16::try_from(u64::from_be_bytes(r[56..64].try_into().unwrap())).map_err(|_|"Invalid static year threshold")?;StaticSmartRule::YearGreaterThan{value}
        }
        _=>return Err("Unknown smart criterion; refusing editable graph".into())
    };
    if static_smart_criteria(&rule)?!=v{return Err("Unrecognized static smart rule representation".into())}Ok(rule)
}
fn check_static_smart(r:&[u8])->Result<(),String>{
    let (fields,_,entries)=playlist_parts(r)?;
    if r.get(465)!=Some(&0)||r.get(522)!=Some(&0)||get32(r,20)?!=0||get32(r,24)?!=0x10001||get64(r,528)?!=0||get32(r,568)?!=0||get32(r,3188)?!=0x100||
        fields.iter().map(|(_,k)|*k).collect::<Vec<_>>()!=[0x64,0x66,0x65,0x6c]{return Err("Unsupported static smart playlist layout".into())}
    if folder_field(r,&fields,0x66)?!=static_smart_info()||folder_field(r,&fields,0x6c)?!=[0u8;196]{return Err("Live or unknown smart playlist protected".into())}
    parse_static_smart_criteria(folder_field(r,&fields,0x65)?)?;
    let mut ids=HashSet::new();for e in entries{if !ids.insert(get32(&e,24)?){return Err("Duplicate static smart occurrence".into())}}
    Ok(())
}
fn static_smart_record(pid:u64,numeric:u32,name:&str,rule:&StaticSmartRule,date:u32,items:Vec<Vec<u8>>)->Result<Vec<u8>,String>{
    let mut r=playlist(pid,numeric,name,0x10001,0,4,date,vec![],false);r.truncate(3500);put(&mut r,3188,0x100);put(&mut r,12,4);put(&mut r,16,items.len() as u32);
    for field in [text(0x64,4,name,false),opaque(0x66,0,&static_smart_info()),opaque(0x65,0,&static_smart_criteria(rule)?),opaque(0x6c,0,&[0;196])]{r.extend(field)}
    for item in items{r.extend(item)}let n=r.len() as u32;put(&mut r,8,n);Ok(r)
}
#[cfg(test)]
mod static_smart_descriptor_tests{
    use super::*;
    #[test]
    fn exact_independent_static_oracle_hashes_and_refusal(){
        let genre=static_smart_criteria(&StaticSmartRule::GenreIs{value:"Jazz".into()}).unwrap();
        let year=static_smart_criteria(&StaticSmartRule::YearGreaterThan{value:1990}).unwrap();
        assert_eq!(native_sha(&static_smart_info()),"a8461c1612ba501d969a6f920d867d843e7bf520f3511fc9d5362310e82125dd");
        assert_eq!(native_sha(&genre),"d32b59a9ac8a12b28be9dd51e23c2d989d4a2ff76dbbddaf07428d1b53ee4d35");
        assert_eq!(native_sha(&year),"7186e790aaea21379734622ab1589318db1efb88121dc644d64d0234fba1c0ad");
        assert!(matches!(parse_static_smart_criteria(&genre),Ok(StaticSmartRule::GenreIs{value}) if value=="Jazz"));
        assert!(matches!(parse_static_smart_criteria(&year),Ok(StaticSmartRule::YearGreaterThan{value:1990})));
        let mut changed=genre;changed[200]^=1;assert!(parse_static_smart_criteria(&changed).is_err());
        let mut changed=year;changed[772]=1;assert!(parse_static_smart_criteria(&changed).is_err());
    }
}
fn folder_member_ids(r:&[u8])->Result<Vec<u32>,String>{
    let (_,_,rows)=playlist_parts(r)?;rows.iter().map(|e|get32(e,24)).collect()
}
fn pid_arg(pid:&str)->Result<u64,String>{
    if pid.len()!=16{return Err("Invalid playlist PID".into())}
    let p=u64::from_str_radix(pid,16).map_err(|_|"Invalid playlist PID")?;
    if p==0{return Err("Invalid playlist PID".into())}Ok(p)
}
struct FolderLayout{
    indices:BTreeMap<u64,usize>,
    children:BTreeMap<u64,Vec<u64>>,
    deepest_first:Vec<u64>,
}
/// Exact AAC-LC audiobook record category, not a suffix guess.
fn native_book_record(t:&[u8])->Result<bool,String>{
    let tag=get32(t,80)?;let mask=get32(t,628)?;let marker=t.get(140..144).ok_or("Invalid track format")?;
    if tag!=0x20033&&mask!=8&&marker!=b" B4M"{return Ok(false)}
    let rate=f32::from_bits(get32(t,152)?);let ch=get32(t,520)?;
    let timing=crate::aac_book::Timing{
        sample_rate:rate as u32,channels:(ch>>16) as u8,samples:get32(t,244)?,priming:get32(t,240)?,
        padding:get32(t,256)?,bitrate:u16::from_le_bytes(t.get(56..58).ok_or("Missing bitrate")?.try_into().unwrap()),duration:get32(t,40)?,
    };
    let (fields,_)=field_offsets(t,756)?;
    if t.len()<756||tag!=0x20033||mask!=8||marker!=b" B4M"||!timing.valid()||
       rate!=timing.sample_rate as f32||ch!=(timing.channels as u32)<<16||
       get32(t,20)?!=1||get32(t,24)?!=0||get32(t,144)?!=0xffff0000||
       get32(t,200)?!=0x01000100||get32(t,232)?!=1||get32(t,260)?!=1||get32(t,296)?!=0x100||
       get32(t,476)?!=0x100||get32(t,736)?!=0||get32(t,36)?!=get32(t,324)?||
       get32(t,104)?!=0||text_kind(t,&fields,6)?.as_deref()!=Some("AAC audio file")||
       text_kind(t,&fields,2)?.is_none_or(|s|s.trim().is_empty())||
       text_kind(t,&fields,4)?.is_none_or(|s|s.trim().is_empty())||
       text_kind(t,&fields,3)?.is_none_or(|s|s.trim().is_empty())||
       text_kind(t,&fields,0x1b)?.is_some()||text_kind(t,&fields,0xc)?.is_some()||
       text_kind(t,&fields,0xd)?.is_none_or(|s|!Path::new(&s).extension().is_some_and(|x|x.eq_ignore_ascii_case("m4b"))){
        return Err("Unverified native audiobook record; no edit".into())
    }
    Ok(true)
}
fn native_music_record(t:&[u8])->Result<(),String>{
    let (fields,_)=field_offsets(t,756)?;let kind=text_kind(t,&fields,6)?.ok_or("Unknown music track kind")?;let tag=get32(t,80)?;
    let formats=["mp3","aac","m4a","alac","flac","wav","ogg","opus","aiff"].into_iter().filter_map(format);
    if get32(t,20)?!=1||get32(t,628)?!=1||!formats.into_iter().any(|f|f.tag==tag&&t.get(140..144)==Some(f.code.as_slice())&&kind==f.kind)||
        text_kind(t,&fields,0xd)?.is_some_and(|s|Path::new(&s).extension().is_some_and(|x|x.eq_ignore_ascii_case("m4b"))){
        return Err("Unverified music record (including legacy mislabeled M4B); native append refused".into())
    }
    Ok(())
}
fn expected_native_system_ids(tracks:&[Vec<u8>],mixed:bool)->Result<Vec<Vec<u32>>,String>{
    let mut ids=vec![Vec::new();SYSTEM.len()];
    for t in tracks{
        let book=if mixed{native_book_record(t)?}else{false};
        if mixed&&!book{native_music_record(t)?;}
        let id=get32(t,16)?;ids[0].push(id);
        if book{ids[12].push(id)}else{ids[1].push(id);ids[2].push(id)}
    }
    Ok(ids)
}
impl NativeGraph{
    fn folder_layout(&self)->Result<FolderLayout,String>{
        let mut indices=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();
        for (i,r) in self.lists.iter().enumerate().skip(SYSTEM.len()){
            let pid=get64(r,440)?;
            if pid==0||indices.insert(pid,i).is_some(){return Err("Duplicate playlist PID in hierarchy".into())}
            if is_owned_folder(r){children.insert(pid,Vec::new());}
        }
        let mut depths=BTreeMap::<u64,usize>::new();
        for (&pid,&i) in &indices{
            let immediate=get64(&self.lists[i],528)?;
            if immediate!=0{children.get_mut(&immediate).ok_or("Playlist parent must be an existing owned folder")?.push(pid);}
            let mut ancestor=immediate;let mut seen=HashSet::from([pid]);let mut depth=0usize;
            while ancestor!=0{
                if !seen.insert(ancestor){return Err("Playlist folder cycle refused".into())}
                depth+=1;if depth>FOLDER_MAX_DEPTH{return Err("Folder hierarchy depth limit exceeded".into())}
                let a=*indices.get(&ancestor).ok_or("Unknown playlist parent")?;
                if !is_owned_folder(&self.lists[a]){return Err("Playlist parent is not a folder".into())}
                ancestor=get64(&self.lists[a],528)?;
            }
            if is_owned_folder(&self.lists[i]){depths.insert(pid,depth);}
        }
        // File order, not numeric PID order, is the append order for a newly
        // added child after the previous exact criteria order.
        for list in children.values_mut(){list.sort_by_key(|pid|indices[pid]);}
        let mut deepest_first=depths.keys().copied().collect::<Vec<_>>();
        deepest_first.sort_by_key(|pid|(std::cmp::Reverse(depths[pid]),indices[pid]));
        Ok(FolderLayout{indices,children,deepest_first})
    }
    fn validate_folder_layout(&self)->Result<(),String>{
        let l=self.folder_layout()?;let mut aggregate=0usize;
        for &pid in &l.deepest_first{
            let r=&self.lists[l.indices[&pid]];let children=folder_children(r)?;
            if children.iter().copied().collect::<HashSet<_>>()!=l.children[&pid].iter().copied().collect::<HashSet<_>>(){return Err("Folder criteria does not match parent hierarchy".into())}
            let actual=folder_member_ids(r)?;aggregate=aggregate.checked_add(actual.len()).ok_or("Folder aggregate overflow")?;
            if aggregate>FOLDER_MAX_AGGREGATE||actual.iter().collect::<HashSet<_>>().len()!=actual.len(){return Err("Folder aggregate limit or duplicate membership".into())}
            let mut union=HashSet::new();
            for child in children{union.extend(folder_member_ids(&self.lists[l.indices[&child]])?)}
            if union!=actual.into_iter().collect::<HashSet<_>>(){return Err("Folder aggregate does not equal direct-child union".into())}
        }Ok(())
    }
    // iTunes resolves parent IDs as it reads the list stream. The parent
    // must precede its descendant, or iTunes silently flattens the child.
    fn order_folder_hierarchy(&mut self,expected:&mut Vec<Value>)->Result<(),String>{
        let l=self.folder_layout()?;
        let mut roots=l.indices.iter().filter_map(|(&p,&i)|(get64(&self.lists[i],528).ok()==Some(0)).then_some(p)).collect::<Vec<_>>();
        roots.sort_by_key(|p|l.indices[p]);
        let mut stack=roots.into_iter().rev().collect::<Vec<_>>();
        let mut order=(0..SYSTEM.len()).collect::<Vec<_>>();
        while let Some(p)=stack.pop(){order.push(l.indices[&p]);if let Some(children)=l.children.get(&p){stack.extend(children.iter().rev().copied())}}
        if order.len()!=self.lists.len(){return Err("Folder preorder incomplete".into())}
        if order.iter().copied().eq(0..self.lists.len()){return Ok(())}
        let lists=std::mem::take(&mut self.lists);let projection=std::mem::take(expected);
        let mut lists=lists.into_iter().map(Some).collect::<Vec<_>>();let mut projection=projection.into_iter().map(Some).collect::<Vec<_>>();
        for i in order{self.lists.push(lists[i].take().ok_or("Duplicate folder traversal")?);expected.push(projection[i].take().ok_or("Duplicate folder projection")?);}
        Ok(())
    }
    fn folder_parent(&self,parent:Option<&str>)->Result<u64,String>{
        let Some(p)=parent else{return Ok(0)};
        let i=self.target_node(p)?;if !is_owned_folder(&self.lists[i]){return Err("Destination must be an owned folder".into())}
        get64(&self.lists[i],440)
    }
    /// Preserve existing aggregate occurrence IDs/order whenever a track is
    /// still present; append one occurrence per new unique member. Ordinary
    /// playlist occurrence records are never rebuilt by this operation.
    fn rebuild_folder_layout(&mut self,expected:&mut [Value])->Result<(),String>{
        let layout=self.folder_layout()?;let mut aggregate=0usize;
        for &pid in &layout.deepest_first{
            let i=layout.indices[&pid];let old=self.lists[i].clone();
            let old_children=folder_children(&old)?;
            let direct=&layout.children[&pid];let direct_set=direct.iter().copied().collect::<HashSet<_>>();
            let mut order=old_children.iter().copied().filter(|p|direct_set.contains(p)).collect::<Vec<_>>();
            let mut present=order.iter().copied().collect::<HashSet<_>>();
            for &child in direct{if present.insert(child){order.push(child)}}
            let mut desired=Vec::new();let mut wanted=HashSet::new();
            for &child in &order{
                for id in folder_member_ids(&self.lists[layout.indices[&child]])?{
                    if wanted.insert(id){desired.push(id)}
                }
            }
            aggregate=aggregate.checked_add(desired.len()).ok_or("Folder aggregate overflow")?;
            if aggregate>FOLDER_MAX_AGGREGATE{return Err("Folder aggregate limit exceeded".into())}
            let(fields,_,old_entries)=playlist_parts(&old)?;
            let mut kept=Vec::new();let mut retained=HashSet::new();
            for e in &old_entries{
                let id=get32(e,24)?;
                if wanted.contains(&id)&&retained.insert(id){kept.push(e.clone())}
            }
            for id in desired{if retained.insert(id){kept.push(self.new_occurrence(id)?);}}
            if order!=old_children||kept!=old_entries{
                let at=fields.iter().find(|(_,k)|*k==0x65).ok_or("Missing folder criteria")?.0;
                let n=get32(&old,at+8)? as usize;let (_,start,_)=playlist_parts(&old)?;
                let mut changed=old[..at].to_vec();changed.extend(opaque(0x65,0,&folder_criteria(&order)?));
                changed.extend(&old[at+n..start]);for e in &kept{changed.extend(e);}
                let len=changed.len() as u32;put(&mut changed,8,len);put(&mut changed,16,kept.len() as u32);
                self.lists[i]=changed;
            }
            let entries=kept.iter().map(|e|get32(e,24)).collect::<Result<Vec<_>,_>>()?;
            expected[i]["Smart Criteria"]=json!({"$type":"data","base64":crate::itl::base64(&folder_criteria(&order)?)});
            expected[i]["Smart Info"]=json!({"$type":"data","base64":crate::itl::base64(&folder_info())});
            expected[i]["Playlist Items"]=json!(entries.into_iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>());
        }
        self.validate_folder_layout()
    }
    fn parse(raw:&[u8])->Result<Self,String>{
        let (header,inner)=itl_rs::unwrap_1210_candidate_experimental(raw).map_err(|e|e.to_string())?;
        if header[64..68]!=[2,2,0,1]||header[80..84]!=[0,56,1,0]{return Err("Not an independent Wapititune 12.10.11.2 graph".into())}
        let mut sections=Vec::new();let mut pos=0;
        while pos<inner.len(){
            let h=inner.get(pos..).ok_or("Missing section")?;
            if h.get(..4)!=Some(b"msdh")||get32(h,4)?!=96{return Err("Unsupported section".into())}
            let n=get32(h,8)? as usize;if n<96||pos.checked_add(n).is_none_or(|end|end>inner.len()){return Err("Truncated section".into())}
            sections.push((get32(h,12)?,h[..96].to_vec(),h[96..n].to_vec()));pos+=n;
        }
        if sections.iter().map(|s|s.0).collect::<Vec<_>>()!=[16,12,9,11,1,13,23,2,14,21,4]{return Err("Unexpected independent section ordering".into())}
        let (track_master,tracks)=split_records(&sections[4].2,b"mlth",92,b"mith",756)?;
        let (playlist_master,lists)=split_records(&sections[7].2,b"mlph",92,b"miph",3500)?;
        let (_,albums)=split_records(&sections[2].2,b"mlah",92,b"miah",88)?;
        let (_,artists)=split_records(&sections[3].2,b"mlih",100,b"miih",100)?;
        for (i,(kind,tag,n)) in [(5,b"mlth",92usize),(6,b"stsh",96),(8,b"mlph",92),(9,b"mlsh",44)].into_iter().enumerate(){
            let body=&sections[kind].2;
            if body.len()!=n||body.get(..4)!=Some(tag)||get32(body,8)?!=0{return Err(format!("Unexpected auxiliary section {i}"))}
        }
        if lists.len()<SYSTEM.len(){return Err("Missing system playlists".into())}
        let mut pids=Pids::new()?;let mut next=112u32;
        let libpid=u64::from_be_bytes(header[52..60].try_into().unwrap());
        if libpid==0||!pids.used.insert(libpid){return Err("Invalid library PID".into())}
        let mut seen_tracks=HashSet::new();let mut mixed_books=false;
        for t in &tracks{
            let (fields,end)=field_offsets(t,756)?;
            if end!=t.len(){return Err("Unexpected track trailing data".into())}
            // Restrict editable copies to constructor-authored metadata layout;
            // arbitrary imported records, even same version, remain read-only.
            if fields.iter().any(|(_,k)|!matches!(k,2|4|0x1b|3|5|6|0xc|8|0xd|0xb)){return Err("Unsupported track metadata layout".into())}
            mixed_books|=native_book_record(t)?;
            let id=get32(t,16)?;if id==0||!seen_tracks.insert(id){return Err("Duplicate track ID".into())}
            next=next.max(id).max(get32(t,500)?);
            let pid=get64(t,128)?;if pid==0||!pids.used.insert(pid){return Err("Duplicate track PID".into())}
        }
        // Verify shared namespaces and association references before
        // adoption, so an older graph with conflicting intern IDs cannot
        // accidentally become an editable (but misdisplayed) library.
        let mut id_text=HashMap::<(u32,u32),String>::new();
        let mut text_id=HashMap::<(u32,String),u32>::new();
        let mut verify_interns=|r:&[u8],size:usize|->Result<(),String>{
            let (fields,_)=field_offsets(r,size)?;
            for (at,k) in fields{
                if !matches!(k,3|4|0xc|0x1b|0x12c|0x12d|0x12e|0x190){continue}
                let ns=match k{0x12c=>3,0x190|0x12d|0x12e|0x1b|0xc=>4,_=>k};
                let v=field_text(r,at)?;let id=get32(r,at+16)?;
                if id==0||id_text.get(&(ns,id)).is_some_and(|x|*x!=v)||text_id.get(&(ns,v.clone())).is_some_and(|x|*x!=id){
                    return Err("Inconsistent shared metadata table; repair a new copy before editing".into())
                }
                id_text.insert((ns,id),v.clone());text_id.insert((ns,v),id);
            }Ok(())
        };
        let mut album_map=HashMap::new();let mut artist_map=HashMap::new();
        for a in &albums{
            verify_interns(a,88)?;let(f,_)=field_offsets(a,88)?;
            let album=text_kind(a,&f,0x12c)?.ok_or("Missing album association")?;
            let artist=text_kind(a,&f,0x12d)?.ok_or("Missing album artist association")?;
            if let Some(explicit)=text_kind(a,&f,0x12e)?{if explicit!=artist{return Err("Album artist association mismatch".into())}}
            if album_map.insert(get32(a,16)?,(album,artist)).is_some(){return Err("Duplicate album association ID".into())}
        }
        for a in &artists{
            verify_interns(a,100)?;let(f,_)=field_offsets(a,100)?;
            let artist=text_kind(a,&f,0x190)?.ok_or("Missing artist association")?;
            if artist_map.insert(get32(a,16)?,artist).is_some(){return Err("Duplicate artist association ID".into())}
        }
        let album_flags=if mixed_books{albums.iter().map(|a|Ok((get32(a,16)?,get32(a,40)?))).collect::<Result<HashMap<_,_>,String>>()?}else{HashMap::new()};
        let mut group_categories=HashMap::<String,bool>::new();
        for t in &tracks{
            let book=if mixed_books{native_book_record(t)?}else{false};
            verify_interns(t,756)?;let(f,_)=field_offsets(t,756)?;
            let artist=text_kind(t,&f,4)?.unwrap_or_default();let aa=text_kind(t,&f,0x1b)?.unwrap_or_default();
            let effective=if aa.is_empty(){artist}else{aa};
            let album=text_kind(t,&f,3)?.unwrap_or_default();
            if mixed_books&&group_categories.insert(effective.clone(),book).is_some_and(|v|v!=book){return Err("Unverified cross-category artist group".into())}
            if book&&album_flags.get(&get32(t,220)?)!=Some(&0x2000){return Err("Unverified audiobook association flags".into())}
            if album_map.get(&get32(t,220)?)!=Some(&(album,effective.clone()))||artist_map.get(&get32(t,480)?)!=Some(&effective){
                return Err("Broken association reference; repair a new copy before editing".into())
            }
        }
        for a in albums.iter().chain(artists.iter()){
            next=next.max(get32(a,16)?);let pid=get64(a,20)?;if pid==0||!pids.used.insert(pid){return Err("Duplicate association PID".into())}
        }
        for (i,l) in lists.iter().enumerate(){
            let (fields,_,entries)=playlist_parts(l)?;
            if i<SYSTEM.len(){
                if text_kind(l,&fields,0x64)?.as_deref()!=Some(SYSTEM[i].1)||get32(l,3392)?!=SYSTEM[i].0||get32(l,24)?!=SYSTEM[i].2||get32(l,568)?!=SYSTEM[i].3{return Err("System playlist layout mismatch".into())}
            }else if is_owned_folder(l){folder_children(l)?;}else if fields.iter().any(|(_,k)|*k==0x65||*k==0x66){check_static_smart(l)?;}else{check_ordinary(l)?}
            next=next.max(get32(l,3392)?);let pid=get64(l,440)?;if pid==0||!pids.used.insert(pid){return Err("Duplicate playlist PID".into())}
            for e in entries{
                next=next.max(get32(&e,16)?).max(get32(&e,32)?);
                let pid=get64(&e,68)?;if pid==0||!pids.used.insert(pid)||!seen_tracks.contains(&get32(&e,24)?){return Err("Invalid playlist occurrence".into())}
            }
        }
        if mixed_books{
            let expected=expected_native_system_ids(&tracks,true)?;
            for (i,l) in lists.iter().take(SYSTEM.len()).enumerate(){
                let (_,_,entries)=playlist_parts(l)?;let actual=entries.iter().map(|e|get32(e,24)).collect::<Result<Vec<_>,_>>()?;
                if actual!=expected[i]{return Err("Unverified mixed audiobook system membership".into())}
            }
        }
        let graph=Self{header,sections,track_master,tracks,playlist_master,lists,next,pids};
        graph.validate_folder_layout()?;
        Ok(graph)
    }
    fn next_id(&mut self)->Result<u32,String>{self.next=self.next.checked_add(1).ok_or("Numeric ID overflow")?;Ok(self.next)}
    fn new_occurrence(&mut self,id:u32)->Result<Vec<u8>,String>{let next=self.next_id()?;Ok(occurrence(id,next,self.pids.create()?))}
    fn target_node(&self,pid:&str)->Result<usize,String>{
        let pid=pid_arg(pid)?;
        let i=self.lists.iter().position(|r|get64(r,440).ok()==Some(pid)).ok_or("Unknown playlist")?;
        if i<SYSTEM.len(){return Err("System playlist is protected".into())}
        if is_owned_folder(&self.lists[i]){folder_children(&self.lists[i])?;}else{check_ordinary(&self.lists[i])?}
        Ok(i)
    }
    fn target(&self,pid:&str)->Result<usize,String>{
        let i=self.target_node(pid)?;check_ordinary(&self.lists[i])?;Ok(i)
    }
    fn static_smart_members(&self,rule:&StaticSmartRule)->Result<Vec<u32>,String>{
        static_smart_criteria(rule)?;
        let mut members=Vec::new();
        // The observed hidden music filter was tested only on independent
        // audio records. Do not infer membership for arbitrary media kinds.
        let formats=["mp3","aac","m4a","alac","flac","wav","ogg","opus","aiff"].into_iter().filter_map(format).collect::<Vec<_>>();
        for t in &self.tracks{
            let (fields,_)=field_offsets(t,756)?;
            let kind=text_kind(t,&fields,6)?.ok_or("Unknown music track kind")?;
            let tag=get32(t,80)?;
            if get32(t,20)?!=1||!formats.iter().any(|f|f.tag==tag&&t.get(140..144)==Some(f.code.as_slice())&&kind==f.kind){return Err("Static smart creation is limited to verified independent audio records".into())}
            let matches=match rule{
                StaticSmartRule::GenreIs{value}=>{
                    let genre=text_kind(t,&fields,5)?.unwrap_or_default();
                    // Genuine iTunes matched Rock/rock/ROCK and did not
                    // ignore punctuation, spaces or the observed accent.
                    // Do not guess Unicode collation for a mixed library.
                    if !genre.is_ascii(){return Err("Genre is for native static smart lists requires ASCII genre metadata; Unicode comparison is not verified".into())}
                    genre.eq_ignore_ascii_case(value)
                }
                StaticSmartRule::YearGreaterThan{value}=>{
                    let year=u16::from_le_bytes(t.get(52..54).ok_or("Missing track year")?.try_into().unwrap());year>*value
                }
            };
            if matches{members.push(get32(t,16)?)}
        }
        self.members_valid(&members)?;Ok(members)
    }
    fn members_valid(&self,ids:&[u32])->Result<(),String>{
        if ids.len()>250_000{return Err("Playlist too large".into())}
        let present:HashSet<_>=self.tracks.iter().map(|t|get32(t,16)).collect::<Result<_,_>>()?;
        if ids.iter().any(|id|!present.contains(id)){return Err("Unknown playlist track".into())}Ok(())
    }
    fn rebuild_associations(&mut self)->Result<(),String>{
        let (album_master,albums)=split_records(&self.sections[2].2,b"mlah",92,b"miah",88)?;
        let (artist_master,artists)=split_records(&self.sections[3].2,b"mlih",100,b"miih",100)?;
        let mut old_albums=BTreeMap::new();let mut old_artists=BTreeMap::new();
        for r in albums {
            let (f,end)=field_offsets(&r,88)?;
            if end!=r.len()||f.iter().any(|(_,k)|!matches!(k,0x12c|0x12d|0x12e)){return Err("Unknown album association field".into())}
            let key=(text_kind(&r,&f,0x12c)?.ok_or("Missing album association name")?,text_kind(&r,&f,0x12d)?.ok_or("Missing album association artist")?);
            if old_albums.insert(key,r).is_some(){return Err("Duplicate album association".into())}
        }
        for r in artists {
            let (f,end)=field_offsets(&r,100)?;
            if end!=r.len()||f.len()!=1||f[0].1!=0x190{return Err("Unknown artist association field".into())}
            let key=text_kind(&r,&f,0x190)?.ok_or("Missing artist association name")?;
            if old_artists.insert(key,r).is_some(){return Err("Duplicate artist association".into())}
        }
        let mut groups=BTreeMap::<(String,String),bool>::new();let mut track_groups=Vec::new();let mut artist_names=std::collections::BTreeSet::new();
        for t in &self.tracks {
            let (f,_)=field_offsets(t,756)?;
            let artist=text_kind(t,&f,4)?.unwrap_or_default();let aa=text_kind(t,&f,0x1b)?.unwrap_or_default();
            let effective=if aa.is_empty(){artist}else{aa.clone()};
            let album=text_kind(t,&f,3)?.unwrap_or_default();
            let key=(album,effective.clone());groups.entry(key.clone()).and_modify(|v|*v|=!aa.is_empty()).or_insert(!aa.is_empty());
            artist_names.insert(effective);track_groups.push(key);
        }
        let mut interns=Interns::default();let mut album_ids=BTreeMap::new();let mut artist_ids=BTreeMap::new();let mut new_albums=Vec::new();let mut new_artists=Vec::new();
        for (key,explicit) in groups {
            let fields=[text(0x12c,interns.id(0x12c,&key.0),&key.0,false),text(0x12d,interns.id(0x12d,&key.1),&key.1,false)];
            let mut r=if let Some(mut old)=old_albums.remove(&key){old.truncate(88);old}else{association(b"miah",88,self.next_id()?,self.pids.create()?,vec![],0x10002)};
            let mut n=2;for f in fields{r.extend(f)}
            if explicit{r.extend(text(0x12e,interns.id(0x12e,&key.1),&key.1,false));n+=1}
            let len=r.len() as u32;put(&mut r,8,len);put(&mut r,12,n);album_ids.insert(key,get32(&r,16)?);new_albums.push(r);
        }
        for name in artist_names {
            let mut r=if let Some(mut old)=old_artists.remove(&name){old.truncate(100);old}else{association(b"miih",100,self.next_id()?,self.pids.create()?,vec![],2)};
            r.extend(text(0x190,interns.id(0x190,&name),&name,false));let len=r.len() as u32;put(&mut r,8,len);put(&mut r,12,1);
            artist_ids.insert(name,get32(&r,16)?);new_artists.push(r);
        }
        for (t,key) in self.tracks.iter_mut().zip(&track_groups) {
            put(t,220,album_ids[key]);put(t,480,artist_ids[&key.1]);
            let (f,_)=field_offsets(t,756)?;patch_interns(t,&f,&mut interns)?;
        }
        let na=new_albums.len() as u32;let nr=new_artists.len() as u32;
        self.sections[2].2=join_records(album_master,new_albums);self.sections[3].2=join_records(artist_master,new_artists);
        self.header[76..80].copy_from_slice(&na.to_be_bytes());self.header[84..88].copy_from_slice(&nr.to_be_bytes());
        put(&mut self.sections[0].2,76,na);put(&mut self.sections[0].2,84,nr);Ok(())
    }
    fn append_references(&mut self, specs:&[TrackSpec],before:&Value,expected:&mut [Value],managed_paths:&HashSet<std::path::PathBuf>)->Result<Vec<(u32,u64)>,String>{
        if specs.is_empty()||self.tracks.len().saturating_add(specs.len())>MAX_TRACKS{return Err("Invalid native append size".into())}
        let management=std::str::from_utf8(&self.sections[10].2).map_err(|_|"Invalid management URI")?;
        if !management.starts_with("file://localhost/")||!management.ends_with('/') {return Err("Unsupported management URI".into())}
        let mut locations=HashSet::new();
        for row in before["Tracks"].as_object().ok_or("Missing native tracks")?.values(){
            let location=row["Location"].as_str().ok_or("Missing existing track location")?;
            let path=crate::catalog::decode_local_file_uri(location)?;
            if !locations.insert(path){return Err("Existing duplicate paths; manual review required before append".into())}
        }
        let management_path=crate::catalog::decode_local_file_uri(management)?;
        let library_pid=before["Library Persistent ID"].as_str().ok_or("Missing native library PID")?;
        if !managed_paths.is_empty()&&managed_paths.len()!=specs.len(){return Err("Managed append references differ from verified stage".into())}
        let mixed_books=specs.iter().any(|t|t.audiobook.is_some())||self.tracks.iter().any(|t|get32(t,80).ok()==Some(0x20033));
        let mut artist_categories=HashMap::<String,bool>::new();
        if mixed_books{for old in &self.tracks{
            let book=native_book_record(old)?;
            let (f,_)=field_offsets(old,756)?;
            let artist=text_kind(old,&f,4)?.unwrap_or_default();let aa=text_kind(old,&f,0x1b)?.unwrap_or_default();let effective=if aa.is_empty(){artist}else{aa};
            if artist_categories.insert(effective,book).is_some_and(|v|v!=book){return Err("Existing cross-category artist group; native append refused".into())}
        }}
        let mut src_ids=HashSet::new();
        for t in specs{
            let effective=if t.album_artist.is_empty(){&t.artist}else{&t.album_artist};
            if (mixed_books&&artist_categories.insert(effective.clone(),t.audiobook.is_some()).is_some_and(|v|v!=t.audiobook.is_some()))||!book_spec_valid(t){return Err("Unverified audiobook/artist grouping; native append refused".into())}
            let path=crate::catalog::decode_local_file_uri(&t.location)?;
            if t.source_id==0||!src_ids.insert(t.source_id)||t.persistent_id.is_some()||t.name.trim().is_empty()||t.size==0||t.rating>100||
               !t.location.starts_with("file://localhost/")||path!=Path::new(&t.native_path)||!path.is_absolute()||(!managed_paths.is_empty()&&!managed_paths.contains(&path))||path.starts_with(&management_path)||(crate::folder::native_batch_path(&path,library_pid).is_some()&&!managed_paths.contains(&path))||
               path.components().any(|p|matches!(p,std::path::Component::ParentDir|std::path::Component::CurDir))||!locations.insert(path)||format(&t.format).is_none()||
               [&t.name,&t.artist,&t.album,&t.album_artist,&t.genre,&t.composer,&t.comments,&t.location,&t.native_path].iter().any(|v|v.len()>16_384||v.contains('\0'))||t.native_path.contains(['\n','\r'])||t.location.contains(['\n','\r']){
                return Err("Invalid/duplicate/unsupported native reference; no ITL edited".into())
            }
        }
        let (album_master,mut albums)=split_records(&self.sections[2].2,b"mlah",92,b"miah",88)?;
        let (artist_master,mut artists)=split_records(&self.sections[3].2,b"mlih",100,b"miih",100)?;
        // Reserve the existing intern assignments rather than renumbering
        // prior tracks or associations. Unknown/sparse/conflicting tables
        // fail closed: no existing record may be silently rewritten.
        let mut interns=Interns::default();let mut reverse=HashMap::<(u32,u32),String>::new();
        for (record,size) in albums.iter().map(|r|(r,88)).chain(artists.iter().map(|r|(r,100))).chain(self.tracks.iter().map(|r|(r,756))){
            let (fields,_)=field_offsets(record,size)?;
            for (at,k) in fields{
                if !matches!(k,2|3|4|5|6|8|0xc|0x1b|0x12c|0x12d|0x12e|0x190){continue}
                let ns=intern_namespace(k);let id=get32(record,at+16)?;let value=field_text(record,at)?;
                if id==0||reverse.get(&(ns,id)).is_some_and(|v|v!=&value)||interns.0.get(&ns).and_then(|m|m.get(&value)).is_some_and(|n|*n!=id){return Err("Conflicting existing intern assignments; append refused".into())}
                reverse.insert((ns,id),value.clone());interns.0.entry(ns).or_default().insert(value,id);
            }
        }
        for m in interns.0.values(){if m.values().copied().max()!=Some(m.len() as u32){return Err("Sparse existing intern assignments; append refused".into())}}
        let mut album_map=HashMap::new();let mut artist_map=HashMap::new();
        for (i,r) in albums.iter().enumerate(){let (f,_)=field_offsets(r,88)?;let key=(text_kind(r,&f,0x12c)?.ok_or("Missing album name")?,text_kind(r,&f,0x12d)?.ok_or("Missing album artist")?);if album_map.insert(key,i).is_some(){return Err("Duplicate album group".into())}}
        for (i,r) in artists.iter().enumerate(){let (f,_)=field_offsets(r,100)?;let key=text_kind(r,&f,0x190)?.ok_or("Missing artist name")?;if artist_map.insert(key,i).is_some(){return Err("Duplicate artist group".into())}}
        let date=itl_rs::unix_to_apple(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs() as i64);
        let old_system=expected_native_system_ids(&self.tracks,mixed_books)?;
        let mut assigned=Vec::with_capacity(specs.len());
        for t in specs{
            let effective=if t.album_artist.is_empty(){&t.artist}else{&t.album_artist};let key=(t.album.clone(),effective.clone());
            let ai=if let Some(&index)=album_map.get(&key){
                let r=&mut albums[index];let (f,_)=field_offsets(r,88)?;
                if t.audiobook.is_some()&&get32(r,40)?!=0x2000{return Err("Unverified existing audiobook association".into())}
                if !t.album_artist.is_empty()&&text_kind(r,&f,0x12e)?.is_none(){
                    r.extend(text(0x12e,interns.id(0x12e,effective),effective,false));let len=r.len() as u32;let n=get32(r,12)?+1;put(r,8,len);put(r,12,n);
                }
                get32(r,16)?
            }else{
                let id=self.next_id()?;let pid=self.pids.create()?;
                let mut fields=vec![text(0x12c,interns.id(0x12c,&t.album),&t.album,false),text(0x12d,interns.id(0x12d,effective),effective,false)];
                if !t.album_artist.is_empty(){fields.push(text(0x12e,interns.id(0x12e,effective),effective,false));}
                let mut record=association(b"miah",88,id,pid,fields,0x10002);
                if t.audiobook.is_some(){put(&mut record,40,0x2000)}
                album_map.insert(key,albums.len());albums.push(record);id
            };
            let ar=if let Some(&index)=artist_map.get(effective){get32(&artists[index],16)?}else{
                let id=self.next_id()?;let pid=self.pids.create()?;
                artist_map.insert(effective.clone(),artists.len());artists.push(association(b"miih",100,id,pid,vec![text(0x190,interns.id(0x190,effective),effective,false)],2));id
            };
            let id=self.next_id()?;let pid=self.pids.create()?;let secondary=self.next_id()?;
            self.tracks.push(track(t,id,pid,ai,ar,secondary,date,&mut interns)?);assigned.push((id,pid));
        }
        // Keep prior occurrences byte-identical and append only to the
        // exact verified category lists.
        for i in 0..SYSTEM.len(){
            if !mixed_books&&i>=3{continue}
            let (_,_,entries)=playlist_parts(&self.lists[i])?;
            let actual=entries.iter().map(|e|get32(e,24)).collect::<Result<Vec<_>,_>>()?;
            if actual!=old_system[i]{return Err("Unexpected system membership; append refused".into())}
            let additions=specs.iter().zip(&assigned).filter(|(t,_)|i==0||((i==1||i==2)&&t.audiobook.is_none())||(i==12&&t.audiobook.is_some())).map(|(_,x)|x.0).collect::<Vec<_>>();
            if additions.is_empty(){continue}
            let mut changed=self.lists[i].clone();for id in &additions{changed.extend(self.new_occurrence(*id)?);}
            let len=changed.len() as u32;put(&mut changed,8,len);put(&mut changed,16,(actual.len()+additions.len()) as u32);self.lists[i]=changed;
            let mut members=actual;members.extend(additions);expected[i]["Playlist Items"]=json!(members.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>());
        }
        let na=albums.len() as u32;let nr=artists.len() as u32;
        self.sections[2].2=join_records(album_master,albums);self.sections[3].2=join_records(artist_master,artists);
        self.header[76..80].copy_from_slice(&na.to_be_bytes());self.header[84..88].copy_from_slice(&nr.to_be_bytes());
        put(&mut self.sections[0].2,76,na);put(&mut self.sections[0].2,84,nr);
        Ok(assigned)
    }
    fn finish(mut self)->Result<Vec<u8>,String>{
        let count=self.lists.len() as u32;let tracks=self.tracks.len() as u32;
        self.sections[4].2=join_records(self.track_master,self.tracks);
        self.sections[7].2=join_records(self.playlist_master,self.lists);
        let total=self.sections.iter().try_fold(0usize,|n,s|n.checked_add(96+s.2.len()).ok_or("Section overflow"))?;
        let h=&mut self.sections[0].2;if h.len()!=144||h.get(..4)!=Some(b"mfdh"){return Err("Invalid inner header".into())}
        put(h,8,(total+144).try_into().map_err(|_|"Total overflow")?);put(h,68,tracks);put(h,72,count);
        self.header[68..72].copy_from_slice(&tracks.to_be_bytes());self.header[72..76].copy_from_slice(&count.to_be_bytes());
        let mut data=Vec::with_capacity(total);
        for (_,mut h,body) in self.sections{put(&mut h,8,(96+body.len()).try_into().map_err(|_|"Section overflow")?);data.extend(h);data.extend(body)}
        itl_rs::wrap_1210_candidate_experimental(self.header,&data).map_err(|e|e.to_string())
    }
}
pub(crate) fn checked_label(name:&str)->Result<(),String>{
    if name.trim().is_empty()||name.len()>16_384||name.contains('\0'){return Err("Invalid playlist name".into())}Ok(())
}
fn native_projection_lists(before:&Value)->Result<Vec<Value>,String>{before["Playlists"].as_array().cloned().ok_or("Missing lists".into())}
fn matches_projection(after:&Value,before:&Value,mut expected:Vec<Value>,tracks:&Value)->Result<(),String>{
    for (i,p) in expected.iter_mut().enumerate(){p["RockDock ITL Playlist Ordinal"]=json!(i)}
    if after["Tracks"]!=*tracks||after["Playlists"]!=json!(expected)||after["Library Persistent ID"]!=before["Library Persistent ID"]||after["Application Version"]!=before["Application Version"]||after["RockDock ITL Warnings"]!=before["RockDock ITL Warnings"]{
        return Err("Candidate projection changed outside requested fields; no write".into())
    }Ok(())
}
fn verify_append_track(t:&TrackSpec,id:u32,pid:u64,row:&Value)->Result<(),String>{
    if t.audiobook.is_some()&&row["RockDock ITL Inferred Category"]!="audiobooks"{return Err("Appended audiobook category failed independent readback".into())}
    for (label,ok) in [("Track ID",row["Track ID"]==id),("Persistent ID",row["Persistent ID"]==format!("{pid:016X}")),("Location",same_reference(&row["Location"],&t.location)),("Original Location",row["RockDock Original Location"]==t.native_path||same_reference(&row["RockDock Original Location"],&t.location)),("Name",row["Name"]==t.name),("Size",row["Size"]==t.size),("Total Time",row["Total Time"]==t.duration),("Kind",row["Kind"]==format(&t.format).ok_or("Unknown appended kind")?.kind),("Date Added",row["Date Added"].get("value").and_then(Value::as_str).is_some())]{if !ok{return Err(format!("Appended {label} failed readback"))}}

    for (field,wanted) in [("Artist",&t.artist),("Album",&t.album),("Album Artist",&t.album_artist),("Genre",&t.genre),("Composer",&t.composer),("Comments",&t.comments)]{if row[field].as_str().unwrap_or("")!=wanted{return Err(format!("Appended {field} fails readback"))}}
    for (field,wanted) in [("Year",t.year as u64),("Track Number",t.track as u64),("Track Count",t.track_count as u64),("Disc Number",t.disc as u64),("Disc Count",t.disc_count as u64),("Bit Rate",t.bitrate as u64),("Sample Rate",t.sample_rate as u64),("Play Count",t.play_count as u64),("Rating",t.rating as u64)]{if row[field].as_u64().unwrap_or(0)!=wanted{return Err(format!("Appended {field} fails readback"))}}
    Ok(())
}
// Verify untouched bytes without cloning the complete track graph for
// a static list creation (important on 40k+ track libraries).
fn record_digest(records:&[Vec<u8>])->[u8;32]{
    use sha2::{Digest,Sha256};let mut h=Sha256::new();for r in records{h.update((r.len() as u64).to_le_bytes());h.update(r);}h.finalize().into()
}
/// Candidate bytes and their independently parsed, fully checked projection
/// are returned together, so the transaction can bind its marker and ledger
/// to exactly the validated buffer without reparsing that identical buffer.
struct VerifiedNativeEdit{
    bytes:Vec<u8>,
    report:Value,
    projection:Value,
}
/// `before` must be the immutable projection independently parsed from the
/// exact `raw` bytes by the transaction under its pinned-parent edit lock.
/// NativeGraph still independently validates the input and output; the
/// output projection is always freshly decoded and compared to expectations.
fn edit_native_bytes(raw:&[u8],before:&Value,edit:NativeEdit,managed_paths:&HashSet<std::path::PathBuf>)->Result<VerifiedNativeEdit,String>{
    let mut g=NativeGraph::parse(raw)?;
    let mut expected=native_projection_lists(before)?;
    let mut tracks=before["Tracks"].clone();
    let mut report=json!({});
    let (old_raw_tracks,old_raw_lists)=if matches!(&edit,NativeEdit::AppendTracks{..}){(g.tracks.clone(),g.lists.clone())}else{(Vec::new(),Vec::new())};
    let old_static_graph=matches!(&edit,NativeEdit::CreateStaticSmartPlaylist{..}).then(||(record_digest(&g.tracks),record_digest(&g.lists),g.lists.len()));
    let old_book_groups=if matches!(&edit,NativeEdit::AppendTracks{tracks} if tracks.iter().any(|t|t.audiobook.is_some())){
        Some((split_records(&g.sections[2].2,b"mlah",92,b"miah",88)?.1,split_records(&g.sections[3].2,b"mlih",100,b"miih",100)?.1))
    }else{None};
    let mut appended:Option<(Vec<TrackSpec>,Vec<(u32,u64)>)>=None;
    match edit{
        NativeEdit::AppendTracks{tracks:specs}=>{
            let assigned=g.append_references(&specs,before,&mut expected,managed_paths)?;
            report["added"]=json!(assigned.len());report["mode"]=json!("native-reference");report["media_copied"]=json!(false);
            appended=Some((specs,assigned));
        }
        NativeEdit::CreatePlaylist{name,members}=>{
            checked_label(&name)?;g.members_valid(&members)?;
            if g.lists.len()>=2014{return Err("Playlist limit exceeded".into())}
            let pid=g.pids.create()?;let id=g.next_id()?;
            let mut items=Vec::with_capacity(members.len());
            for &track in &members{items.push(g.new_occurrence(track)?)}
            let date=itl_rs::unix_to_apple(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs() as i64);
            g.lists.push(playlist(pid,id,&name,0x10001,0,4,date,items,false));
            let pid=format!("{pid:016X}");report["playlist_pid"]=json!(pid);
            expected.push(json!({"Name":name,"Playlist Persistent ID":pid,"Playlist Items":members.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>() }));
        }
        NativeEdit::CreateStaticSmartPlaylist{name,rule,accept_frozen}=>{
            if !accept_frozen{return Err("Liste intelligente figée : confirmer qu’elle ne s’actualise pas automatiquement".into())}
            checked_label(&name)?;if g.lists.len()>=2014{return Err("Playlist limit exceeded".into())}
            let members=g.static_smart_members(&rule)?;
            let pid=g.pids.create()?;let id=g.next_id()?;let mut items=Vec::with_capacity(members.len());
            for &track in &members{items.push(g.new_occurrence(track)?)}
            let date=itl_rs::unix_to_apple(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs() as i64);
            g.lists.push(static_smart_record(pid,id,&name,&rule,date,items)?);
            let pid=format!("{pid:016X}");report["playlist_pid"]=json!(pid);report["mode"]=json!("native-static-smart");report["live_updating"]=json!(false);
            report["label"]=json!("Liste intelligente figée, ne s’actualise pas automatiquement");report["member_count"]=json!(members.len());report["rule"]=json!(&rule);
            expected.push(json!({"Name":name,"Playlist Persistent ID":pid,"Smart Info":{"$type":"data","base64":crate::itl::base64(&static_smart_info())},"Smart Criteria":{"$type":"data","base64":crate::itl::base64(&static_smart_criteria(&rule)?)},"Playlist Items":members.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>() }));
        }
        NativeEdit::CreatePlaylistFolder{name,parent}=>{
            checked_label(&name)?;if g.lists.len()>=2014{return Err("Playlist limit exceeded".into())}
            let parent=g.folder_parent(parent.as_deref())?;
            let pid=g.pids.create()?;let id=g.next_id()?;
            let date=itl_rs::unix_to_apple(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs() as i64);
            g.lists.push(folder_record(pid,id,&name,parent,date)?);
            let pid=format!("{pid:016X}");report["playlist_pid"]=json!(pid);
            let mut p=json!({"Name":name,"Playlist Persistent ID":pid,"Folder":true,"Playlist Items":[]});
            if parent!=0{p["Parent Persistent ID"]=json!(format!("{parent:016X}"))}
            expected.push(p);
        }
        NativeEdit::MovePlaylist{pid,expected_parent,parent}=>{
            let i=g.target_node(&pid)?;
            let old=get64(&g.lists[i],528)?;let expected_old=match expected_parent.as_deref(){Some(v)=>pid_arg(v)?,None=>0};
            if old!=expected_old{return Err("Playlist parent changed; reload before moving".into())}
            let new=g.folder_parent(parent.as_deref())?;
            if old==new{return Err("Playlist is already in that folder".into())}
            put64(&mut g.lists[i],528,new);
            if new==0{expected[i].as_object_mut().ok_or("Missing expected playlist")?.remove("Parent Persistent ID");}
            else{expected[i]["Parent Persistent ID"]=json!(format!("{new:016X}"))}
            report["playlist_pid"]=json!(pid);
        }
        NativeEdit::RenamePlaylist{pid,name}=>{
            checked_label(&name)?;let i=g.target_node(&pid)?;let r=&g.lists[i];
            let (fields,_,_)=playlist_parts(r)?;let at=fields[0].0;let n=get32(r,at+8)? as usize;
            let mut changed=r[..at].to_vec();changed.extend(text(0x64,get32(r,at+16)?,&name,false));changed.extend(&r[at+n..]);
            let len=changed.len() as u32;put(&mut changed,8,len);g.lists[i]=changed;expected[i]["Name"]=json!(name);report["playlist_pid"]=json!(pid);
        }
        NativeEdit::ReplacePlaylistMembers{pid,expected:old,members}=>{
            let i=g.target(&pid)?;g.members_valid(&members)?;
            let (_,start,entries)=playlist_parts(&g.lists[i])?;
            let actual=entries.iter().map(|r|get32(r,24)).collect::<Result<Vec<_>,_>>()?;
            if actual!=old{return Err("Playlist revision differs; reload before editing".into())}
            let mut pools:HashMap<u32,std::collections::VecDeque<Vec<u8>>>=HashMap::new();
            for (id,r) in actual.into_iter().zip(entries){pools.entry(id).or_default().push_back(r)}
            let mut changed=g.lists[i][..start].to_vec();
            for &id in &members{
                let entry=if let Some(r)=pools.get_mut(&id).and_then(|q|q.pop_front()){r}else{g.new_occurrence(id)?};
                changed.extend(entry);
            }
            let len=changed.len() as u32;put(&mut changed,8,len);put(&mut changed,16,members.len() as u32);g.lists[i]=changed;
            expected[i]["Playlist Items"]=json!(members.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>());report["playlist_pid"]=json!(pid);
        }
        NativeEdit::ReorderOccurrences{pid,expected:old,positions}=>{
            let i=g.target(&pid)?;let (_,start,entries)=playlist_parts(&g.lists[i])?;
            let actual=entries.iter().map(|r|get32(r,24)).collect::<Result<Vec<_>,_>>()?;
            if actual!=old{return Err("Playlist occurrence revision differs; reload".into())}
            let unique:HashSet<_>=positions.iter().copied().collect();
            if unique.len()!=positions.len()||positions.iter().any(|p|*p>=entries.len()){return Err("Invalid occurrence positions".into())}
            let mut changed=g.lists[i][..start].to_vec();let mut members=Vec::new();
            for p in positions{changed.extend(&entries[p]);members.push(actual[p]);}
            let len=changed.len() as u32;put(&mut changed,8,len);put(&mut changed,16,members.len() as u32);g.lists[i]=changed;
            expected[i]["Playlist Items"]=json!(members.iter().map(|id|json!({"Track ID":id})).collect::<Vec<_>>());report["playlist_pid"]=json!(pid);
        }
        NativeEdit::DeletePlaylist{pid}=>{let i=g.target(&pid)?;g.lists.remove(i);expected.remove(i);report["deleted_playlist_pid"]=json!(pid);}
        NativeEdit::TrackMetadata{ids,patch}=>{
            if ids.is_empty()||ids.len()>1000{return Err("Select 1–1000 tracks".into())}
            let wanted:HashSet<_>=ids.iter().copied().collect();if wanted.len()!=ids.len(){return Err("Duplicate selected tracks".into())}
            g.members_valid(&ids)?;
            let fields=patch.as_object().ok_or("Invalid metadata patch")?;
            if fields.is_empty()||fields.keys().any(|k|!matches!(k.as_str(),"Name"|"Artist"|"Album"|"Album Artist"|"Composer"|"Genre"|"Comments"|"Rating"|"Play Count"|"Year"|"Track Number"|"Track Count"|"Disc Number"|"Disc Count")){
                return Err("Unsupported native ITL field; supported audio metadata fields only".into())
            }
            if fields.keys().any(|k|matches!(k.as_str(),"Album"|"Artist"|"Album Artist"|"Composer"))&&g.tracks.iter().any(|t|get32(t,80).ok()==Some(0x20033)){
                return Err("Association metadata edits in mixed audiobook libraries are not yet verified; no write".into())
            }
            let mut modified=0;
            for t in &mut g.tracks{
                let id=get32(t,16)?;if !wanted.contains(&id){continue}
                let (offsets,end)=field_offsets(t,756)?;if end!=t.len(){return Err("Unexpected track bytes".into())}
                let mut replace=BTreeMap::new();let mut new=t[..756].to_vec();
                let projection=tracks.get_mut(id.to_string()).and_then(Value::as_object_mut).ok_or("Missing projected track")?;
                for (k,v) in fields{
                    if let Some(kind)=match k.as_str(){"Name"=>Some(2),"Artist"=>Some(4),"Album"=>Some(3),"Album Artist"=>Some(0x1b),"Composer"=>Some(0xc),"Genre"=>Some(5),"Comments"=>Some(8),_=>None}{
                        let value=if v.is_null(){""}else{v.as_str().ok_or("Text required")?};
                        if value.len()>16_384||value.contains('\0')||(kind==2&&value.trim().is_empty()){return Err("Invalid text".into())}
                        replace.insert(kind,value.to_owned());
                        if value.is_empty(){projection.remove(k);}else{projection.insert(k.clone(),json!(value));}
                    }else{
                        let n=if v.is_null(){0}else{v.as_u64().ok_or("Unsigned integer required")?};
                        if k=="Rating"{if n>100{return Err("Rating exceeds 100".into())}new[108]=n as u8;}
                        else if k=="Play Count"{put(&mut new,76,n.try_into().map_err(|_|"Play count overflow")?);}
                        else {let o=match k.as_str(){"Year"=>52,"Track Number"=>44,"Track Count"=>48,"Disc Number"=>104,"Disc Count"=>106,_=>unreachable!()};put16(&mut new,o,n.try_into().map_err(|_|"Numeric metadata overflow")?);}
                        if n==0&&!matches!(k.as_str(),"Rating"|"Play Count"){projection.remove(k);}else{projection.insert(k.clone(),json!(n));}
                    }
                }
                let mut count=0;
                for (at,kind) in offsets{
                    let n=get32(t,at+8)? as usize;
                    if let Some(value)=replace.remove(&kind){
                        if !value.is_empty(){new.extend(text(kind,1,&value,false));count+=1;}
                    }else{new.extend(&t[at..at+n]);count+=1;}
                }
                for (kind,value) in replace{if !value.is_empty(){new.extend(text(kind,1,&value,false));count+=1;}}
                let len=new.len() as u32;put(&mut new,8,len);put(&mut new,12,count);*t=new;modified+=1;
            }
            // Recompute only the edited independent text intern namespaces;
            // shared artist/album/composer associations remain byte-identical.
            let mut interns=Interns::default();
            for t in &mut g.tracks{let (f,_)=field_offsets(t,756)?;for (at,k) in f{if (k==2&&fields.contains_key("Name"))||(k==5&&fields.contains_key("Genre"))||(k==8&&fields.contains_key("Comments")){
                let v=field_text(t,at)?;put(t,at+16,interns.id(k,&v));
            }}}
            if fields.keys().any(|k|matches!(k.as_str(),"Album"|"Artist"|"Album Artist"|"Composer")){g.rebuild_associations()?;}
            report["modified_tracks"]=json!(modified);
        }
    }
    g.rebuild_folder_layout(&mut expected)?;
    g.order_folder_hierarchy(&mut expected)?;
    let out=g.finish()?;let after=crate::itl::import_experimental_bytes(&out)?;
    let parsed=NativeGraph::parse(&out)?;
    if let Some((tracks_sum,lists_sum,count))=old_static_graph{
        if record_digest(&parsed.tracks)!=tracks_sum||parsed.lists.len()!=count+1||record_digest(&parsed.lists[..count])!=lists_sum{return Err("Static smart creation changed existing raw records; no write".into())}
    }
    if let Some((specs,assigned))=appended{
        if let Some((albums,artists))=old_book_groups{
            let new_albums=split_records(&parsed.sections[2].2,b"mlah",92,b"miah",88)?.1;
            let new_artists=split_records(&parsed.sections[3].2,b"mlih",100,b"miih",100)?.1;
            if new_albums.get(..albums.len())!=Some(albums.as_slice())||new_artists.get(..artists.len())!=Some(artists.as_slice()){
                return Err("Existing association record changed during audiobook append; no write".into())
            }
        }
        if parsed.tracks.get(..old_raw_tracks.len())!=Some(old_raw_tracks.as_slice())||parsed.lists.len()!=old_raw_lists.len(){return Err("Existing track/ordinary playlist record changed; no append".into())}
        for i in 0..old_raw_lists.len(){
            if [0,1,2,12].contains(&i){
                let (_,_,old)=playlist_parts(&old_raw_lists[i])?;let (_,_,new)=playlist_parts(&parsed.lists[i])?;
                if new.get(..old.len())!=Some(old.as_slice()){return Err("Existing system occurrences changed; no append".into())}
                let eligible=specs.iter().any(|t|i==0||((i==1||i==2)&&t.audiobook.is_none())||(i==12&&t.audiobook.is_some()));
                if !eligible&&parsed.lists[i]!=old_raw_lists[i]{return Err("Unrelated system list changed; no append".into())}
            }else if parsed.lists[i]!=old_raw_lists[i]{return Err("Existing unrelated/ordinary playlist record changed; no append".into())}
        }
        if after["Tracks"].as_object().map(|v|v.len())!=Some(old_raw_tracks.len()+specs.len()){return Err("Native append count mismatch".into())}
        for (spec,(id,pid)) in specs.iter().zip(assigned){
            let row=&after["Tracks"][id.to_string()];
            verify_append_track(spec,id,pid,row)?;
            if tracks.get(id.to_string()).is_some(){return Err("New track ID collides".into())}
            tracks[id.to_string()]=row.clone();
        }
    }
    matches_projection(&after,before,expected,&tracks)?;
    report["library_persistent_id"]=after["Library Persistent ID"].clone();
    report["tracks"]=json!(after["Tracks"].as_object().unwrap().len());report["playlists"]=json!(after["Playlists"].as_array().unwrap().len());
    Ok(VerifiedNativeEdit{bytes:out,report,projection:after})
}
/// The source remains unchanged. Only an explicitly selected NEW copy can
/// become editable; a genuine Apple-authored or historical ITL is rejected.
pub fn create_native_editable_copy(source:&Path,dest:&Path)->Result<Value,String>{
    if dest.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("itl"){return Err("New .itl filename required".into())}
    if fs::symlink_metadata(dest).is_ok()||fs::symlink_metadata(edit_marker(dest)?).is_ok(){return Err("Destination already exists".into())}
    let raw=regular_bytes(source)?;NativeGraph::parse(&raw)?;
    let projection=crate::itl::import_experimental_bytes(&raw)?;
    if !projection["RockDock ITL Warnings"].as_array().is_some_and(|v|v.is_empty()){return Err("Library warnings prevent editing".into())}
    let digest=if fs::symlink_metadata(edit_marker(source)?).is_ok(){
        let state=marker_state(source,&raw,&projection)?;
        if let Some(ledger)=state.ledger{Some(store_copy_ledger(dest,&ledger)?)}else{None}
    }else if has_reserved_native_paths(&projection)?{return Err("Managed references require valid source provenance".into())}else{None};
    write_exclusive(dest,&raw)?;
    if let Err(err)=write_exclusive(&edit_marker(dest)?,marker_for_digest(marker_data(&raw,&projection),digest.as_deref()).to_string().as_bytes()){
        // A failed marker must leave an ordinary read-only copy, never
        // remove a file possibly acquired by another process.
        return Err(format!("New copy is read-only: {err}"))
    }
    fs::File::open(dest.parent().ok_or("Missing directory")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;
    Ok(json!({"library_persistent_id":projection["Library Persistent ID"],"sha256":native_sha(&raw),"editable_copy":true}))
}
fn mark_new_native_library(path:&Path)->Result<(),String>{
    let raw=regular_bytes(path)?;NativeGraph::parse(&raw)?;
    let projection=crate::itl::import_experimental_bytes(&raw)?;
    let mark=edit_marker(path)?;
    if fs::symlink_metadata(&mark).is_ok(){return Err("Ownership marker already exists".into())}
    let token=Pids::new()?.create()?;let stage=path.with_file_name(format!(".wapititune-owner-{token:016x}.json"));
    let result=(||{
        write_exclusive(&stage,marker_data(&raw,&projection).to_string().as_bytes())?;
        if regular_bytes(path)?!=raw{return Err("Library changed before ownership".into())}
        fs::hard_link(&stage,&mark).map_err(|e|e.to_string())?;
        fs::File::open(path.parent().ok_or("Missing library directory")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;Ok(())
    })();
    let _=fs::remove_file(&stage);result
}
/// Exact read-only revision of an explicitly owned editable native ITL. The
/// marker confirms ownership and current bytes, not Apple/device compatibility.
pub(crate) struct OwnedNativeRevision {
    pub source:std::path::PathBuf,
    pub sha256:String,
    pub marker_sha256:String,
    pub projection:Value,
}
pub(crate) fn owned_native_revision(path:&Path)->Result<OwnedNativeRevision,String>{
    let raw=regular_bytes(path)?;
    NativeGraph::parse(&raw)?;
    let projection=crate::itl::import_experimental_bytes(&raw)?;
    validate_marker(path,&raw,&projection)?;
    if !projection["RockDock ITL Warnings"].as_array().is_some_and(|v|v.is_empty()){
        return Err("Owned ITL has projection warnings; import refused".into())
    }
    let source=path.canonicalize().map_err(|e|e.to_string())?;
    // Validate the exact canonical file again before binding the preview.
    if regular_bytes(&source)?!=raw{return Err("ITL changed during revision review".into())}
    validate_marker(&source,&raw,&projection)?;
    let marker_sha256=native_sha(marker_state(&source,&raw,&projection)?.marker.to_string().as_bytes());
    Ok(OwnedNativeRevision{source,sha256:native_sha(&raw),marker_sha256,projection})
}
/// Read-only static smart preview. Bind exact source path, current owned
/// revision and schema2 marker, visible rule/name and ordered membership.
/// Nothing is written and no media file is opened.
fn review_static_native(path:&Path,expected_sha:&str,name:&str,rule:&StaticSmartRule)->Result<(Value,String),String>{
    checked_label(name)?;let raw=regular_bytes(path)?;let sha=native_sha(&raw);
    if sha!=expected_sha{return Err("Library revision changed; review again".into())}
    let graph=NativeGraph::parse(&raw)?;
    if graph.lists.len()>=2014{return Err("Playlist limit exceeded".into())}
    let projection=crate::itl::import_experimental_bytes(&raw)?;
    if !projection["RockDock ITL Warnings"].as_array().is_some_and(|v|v.is_empty()){return Err("Owned ITL has projection warnings; review refused".into())}
    let source=path.canonicalize().map_err(|e|e.to_string())?;
    let marker=marker_state(path,&raw,&projection)?.marker;
    let marker_sha=native_sha(marker.to_string().as_bytes());
    let members=graph.static_smart_members(rule)?;
    if regular_bytes(&source)?!=raw||marker_state(&source,&raw,&projection)?.marker!=marker{return Err("Library revision or ownership changed during preview".into())}
    let binding=json!({"version":"native-static-smart-review-v1","source":source.to_str().ok_or("Invalid native ITL path")?,"library_pid":projection["Library Persistent ID"],"sha256":sha,"marker_sha256":marker_sha,"name":name,"rule":rule,"members":members});
    let token=native_sha(&serde_json::to_vec(&binding).map_err(|e|e.to_string())?);
    Ok((json!({"review_token":token,"sha256":sha,"name":name,"rule":rule,"member_count":members.len(),"live_updating":false,"label":"Liste intelligente figée, ne s’actualise pas automatiquement"}),marker_sha))
}
pub fn preview_native_static_smart(path:&Path,expected_sha:&str,name:&str,rule:&StaticSmartRule)->Result<Value,String>{review_static_native(path,expected_sha,name,rule).map(|(v,_)|v)}
pub fn apply_reviewed_native_static_smart(path:&Path,expected_sha:&str,name:&str,rule:StaticSmartRule,token:&str,confirmed:bool,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if !confirmed||cancel.load(Ordering::Relaxed){return Err("Confirmer la création de la liste figée après aperçu".into())}
    let (review,marker_sha)=review_static_native(path,expected_sha,name,&rule)?;
    if review["review_token"].as_str()!=Some(token){return Err("Aperçu périmé ou modifié; refaire la vérification".into())}
    if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
    edit_native_candidate_inner(path,expected_sha,Some(&marker_sha),NativeEdit::CreateStaticSmartPlaylist{name:name.into(),rule,accept_frozen:true},None,cancel)
}
pub fn is_native_editable(path:&Path)->bool{
    if edit_marker(path).ok().and_then(|p|fs::symlink_metadata(p).ok()).is_none(){return false}
    (||{let raw=regular_bytes(path)?;let projection=crate::itl::import_experimental_bytes(&raw)?;validate_marker(path,&raw,&projection)})().is_ok()
}
struct OwnedEmptyRevision{
    source:std::path::PathBuf,parent_id:(u64,u64),empty:NativeArtifact,token:NativeArtifact,
    old_raw:Vec<u8>,marker_raw:Vec<u8>,projection:Value,
}
impl OwnedEmptyRevision{
    fn open(path:&Path,expected_sha:&str)->Result<Self,String>{
        use std::os::unix::fs::MetadataExt;
        let source=path.canonicalize().map_err(|e|e.to_string())?;
        if source!=path||!fs::symlink_metadata(path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()){return Err("Select the exact real precreated owned empty ITL".into())}
        let parent=source.parent().ok_or("Missing library parent")?;
        let m=fs::symlink_metadata(parent).map_err(|e|e.to_string())?;
        if !m.is_dir()||m.file_type().is_symlink(){return Err("Initial library parent is not a real directory".into())}
        let pid=owned_empty_pid(&source)?;
        let old_raw=regular_bytes(&source)?;
        if native_sha(&old_raw)!=expected_sha{return Err("Initial empty ITL revision changed; reopen".into())}
        let projection=crate::itl::import_experimental_bytes(&old_raw)?;
        let graph=NativeGraph::parse(&old_raw)?;
        if !graph.tracks.is_empty()||projection["Tracks"].as_object().is_none_or(|t|!t.is_empty())||projection["Library Persistent ID"]!=pid||!projection["RockDock ITL Warnings"].as_array().is_some_and(|w|w.is_empty()){return Err("Not an exact owned generated zero-track ITL".into())}
        let marker_path=marker(&source);let marker_raw=regular_bytes(&marker_path)?;
        let owner:Value=serde_json::from_slice(&marker_raw).map_err(|_|"Invalid initial owner marker")?;
        if owner!=json!({"sha256":expected_sha,"library_persistent_id":pid})||!fs::symlink_metadata(&marker_path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&m.mode()&0o777==0o600&&m.uid()==unsafe{libc::geteuid()}){return Err("Invalid private empty owner marker".into())}
        let empty=NativeArtifact::capture(&source,&old_raw)?;let token=NativeArtifact::capture(&marker_path,&marker_raw)?;
        let a=Self{source,parent_id:(m.dev(),m.ino()),empty,token,old_raw,marker_raw,projection};
        a.check(&a.source)?;Ok(a)
    }
    fn parent_exact(&self)->bool{
        use std::os::unix::fs::MetadataExt;
        self.source.parent().is_some_and(|p|fs::symlink_metadata(p).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==self.parent_id))
    }
    fn check(&self,path:&Path)->Result<(),String>{
        if !self.parent_exact()||!self.empty.at(path)||!self.token.at(&marker(path))||!absent_native_path(&edit_marker(path)?){return Err("Initial empty ITL/owner/parent changed; no copy authority".into())}
        Ok(())
    }
}
// Explicit one-step undo for newly recorded *library-only* transactions.
// The current owner + content-addressed receipt and all four exact file
// identities bind the operation. No timestamp search, media or device I/O.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct NativeUndoProof{sha:String,id:(u64,u64)}
impl NativeUndoProof{
    fn from_artifact(a:&NativeArtifact)->Self{Self{sha:a.sha.clone(),id:a.id}}
    fn at(&self,path:&Path)->NativeArtifact{NativeArtifact{path:path.to_owned(),id:self.id,sha:self.sha.clone()}}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct NativeUndoReceipt{
    schema:u32,library_pid:String,parent_id:(u64,u64),action:String,detail:String,
    current:NativeUndoProof,current_marker:NativeUndoProof,previous:NativeUndoProof,previous_marker:NativeUndoProof,
    backup_name:String,marker_backup_name:String,ledger_digest:Option<String>,
}
fn undo_action(edit:&NativeEdit)->Option<(&'static str,String)>{
    match edit{
        NativeEdit::CreatePlaylist{name,members}=>Some(("create-playlist",format!("Création de « {name} » ({} occurrence(s))",members.len()))),
        NativeEdit::RenamePlaylist{pid,name}=>Some(("rename-playlist",format!("Renommer {pid} en « {name} »"))),
        NativeEdit::ReplacePlaylistMembers{pid,expected,members}=>Some(("playlist-members",format!("Liste {pid} : {} → {} occurrence(s)",expected.len(),members.len()))),
        NativeEdit::DeletePlaylist{pid}=>Some(("delete-playlist",format!("Suppression de la liste {pid}"))),
        NativeEdit::ReorderOccurrences{pid,positions,..}=>Some(("reorder-playlist",format!("Ordre de la liste {pid} ({} occurrence(s))",positions.len()))),
        NativeEdit::TrackMetadata{ids,patch}=>Some(("track-metadata",format!("Informations : {} piste(s), champs {}",ids.len(),patch.as_object().map(|m|m.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default()))),
        _=>None,
    }
}
fn undo_receipt_path(path:&Path,sha:&str)->Result<std::path::PathBuf,String>{
    if !valid_digest(sha){return Err("Invalid native undo revision".into())}
    let name=path.file_name().and_then(|s|s.to_str()).ok_or("Invalid library name")?;
    Ok(path.with_file_name(format!(".{name}.wapititune-undo-{sha}.json")))
}
fn exact_backup_names(r:&NativeUndoReceipt)->bool{
    let Some(token)=r.backup_name.strip_prefix(".wapititune-edit-backup-").and_then(|x|x.strip_suffix(".itl"))else{return false};
    token.len()==16&&token.bytes().all(|b|b.is_ascii_hexdigit())&&r.marker_backup_name==format!(".wapititune-edit-marker-{token}.json")
}
fn undo_media_identity(projection:&Value)->Result<BTreeMap<String,(u64,String,u64,String)>,String>{
    let mut result=BTreeMap::new();
    for t in projection["Tracks"].as_object().ok_or("Missing native tracks")?.values(){
        let pid=t["Persistent ID"].as_str().filter(|p|valid_pid(p)).ok_or("Missing track PID")?.to_owned();
        let row=(t["Track ID"].as_u64().ok_or("Missing numeric track ID")?,t["Location"].as_str().ok_or("Missing native location")?.to_owned(),t["Size"].as_u64().ok_or("Missing media size")?,t["Kind"].as_str().ok_or("Missing media kind")?.to_owned());
        if result.insert(pid,row).is_some(){return Err("Duplicate native track identity".into())}
    }Ok(result)
}
// Bind receipt bytes to the precise owner-marker inode without changing
// its schema1/2 JSON, SHA or ledger. Ordinary copied/restored owner files
// intentionally lack this local one-step grant. Unsupported filesystems
// retain the edit and recovery backups but expose no undo.
const UNDO_RECEIPT_XATTR:&[u8]=b"user.wapititune.undo-receipt-sha256\0";
fn undo_marker_fd(mark:&Path,proof:&NativeArtifact)->Result<fs::File,String>{
    use std::os::unix::fs::MetadataExt;
    let fd=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(mark).map_err(|e|e.to_string())?;
    let m=fd.metadata().map_err(|e|e.to_string())?;
    if !m.is_file()||(m.dev(),m.ino())!=proof.id||!proof.at(mark){return Err("Owner marker changed; undo unavailable".into())}
    Ok(fd)
}
fn undo_receipt_bound(mark:&Path,proof:&NativeArtifact,digest:&str)->bool{
    use std::os::fd::AsRawFd;
    let Ok(fd)=undo_marker_fd(mark,proof)else{return false};
    let mut val=[0u8;64];let n=unsafe{libc::fgetxattr(fd.as_raw_fd(),UNDO_RECEIPT_XATTR.as_ptr().cast(),val.as_mut_ptr().cast(),val.len())};
    n==64&&val.as_slice()==digest.as_bytes()&&proof.at(mark)
}
#[cfg(test)]
thread_local!{static UNDO_BEFORE_RECEIPT_BIND:std::cell::RefCell<Option<Box<dyn FnOnce(&Path)>>> = std::cell::RefCell::new(None);}
fn bind_undo_receipt(mark:&Path,proof:&NativeArtifact,digest:&str)->Result<(),String>{
    use std::os::fd::AsRawFd;
    #[cfg(test)] UNDO_BEFORE_RECEIPT_BIND.with(|h|if let Some(f)=h.borrow_mut().take(){f(mark)});
    let fd=undo_marker_fd(mark,proof)?;
    if !valid_digest(digest){return Err("Invalid receipt digest".into())}
    if unsafe{libc::fsetxattr(fd.as_raw_fd(),UNDO_RECEIPT_XATTR.as_ptr().cast(),digest.as_ptr().cast(),digest.len(),libc::XATTR_CREATE)}!=0{
        return Err(format!("Edition enregistrée; annulation locale indisponible (liaison du reçu : {})",std::io::Error::last_os_error()))
    }
    fd.sync_all().map_err(|e|e.to_string())?;
    if !undo_receipt_bound(mark,proof,digest){return Err("Receipt binding changed after publication; undo unavailable".into())}
    Ok(())
}
fn record_native_undo(path:&Path,backup:&Path,mark:&Path,marker_backup:&Path,parent_id:(u64,u64),
    action:(&str,String),previous:&NativeArtifact,previous_marker:&NativeArtifact,current:&NativeArtifact,current_marker:&NativeArtifact,
    before:&Value,after:&Value,digest:Option<&str>)->Result<(),String>{
    if previous.sha==current.sha||before["Library Persistent ID"]!=after["Library Persistent ID"]||undo_media_identity(before)?!=undo_media_identity(after)?{return Err("No reversible library-only revision".into())}
    if !previous.at(backup)||!previous_marker.at(marker_backup)||!current.at(path)||!current_marker.at(mark){return Err("Exact library backup or owner changed; no undo receipt".into())}
    let r=NativeUndoReceipt{schema:1,library_pid:before["Library Persistent ID"].as_str().ok_or("Missing library identity")?.to_owned(),parent_id,
        action:action.0.to_owned(),detail:action.1,current:NativeUndoProof::from_artifact(current),current_marker:NativeUndoProof::from_artifact(current_marker),
        previous:NativeUndoProof::from_artifact(previous),previous_marker:NativeUndoProof::from_artifact(previous_marker),
        backup_name:backup.file_name().and_then(|p|p.to_str()).ok_or("Invalid backup name")?.to_owned(),
        marker_backup_name:marker_backup.file_name().and_then(|p|p.to_str()).ok_or("Invalid marker backup name")?.to_owned(),ledger_digest:digest.map(str::to_owned)};
    if !exact_backup_names(&r)||r.detail.len()>16_384{return Err("Invalid native undo receipt details".into())}
    let raw=serde_json::to_vec(&r).map_err(|e|e.to_string())?;
    let artifact=write_tracked(&undo_receipt_path(path,&current.sha)?,&raw)?;
    if let Err(e)=bind_undo_receipt(mark,current_marker,&artifact.sha){artifact.withdraw();return Err(e)}
    fs::File::open(path.parent().ok_or("Missing library parent")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())
}
struct NativeUndoReview{
    receipt:NativeUndoReceipt,receipt_artifact:NativeArtifact,
    current:NativeArtifact,current_mark:NativeArtifact,previous:NativeArtifact,previous_mark:NativeArtifact,
    current_raw:Vec<u8>,previous_raw:Vec<u8>,previous_marker_raw:Vec<u8>,
    current_projection:Value,previous_projection:Value,token:String,
}
fn private_native_receipt(path:&Path)->Result<Vec<u8>,String>{
    use std::os::unix::fs::MetadataExt;
    let m=fs::symlink_metadata(path).map_err(|_|"Aucun reçu d’annulation pour cette révision (ancien import, copie ou édition non enregistrée)")?;
    if !m.is_file()||m.file_type().is_symlink()||m.uid()!=unsafe{libc::geteuid()}||m.mode()&0o777!=0o600||m.len()>64*1024{return Err("Reçu d’annulation privé invalide".into())}
    regular_bytes(path)
}
fn review_native_undo_at(path:&Path,actual:&Path,parent_id:(u64,u64),expected_sha:&str)->Result<NativeUndoReview,String>{
    let receipt_path=undo_receipt_path(path,expected_sha)?;
    let receipt_raw=private_native_receipt(&receipt_path)?;
    let receipt:NativeUndoReceipt=serde_json::from_slice(&receipt_raw).map_err(|_|"Reçu d’annulation invalide")?;
    if receipt.schema!=1||receipt.parent_id!=parent_id||receipt.current.sha!=expected_sha||receipt.previous.sha==expected_sha||
      !valid_pid(&receipt.library_pid)||!exact_backup_names(&receipt)||receipt.detail.len()>16_384||
      !matches!(receipt.action.as_str(),"create-playlist"|"rename-playlist"|"playlist-members"|"delete-playlist"|"reorder-playlist"|"track-metadata"){
        return Err("Reçu d’annulation non compatible; ne pas sélectionner une sauvegarde arbitraire".into())
    }
    let current=receipt.current.at(path);let current_mark=receipt.current_marker.at(&edit_marker(path)?);
    let previous=receipt.previous.at(&path.with_file_name(&receipt.backup_name));let previous_mark=receipt.previous_marker.at(&path.with_file_name(&receipt.marker_backup_name));
    let receipt_artifact=NativeArtifact::capture(&receipt_path,&receipt_raw)?;
    let current_raw=regular_bytes(path)?;let current_marker_raw=regular_bytes(&current_mark.path)?;
    let previous_raw=regular_bytes(&previous.path)?;let previous_marker_raw=regular_bytes(&previous_mark.path)?;
    if native_sha(&current_raw)!=current.sha||native_sha(&current_marker_raw)!=current_mark.sha||native_sha(&previous_raw)!=previous.sha||native_sha(&previous_marker_raw)!=previous_mark.sha||
        [&current,&current_mark,&previous,&previous_mark].iter().any(|a|!a.at(&a.path))||!receipt_artifact.at(&receipt_path)||!undo_receipt_bound(&current_mark.path,&current_mark,&receipt_artifact.sha){return Err("Révision, reçu ou sauvegarde d’annulation modifiée; aucune restauration".into())}
    NativeGraph::parse(&current_raw)?;NativeGraph::parse(&previous_raw)?;
    let current_projection=crate::itl::import_experimental_bytes(&current_raw)?;let previous_projection=crate::itl::import_experimental_bytes(&previous_raw)?;
    if ![&current_projection,&previous_projection].iter().all(|v|v["Library Persistent ID"]==receipt.library_pid&&v["RockDock ITL Warnings"].as_array().is_some_and(|w|w.is_empty()))||undo_media_identity(&current_projection)?!=undo_media_identity(&previous_projection)?{
        return Err("Révision précédente non reconnue ou références média modifiées; annulation refusée".into())
    }
    let state=marker_state(path,&current_raw,&current_projection)?;
    let previous_owner:Value=serde_json::from_slice(&previous_marker_raw).map_err(|_|"Ancien marqueur invalide")?;
    if state.digest!=receipt.ledger_digest||previous_owner!=marker_for_digest(marker_data(&previous_raw,&previous_projection),receipt.ledger_digest.as_deref()){
        return Err("Marqueur ou provenance de copie incompatible".into())
    }
    if let Some(ledger)=state.ledger{ledger.validate(&previous_projection)?;}
    let token=native_sha(&serde_json::to_vec(&json!({"version":"native-undo-review-v1","path":actual,"receipt_sha":receipt_artifact.sha,"receipt_id":receipt_artifact.id,"revision":receipt.current.sha})).map_err(|e|e.to_string())?);
    Ok(NativeUndoReview{receipt,receipt_artifact,current,current_mark,previous,previous_mark,current_raw,previous_raw,previous_marker_raw,current_projection,previous_projection,token})
}
impl NativeUndoReview{
    fn exact(&self)->bool{
        [&self.receipt_artifact,&self.current,&self.current_mark,&self.previous,&self.previous_mark].iter().all(|a|a.at(&a.path))
            &&undo_receipt_bound(&self.current_mark.path,&self.current_mark,&self.receipt_artifact.sha)
    }
    fn report(&self)->Value{
        json!({"review_token":self.token,"sha256":self.receipt.current.sha,"previous_sha256":self.receipt.previous.sha,"library_pid":self.receipt.library_pid,
            "action":self.receipt.action,"detail":self.receipt.detail,"tracks":self.current_projection["Tracks"].as_object().map(|v|v.len()).unwrap_or(0),
            "current_playlists":self.current_projection["Playlists"].as_array().map(|v|v.len()).unwrap_or(0),
            "previous_playlists":self.previous_projection["Playlists"].as_array().map(|v|v.len()).unwrap_or(0),"media_unchanged":true,"one_step":true})
    }
}
fn native_undo_parent(path:&Path)->Result<(std::path::PathBuf,fs::File,(u64,u64)),String>{
    use std::os::unix::fs::MetadataExt;
    let actual=path.canonicalize().map_err(|e|e.to_string())?;
    if actual!=path||!fs::symlink_metadata(path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()){return Err("Choisir l’ITL local exact".into())}
    let dir=fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC).open(actual.parent().ok_or("Missing library directory")?).map_err(|e|e.to_string())?;
    let m=dir.metadata().map_err(|e|e.to_string())?;Ok((actual,dir,(m.dev(),m.ino())))
}
pub fn preview_native_undo(path:&Path,expected_sha:&str)->Result<Value,String>{
    use std::os::{fd::AsRawFd,unix::fs::MetadataExt};
    let (actual,dir,id)=native_undo_parent(path)?;
    let pinned=std::path::PathBuf::from(format!("/proc/self/fd/{}",dir.as_raw_fd())).join(actual.file_name().ok_or("Missing library filename")?);
    let r=review_native_undo_at(&pinned,&actual,id,expected_sha)?;
    if !r.exact()||!fs::symlink_metadata(actual.parent().ok_or("Missing parent")?).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==id){return Err("Aperçu annulation périmé".into())}
    Ok(r.report())
}
#[cfg(test)]
thread_local!{static UNDO_AFTER_ITL_EXCHANGE:std::cell::RefCell<Option<Box<dyn FnOnce(&Path)>>> = std::cell::RefCell::new(None);}
pub fn apply_reviewed_native_undo(path:&Path,expected_sha:&str,token:&str,confirmed:bool,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    use std::{ffi::CString,os::{fd::AsRawFd,unix::{ffi::OsStrExt,fs::MetadataExt}},sync::atomic::Ordering};
    if !confirmed||cancel.load(Ordering::Relaxed){return Err("Confirmer explicitement l’annulation après aperçu".into())}
    let (actual,dir,id)=native_undo_parent(path)?;
    let parent=actual.parent().ok_or("Missing parent")?;
    let parent_exact=||fs::symlink_metadata(parent).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==id);
    let pinned=std::path::PathBuf::from(format!("/proc/self/fd/{}",dir.as_raw_fd())).join(actual.file_name().ok_or("Missing library filename")?);
    let path=pinned.as_path();let mark=edit_marker(path)?;let lock=mark.with_extension("lock");
    let guard=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&lock).map_err(|_|"Native ITL indisponible : édition en cours ou récupération nécessaire")?;
    let lm=guard.metadata().map_err(|e|e.to_string())?;
    let lock_exact=||fs::symlink_metadata(&lock).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==(lm.dev(),lm.ino()));
    let result=(||{
        let r=review_native_undo_at(path,&actual,id,expected_sha)?;
        if token!=r.token||!r.exact()||!parent_exact()||!lock_exact()||cancel.load(Ordering::Relaxed){return Err("Aperçu annulation périmé ou annulé".into())}
        let t=Pids::new()?.create()?;let redo=path.with_file_name(format!(".wapititune-undo-redo-{t:016x}.itl"));let redo_mark=path.with_file_name(format!(".wapititune-undo-redo-marker-{t:016x}.json"));
        let candidate=write_tracked(&redo,&r.previous_raw)?;
        let next=match write_tracked(&redo_mark,&r.previous_marker_raw){Ok(v)=>v,Err(e)=>{if r.exact()&&parent_exact(){candidate.withdraw();}return Err(e)}};
        let exchange=|a:&Path,b:&Path|->Result<(),String>{
            let a=CString::new(a.as_os_str().as_bytes()).map_err(|_|"Invalid path")?;let b=CString::new(b.as_os_str().as_bytes()).map_err(|_|"Invalid path")?;
            if unsafe{libc::renameat2(libc::AT_FDCWD,a.as_ptr(),libc::AT_FDCWD,b.as_ptr(),libc::RENAME_EXCHANGE)}==0{Ok(())}else{Err(std::io::Error::last_os_error().to_string())}
        };
        let cleanup=||{if r.exact()&&parent_exact(){candidate.withdraw();next.withdraw();}};
        let rollback=||{
            // Reverse only the exact two transaction exchanges; retain all
            // externally replaced or ambiguous bytes for manual recovery.
            if next.at(&mark)&&r.current_mark.at(&redo_mark){let _=exchange(&redo_mark,&mark);}
            if candidate.at(path)&&r.current.at(&redo){let _=exchange(&redo,path);}
            cleanup();
        };
        let still_safe=||->Result<(),String>{
            if !parent_exact()||!lock_exact()||!r.exact()||!candidate.at(&redo)||!next.at(&redo_mark)||cancel.load(Ordering::Relaxed){return Err("Annulation interrompue avant publication".into())}
            validate_marker(path,&r.current_raw,&r.current_projection)
        };
        if let Err(e)=still_safe(){cleanup();return Err(e)}
        if let Err(e)=exchange(&redo,path){cleanup();return Err(e)}
        #[cfg(test)] UNDO_AFTER_ITL_EXCHANGE.with(|hook|if let Some(f)=hook.borrow_mut().take(){f(&mark)});
        if !parent_exact()||!lock_exact()||!candidate.at(path)||!r.current.at(&redo)||!r.current_mark.at(&mark)||!undo_receipt_bound(&mark,&r.current_mark,&r.receipt_artifact.sha)||!next.at(&redo_mark)||!r.previous.at(&r.previous.path)||!r.previous_mark.at(&r.previous_mark.path)||!r.receipt_artifact.at(&r.receipt_artifact.path)||cancel.load(Ordering::Relaxed){
            rollback();return Err("Annulation interrompue : révision ou marqueur changé; conserver les sauvegardes si état incertain".into())
        }
        if let Err(e)=exchange(&redo_mark,&mark){rollback();return Err(format!("Marqueur d’annulation non installé : {e}"))}
        if !parent_exact()||!lock_exact()||!candidate.at(path)||!next.at(&mark)||!r.current.at(&redo)||!r.current_mark.at(&redo_mark)||!undo_receipt_bound(&redo_mark,&r.current_mark,&r.receipt_artifact.sha)||!r.previous.at(&r.previous.path)||!r.previous_mark.at(&r.previous_mark.path)||!r.receipt_artifact.at(&r.receipt_artifact.path)||validate_marker(path,&r.previous_raw,&r.previous_projection).is_err(){
            rollback();return Err("Révision d’annulation incertaine; conserver les sauvegardes et rouvrir en lecture seule si marqueur invalide".into())
        }
        // After both exact exchanges, the undo is committed. The prior
        // receipt for the restored SHA deliberately matches another inode;
        // no implicit chained undo/redo is granted.
        dir.sync_all().map_err(|e|format!("Annulation publiée, durabilité incertaine; garder les sauvegardes : {e}"))?;
        Ok(json!({"sha256":r.receipt.previous.sha,"undone_sha256":r.receipt.current.sha,"library_pid":r.receipt.library_pid,"action":r.receipt.action,
            "redo_backup":parent.join(redo.file_name().ok_or("Missing redo name")?),"redo_marker_backup":parent.join(redo_mark.file_name().ok_or("Missing redo marker name")?),
            "media_unchanged":true,"undo_available":false}))
    })();
    drop(guard);if fs::symlink_metadata(&lock).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==(lm.dev(),lm.ino())){let _=fs::remove_file(&lock);}
    result
}
/// Hash-bound optimistic transaction. The original bytes survive as a
/// unique backup, and a crash or external change invalidates the marker.
pub fn edit_native_candidate(path:&Path,expected_sha:&str,edit:NativeEdit)->Result<Value,String>{
    edit_native_candidate_inner(path,expected_sha,None,edit,None,&std::sync::atomic::AtomicBool::new(false))
}
#[cfg(test)]
thread_local!{static COPY_AFTER_PUBLISH_HOOK:std::cell::RefCell<Option<Box<dyn FnOnce(&Path)>>> = std::cell::RefCell::new(None);}
fn edit_native_candidate_inner(path:&Path,expected_sha:&str,expected_marker_sha:Option<&str>,edit:NativeEdit,managed:Option<&mut crate::folder::NativeManagedStage>,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    edit_native_candidate_authority(path,expected_sha,expected_marker_sha,edit,managed,None,cancel)
}
fn edit_native_candidate_authority(path:&Path,expected_sha:&str,expected_marker_sha:Option<&str>,edit:NativeEdit,mut managed:Option<&mut crate::folder::NativeManagedStage>,empty:Option<&OwnedEmptyRevision>,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    use std::{ffi::CString,os::unix::{ffi::OsStrExt,fs::MetadataExt},os::fd::AsRawFd,sync::atomic::Ordering};
    // Pin the exact real parent for all lock/marker/sidecar/ITL operations.
    // Recheck the canonical path's identity before each publish boundary.
    let md=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if !md.is_file()||md.file_type().is_symlink(){return Err("Choose the real owned native ITL".into())}
    let actual=path.canonicalize().map_err(|e|e.to_string())?;
    let parent=actual.parent().ok_or("Missing native library directory")?;
    let dir=fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC).open(parent).map_err(|e|e.to_string())?;
    let dm=dir.metadata().map_err(|e|e.to_string())?;let identity=(dm.dev(),dm.ino());
    let parent_matches=||fs::symlink_metadata(parent).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==identity);
    let path=std::path::PathBuf::from(format!("/proc/self/fd/{}",dir.as_raw_fd())).join(actual.file_name().ok_or("Missing library name")?);let path=path.as_path();
    if !parent_matches(){return Err("Native library parent changed".into())}
    let mark=edit_marker(path)?;
    let mut pids=Pids::new()?;let token=pids.create()?;
    let backup=path.with_file_name(format!(".wapititune-edit-backup-{token:016x}.itl"));
    let next_mark=path.with_file_name(format!(".wapititune-edit-marker-{token:016x}.json"));
    let lock=mark.with_extension("lock");
    let guard=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&lock).map_err(|_|"Library edit already in progress; inspect stale lock after a crash")?;
    let lock_md=guard.metadata().map_err(|e|e.to_string())?;
    let mut artifacts=Vec::<NativeArtifact>::new();
    let result=(||{
        let raw=regular_bytes(path)?;let before=crate::itl::import_experimental_bytes(&raw)?;
        let (state,old_marker)=if let Some(a)=empty{
            a.check(path)?;
            if managed.is_none()||raw!=a.old_raw||before!=a.projection||!matches!(&edit,NativeEdit::AppendTracks{..}){return Err("Invalid first managed-copy authority".into())}
            (NativeMarkerState{marker:serde_json::from_slice(&a.marker_raw).map_err(|_|"Invalid empty owner")?,digest:None,ledger:None},a.marker_raw.clone())
        }else{(marker_state(path,&raw,&before)?,regular_bytes(&mark)?)};

        if native_sha(&raw)!=expected_sha||expected_marker_sha.is_some_and(|expected|native_sha(state.marker.to_string().as_bytes())!=expected){return Err("Library revision or copy ownership changed; reload before editing".into())}
        let managed_paths=if let Some(stage)=managed.as_ref(){stage.copies.iter().map(|e|checked_local_copy_uri(&e.copy_uri)).collect::<Result<HashSet<_>,_>>()?}else{HashSet::new()};
        if managed.is_some()&&(!matches!(&edit,NativeEdit::AppendTracks{..})||managed_paths.is_empty()){return Err("Invalid staged native copy operation".into())}
        let undo_before=if empty.is_none()&&managed.is_none(){
            undo_action(&edit).and_then(|action|Some((action,NativeArtifact::capture(path,&raw).ok()?,NativeArtifact::capture(&mark,&old_marker).ok()?)))
        }else{None};
        let mut book_sources=Vec::new();
        if let NativeEdit::AppendTracks{tracks}= &edit{
            for track in tracks{if let Some(book)=&track.audiobook{
                let destination=checked_local_copy_uri(&track.location)?;
                if let Some(stage)=managed.as_ref(){
                    if !stage.copies.iter().any(|copy|checked_local_copy_uri(&copy.copy_uri).ok()==Some(destination.clone())&&copy.matches_scanned_source(&book.source,&book.fingerprint)){
                        return Err("Audiobook source does not match verified managed staging".into())
                    }
                }else if book.source!=destination{return Err("Audiobook source/track path mismatch".into())}
                book_sources.push(book.clone());
            }}
        }
        verify_book_sources(&book_sources)?;
        let VerifiedNativeEdit{bytes:candidate,mut report,projection:after}=edit_native_bytes(&raw,&before,edit,&managed_paths)?;
        let mut ledger=state.ledger;let mut digest=state.digest;
        if let Some(stage)=managed.as_ref(){
            let library=before["Library Persistent ID"].as_str().ok_or("Missing native library identity")?.to_owned();
            let ledger=ledger.get_or_insert(NativeCopyLedger{schema:1,library_pid:library,entries:Vec::new()});
            let tracks=after["Tracks"].as_object().ok_or("Missing native tracks after managed append")?;
            let mut by_location=HashMap::new();
            for row in tracks.values(){
                let loc=checked_local_copy_uri(row["Location"].as_str().ok_or("Missing native location")?)?;
                if by_location.insert(loc,row).is_some(){return Err("Ambiguous candidate location".into())}
            }
            for copy in &stage.copies{
                let loc=checked_local_copy_uri(&copy.copy_uri)?;
                let row=*by_location.get(&loc).ok_or("Published copy missing in candidate ITL")?;
                if row["Size"].as_u64()!=Some(copy.size){return Err("Ambiguous managed copy candidate reference".into())}
                let track_pid=row["Persistent ID"].as_str().ok_or("Missing copied track PID")?.to_owned();
                ledger.entries.push(NativeCopyProof{original_uri:copy.original_uri.clone(),copy_uri:copy.copy_uri.clone(),size:copy.size,sha256:copy.sha256.clone(),track_pid});
            }
            ledger.validate(&after)?;let (d,created)=store_copy_ledger_tracked(path,ledger)?;digest=Some(d);
            if empty.is_some(){if let Some(a)=created{artifacts.push(a);}}
            report["mode"]=json!("native-copy-organized");report["media_copied"]=json!(true);report["managed_copy_ledger_sha256"]=json!(digest);
        }else if let Some(ledger)=&ledger{ledger.validate(&after)?;}
        let next_marker=marker_for_digest(marker_data(&candidate,&after),digest.as_deref()).to_string().into_bytes();
        let candidate_file=write_tracked(&backup,&candidate)?;
        if empty.is_some(){artifacts.push(candidate_file.clone());}
        let next_marker_file=write_tracked(&next_mark,&next_marker)?;
        if empty.is_some(){artifacts.push(next_marker_file.clone());}
        let old_still_valid=||->Result<(),String>{
            if !parent_matches()||!candidate_file.at(&backup)||regular_bytes(path)?!=raw||!next_marker_file.at(&next_mark){return Err("Library/marker/parent changed before installation".into())}
            if let Some(a)=empty{a.check(path)?;}else{
                if regular_bytes(&mark)?!=old_marker||marker_state(path,&raw,&before)?.marker!=state.marker{return Err("Owner changed before installation".into())}
            }Ok(())
        };
        old_still_valid()?;
        if let Some(stage)=managed.as_mut(){
            if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé avant publication".into())}
            stage.publish(cancel)?;
            #[cfg(test)] COPY_AFTER_PUBLISH_HOOK.with(|hook|if let Some(f)=hook.borrow_mut().take(){if let Some(batch)=stage.batch_path(){f(&batch)}});
            old_still_valid()?;stage.verify_published()?;
            if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé avant écriture".into())}
        }
        let exchange=|a:&Path,b:&Path|->Result<(),String>{
            let a=CString::new(a.as_os_str().as_bytes()).map_err(|_|"Invalid path")?;let b=CString::new(b.as_os_str().as_bytes()).map_err(|_|"Invalid path")?;
            if unsafe{libc::renameat2(libc::AT_FDCWD,a.as_ptr(),libc::AT_FDCWD,b.as_ptr(),libc::RENAME_EXCHANGE)}==0{Ok(())}else{Err(std::io::Error::last_os_error().to_string())}
        };
        verify_book_sources(&book_sources)?;
        exchange(&backup,path)?;
        if regular_bytes(&backup).ok().as_deref()!=Some(raw.as_slice()){
            exchange(&backup,path).map_err(|e|format!("Concurrent change: preserve both files, rollback error {e}"))?;
            return Err("Concurrent library replacement was restored".into())
        }
        if let Err(e)=verify_book_sources(&book_sources){
            if regular_bytes(path).ok().as_deref()==Some(candidate.as_slice())&&regular_bytes(&backup).ok().as_deref()==Some(raw.as_slice()){
                exchange(&backup,path).map_err(|r|format!("{e}; cannot restore original, retain both files: {r}"))?;
            }else{return Err(format!("{e}; native revision uncertain, preserve recovery"))}
            return Err(e)
        }
        if let Some(stage)=managed.as_ref(){if let Err(e)=stage.verify_published(){
            if regular_bytes(path).ok().as_deref()==Some(candidate.as_slice())&&regular_bytes(&backup).ok().as_deref()==Some(raw.as_slice()){let _=exchange(&backup,path);}
            return Err(format!("Managed copy changed during native commit: {e}"))
        }}
        if let Some(a)=empty{
            let restore=||{if candidate_file.at(path)&&a.empty.at(&backup){let _=exchange(&backup,path);}};
            if !a.parent_exact()||!a.empty.at(&backup)||!a.token.at(&marker(path))||!candidate_file.at(path)||!next_marker_file.at(&next_mark)||!absent_native_path(&mark){restore();return Err("Initial owner/parent changed during commit; preserve recovery".into())}
            // Edit marker appears for the first time only after media and ITL
            // have been atomically installed. No-clobber publication.
            if let Err(e)=fs::hard_link(&next_mark,&mark){restore();return Err(format!("First edit ownership publication failed: {e}"))}
            let withdraw_new_owner=||{if next_marker_file.at(&mark){let _=fs::remove_file(&mark);}restore();};
            if !next_marker_file.at(&mark)||!a.parent_exact()||!a.token.at(&marker(path))||!candidate_file.at(path)||managed.as_ref().is_none_or(|s|s.verify_published().is_err()){
                withdraw_new_owner();return Err("Initial ownership verification failed; retain ambiguous state for recovery".into())
            }
            // Preserve the exact empty marker as a unique backup as well.
            let empty_backup=path.with_file_name(format!(".wapititune-initial-owner-backup-{token:016x}.json"));
            let em=marker(path);let c=CString::new(em.as_os_str().as_bytes()).map_err(|_|"Invalid owner path")?;let b=CString::new(empty_backup.as_os_str().as_bytes()).map_err(|_|"Invalid owner backup path")?;
            if unsafe{libc::renameat2(libc::AT_FDCWD,c.as_ptr(),libc::AT_FDCWD,b.as_ptr(),libc::RENAME_NOREPLACE)}!=0{
                withdraw_new_owner();return Err("Unable to retire exact empty marker; old library preserved when verifiable".into())
            }
            // If an external file was exchanged concurrently, never destroy
            // it; roll back only a provably exact original state.
            if !a.token.at(&empty_backup)||!a.parent_exact()||!candidate_file.at(path)||!next_marker_file.at(&mark){
                if absent_native_path(&em){let _=unsafe{libc::renameat2(libc::AT_FDCWD,b.as_ptr(),libc::AT_FDCWD,c.as_ptr(),libc::RENAME_NOREPLACE)};}
                withdraw_new_owner();return Err("Empty marker changed during retirement; preserve recovery".into())
            }
            // Exact schema2 authority now installed and validated. Don't
            // falsely report cancellation after this point.
            let verified=validate_marker(path,&candidate,&after).and_then(|_|managed.as_ref().ok_or("Missing managed stage".to_owned())?.verify_published());
            if let Err(e)=verified{
                // A failure after empty-marker retirement is ambiguous.
                // Withdraw only our exact edit owner, retain old and new
                // bytes, old marker backup and verified/uncertain media.
                if next_marker_file.at(&mark){let _=fs::remove_file(&mark);}
                return Err(format!("First managed publication verification failed; retain recovery and reopen read-only: {e}"))
            }
            dir.sync_all().map_err(|e|format!("First managed commit published, durability uncertain; preserve recovery: {e}"))?;
            if let Some(stage)=managed.as_mut(){stage.commit()}
            next_marker_file.withdraw();
            report["first_fill"]=json!(true);report["native_editable"]=json!(true);
            report["sha256"]=json!(native_sha(&candidate));report["backup"]=json!(parent.join(backup.file_name().ok_or("Missing backup name")?));
            report["previous_marker_backup"]=json!(parent.join(empty_backup.file_name().ok_or("Missing marker backup name")?));
            return Ok(report)
        }
        if !parent_matches()||regular_bytes(&mark).ok().as_deref()!=Some(old_marker.as_slice()){
            if regular_bytes(path).ok().as_deref()==Some(candidate.as_slice())&&regular_bytes(&backup).ok().as_deref()==Some(raw.as_slice()){let _=exchange(&backup,path);}
            return Err("Native owner/parent changed during commit; preserve backup".into())
        }
        // Exchange marker rather than overwriting. If failure leaves owner
        // hash stale, the candidate is read-only and original is recoverable.
        if let Err(e)=exchange(&next_mark,&mark){
            if regular_bytes(path).ok().as_deref()==Some(candidate.as_slice()){let _=exchange(&backup,path);}
            return Err(format!("Ownership transaction failed; keep backup: {e}"))
        }
        if regular_bytes(&next_mark).ok().as_deref()!=Some(old_marker.as_slice()){
            if regular_bytes(&mark).ok().as_deref()==Some(next_marker.as_slice()){let _=exchange(&next_mark,&mark);}
            if regular_bytes(path).ok().as_deref()==Some(candidate.as_slice()){let _=exchange(&backup,path);}
            return Err("Concurrent ownership replacement; preserve recovery files".into())
        }
        if !parent_matches(){return Err("Native parent changed after exchange; preserve all files for recovery".into())}
        if regular_bytes(path)?!=candidate||regular_bytes(&mark)?!=next_marker{return Err("Native library changed after exchange; retain all recovery files".into())}
        validate_marker(path,&candidate,&after)?;if let Some(stage)=managed.as_ref(){stage.verify_published()?;}dir.sync_all().map_err(|e|e.to_string())?;
        if let Some(stage)=managed.as_mut(){stage.commit()}
        report["sha256"]=json!(native_sha(&candidate));report["backup"]=json!(parent.join(backup.file_name().ok_or("Missing backup name")?));report["previous_marker_backup"]=json!(parent.join(next_mark.file_name().ok_or("Missing marker backup name")?));
        if let Some((action,previous,previous_mark))=undo_before{
            match record_native_undo(path,&backup,&mark,&next_mark,identity,(action.0,action.1),&previous,&previous_mark,&candidate_file,&next_marker_file,&before,&after,digest.as_deref()){
                Ok(())=>report["undo_available"]=json!(true),
                Err(e)=>{report["undo_available"]=json!(false);report["undo_warning"]=json!(e);}
            }
        }
        Ok(report)
    })();
    if result.is_err()&&empty.is_some_and(|a|a.check(path).is_ok()){
        for artifact in artifacts.iter().rev(){artifact.withdraw();}
    }
    drop(guard);if fs::symlink_metadata(&lock).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==(lock_md.dev(),lock_md.ino())){let _=fs::remove_file(&lock);}result
}

fn checked_owned_snapshot(dest:&Path,expected_sha:&str,cancel:&std::sync::atomic::AtomicBool)->Result<(OwnedNativeRevision,NativeMarkerState),String>{
    if cancel.load(std::sync::atomic::Ordering::Relaxed){return Err("Ajout ITL annulé; originaux intacts".into())}
    let revision=owned_native_revision(dest)?;
    if revision.sha256!=expected_sha{return Err("Library revision changed; reload before adding media".into())}
    let raw=regular_bytes(&revision.source)?;
    if native_sha(&raw)!=expected_sha{return Err("Native source changed before scan".into())}
    let state=marker_state(&revision.source,&raw,&revision.projection)?;
    if native_sha(state.marker.to_string().as_bytes())!=revision.marker_sha256{return Err("Native ownership changed before scan".into())}
    Ok((revision,state))
}
fn known_native_references(projection:&Value)->Result<HashMap<std::path::PathBuf,crate::folder::KnownMedia>,String>{
    let mut known=HashMap::new();
    for row in projection["Tracks"].as_object().ok_or("Missing native tracks")?.values(){
        let p=crate::catalog::decode_local_file_uri(row["Location"].as_str().ok_or("Missing existing reference")?)?;
        if known.insert(p,crate::folder::KnownMedia{fingerprint:None,size:row["Size"].as_u64()}).is_some(){return Err("Existing duplicate references; append refused".into())}
    }Ok(known)
}
fn select_nonmanaged_origins(paths:Vec<std::path::PathBuf>,ledger:Option<&NativeCopyLedger>,cancel:&std::sync::atomic::AtomicBool)->Result<(Vec<std::path::PathBuf>,usize),String>{
    let Some(ledger)=ledger else{return Ok((paths,0))};let mut origins=HashMap::new();let mut copies=HashMap::new();
    for proof in &ledger.entries{origins.insert(checked_local_copy_uri(&proof.original_uri)?,proof);copies.insert(checked_local_copy_uri(&proof.copy_uri)?,proof);}
    let mut remaining=Vec::new();let mut duplicates=0;
    for path in paths{
        if let Some(proof)=origins.get(&path).or_else(||copies.get(&path)){
            let (hash,_)=crate::folder::stable_media_digest(&path,cancel)?;
            if hash!=proof.sha256{return Err("Selected previous managed original/copy bytes changed; no duplicate created; review required".into())}
            let copy=checked_local_copy_uri(&proof.copy_uri)?;if path!=copy{let (target_hash,_)=crate::folder::stable_media_digest(&copy,cancel)?;if target_hash!=proof.sha256{return Err("Existing managed copy content changed; review required".into())}}
            duplicates+=1;
        }else{remaining.push(path)}
    }Ok((remaining,duplicates))
}
fn empty_native_scan()->crate::folder::ScanResult{crate::folder::ScanResult{library:json!({"Tracks":{}}),imported:0,ignored:0,existing_unchanged:0,existing_changed:0,existing_unverified:0,warnings:vec![],recognized_unsupported:Default::default(),other_unscanned_files:0}}
fn scan_native_inputs(paths:&[std::path::PathBuf],recursive:bool,known:&HashMap<std::path::PathBuf,crate::folder::KnownMedia>,ledger:Option<&NativeCopyLedger>,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<(crate::folder::ScanResult,usize),String>{
    if recursive&&paths.len()!=1{return Err("Choose one recursive folder".into())}
    // Preserve established fast recursive reference scan when no copy
    // provenance is present. Managed origins are hash-reviewed if selected.
    if recursive&&ledger.is_none(){return Ok((crate::folder::scan_with_known(&paths[0],cancel,known,|a,b|progress(a,b))?,0))}
    let selected=crate::folder::expand_native_paths(paths,cancel)?;
    let (files,verified)=select_nonmanaged_origins(selected.files,ledger,cancel)?;
    let mut scan=if files.is_empty(){empty_native_scan()}else{crate::folder::scan_files_with_known(&files,cancel,known,|a,b|progress(a,b))?};
    scan.other_unscanned_files+=selected.other_unscanned_files;scan.ignored+=selected.other_unscanned_files;
    Ok((scan,verified))
}
fn add_scan_report(report:&mut Value,scan:&crate::folder::ScanResult,omitted:&BTreeMap<String,usize>,managed_duplicates:usize){
    report["library_count"]=report["tracks"].clone();report["unchanged"]=json!(scan.existing_unchanged);report["changed"]=json!(scan.existing_changed);report["unverified"]=json!(scan.existing_unverified);
    report["warning_count"]=json!(scan.warnings.len());report["warnings"]=json!(scan.warnings.iter().take(100).collect::<Vec<_>>());report["ignored_entries"]=json!(scan.ignored);report["other_unscanned_files"]=json!(scan.other_unscanned_files);report["omitted_metadata_fields"]=json!(omitted);report["managed_duplicates_verified"]=json!(managed_duplicates);
}
/// Explicit local additions to a Wapititune-owned editable native ITL.
/// Historical/foreign libraries and changed ownership markers are excluded.
/// Only references are recorded; no media file is modified or copied.
pub fn append_native_references(dest:&Path,expected_sha:&str,paths:&[std::path::PathBuf],recursive:bool,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    let (revision,state)=checked_owned_snapshot(dest,expected_sha,cancel)?;
    let known=known_native_references(&revision.projection)?;
    let (scan,verified)=scan_native_inputs(paths,recursive,&known,state.ledger.as_ref(),cancel,|a,b|progress(a,b))?;
    let (after_scan,_)=checked_owned_snapshot(dest,expected_sha,cancel)?;
    if after_scan.marker_sha256!=revision.marker_sha256{return Err("Native ownership changed during scan".into())}
    let (specs,omitted)=scan_track_specs(&scan,false,cancel)?;
    let mut report=if specs.is_empty(){json!({"added":0,"sha256":expected_sha,"no_op":true,"mode":"native-reference","media_copied":false,"tracks":known.len()})}
        else{if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé; no write".into())}edit_native_candidate_inner(dest,expected_sha,Some(&revision.marker_sha256),NativeEdit::AppendTracks{tracks:specs},None,cancel)?};
    add_scan_report(&mut report,&scan,&omitted,verified);Ok(report)
}
fn managed_root_checked(source:&Path,paths:&[std::path::PathBuf],media_root:&Path)->Result<std::path::PathBuf,String>{
    let root=crate::folder::native_media_root(media_root)?;
    let management=source.parent().ok_or("Missing native folder")?;
    if management.starts_with(&root){return Err("Choose a distinct dedicated Wapititune Media directory, not a library ancestor".into())}
    // Genuine iTunes relocates paths below its recorded management URI when
    // opening a library elsewhere. Keep every new managed path external to
    // that URI, so copied locations remain exact in both applications.
    let graph=NativeGraph::parse(&regular_bytes(&source)?)?;
    let recorded=checked_local_copy_uri(std::str::from_utf8(&graph.sections[10].2).map_err(|_|"Invalid management URI")?)?;
    if root.starts_with(&recorded)||recorded.starts_with(&root){return Err("Native managed destination must be outside the ITL recorded management directory; choose sibling Wapititune Media to prevent iTunes re-locating references".into())}
    for p in paths {let canonical=p.canonicalize().map_err(|e|e.to_string())?;if canonical.starts_with(&root)||(canonical.is_dir()&&root.starts_with(&canonical)){return Err("Managed sources and destination must be separate; choose an explicit source outside Wapititune Media".into())}}
    Ok(root)
}
fn first_managed_root(a:&OwnedEmptyRevision,source:&Path,media_root:&Path)->Result<std::path::PathBuf,String>{
    if !fs::symlink_metadata(source).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink())||source.canonicalize().map_err(|e|e.to_string())?!=source{return Err("Select a real canonical source folder".into())}
    if source.starts_with(a.source.parent().ok_or("Missing library directory")?){return Err("Source folder cannot be inside the native ITL management directory".into())}
    let root=managed_root_checked(&a.source,&[source.to_owned()],media_root)?;
    if root.starts_with(a.source.parent().ok_or("Missing library directory")?){return Err("Managed root must be outside the actual ITL directory".into())}
    let pid=a.projection["Library Persistent ID"].as_str().ok_or("Missing library PID")?;
    crate::folder::validate_native_empty_batch_root(&root,pid)?;
    Ok(root)
}
pub fn preview_owned_managed_default(source:&Path,dest:&Path,expected_sha:&str,media_root:&Path)->Result<(),String>{
    let a=OwnedEmptyRevision::open(dest,expected_sha)?;
    first_managed_root(&a,source,media_root)?;Ok(())
}
pub fn fill_owned_managed_default_observed(source:&Path,dest:&Path,expected_sha:&str,media_root:&Path,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(&str,usize,usize),observe:impl FnMut(Option<&Value>)->Result<(),String>)->Result<Value,String>{
    use std::{os::fd::AsRawFd,os::unix::fs::MetadataExt,sync::atomic::Ordering};
    if cancel.load(Ordering::Relaxed){return Err("Initial import cancelled".into())}
    let a=OwnedEmptyRevision::open(dest,expected_sha)?;
    let parent=a.source.parent().ok_or("Missing library parent")?;
    let dir=fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC).open(parent).map_err(|e|e.to_string())?;
    let m=dir.metadata().map_err(|e|e.to_string())?;
    if (m.dev(),m.ino())!=a.parent_id{return Err("Initial parent changed".into())}
    let pinned=std::path::PathBuf::from(format!("/proc/self/fd/{}",dir.as_raw_fd()));
    let lock=pinned.join(".wapititune-initial-fill.lock");
    let guard=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&lock).map_err(|_|"Another initial import is in progress")?;
    let lm=guard.metadata().map_err(|e|e.to_string())?;
    let result=(||{
        a.check(dest)?;let root=first_managed_root(&a,source,media_root)?;
        let library=a.projection["Library Persistent ID"].as_str().ok_or("Missing initial library ID")?;
        let scan=crate::folder::scan_observed(source,cancel,|x,y|progress("scan",x,y),observe)?;
        // Reject unsupported fields before copies or new marker.
        let _=scan_track_specs(&scan,false,cancel)?;
        a.check(dest)?;if first_managed_root(&a,source,media_root)?!=root{return Err("Initial media root changed".into())}
        let mut stage=crate::folder::stage_native_managed_media(&root,library,scan,&HashMap::new(),HashSet::new(),cancel,|phase,x,y|progress(phase,x,y))?;
        let result=(||{
            a.check(dest)?;
            let (specs,omitted)=scan_track_specs(&stage.scan,false,cancel)?;
            let mut report=if specs.is_empty(){json!({"added":0,"sha256":expected_sha,"no_op":true,"mode":"native-copy-organized","media_copied":false,"tracks":0,"batch":null,"copied_bytes":0})}
            else{
                if cancel.load(Ordering::Relaxed){return Err("Initial managed import cancelled".into())}
                let mut report=edit_native_candidate_authority(dest,expected_sha,None,NativeEdit::AppendTracks{tracks:specs},Some(&mut stage),Some(&a),cancel)?;
                report["batch"]=json!(stage.batch_path());report["copied_bytes"]=json!(stage.copies.iter().map(|e|e.size).sum::<u64>());report
            };
            add_scan_report(&mut report,&stage.scan,&omitted,stage.duplicate_bytes);Ok(report)
        })();
        match result{
            Ok(report)=>Ok(report),
            Err(e)=>if a.check(dest).is_ok(){
                if let Err(recovery)=stage.rollback(){Err(format!("{e}; {recovery}; originaux intacts"))}else{Err(e)}
            }else{stage.retain();Err(format!("{e}; initial native revision uncertain, managed copies retained for recovery at {:?}",stage.batch_path()))}
        }
    })();
    drop(guard);if fs::symlink_metadata(&lock).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==(lm.dev(),lm.ino())){let _=fs::remove_file(&lock);}
    result
}

/// Explicit managed additions. Only a hash-owned native ITL may publish a
/// staged verified copy. Origins, unrelated media and unknown batches are
/// never replaced/deleted. Commit writes native track references and an
/// immutable copy-provenance ledger bound to the current owner marker.
pub fn append_native_managed(dest:&Path,expected_sha:&str,paths:&[std::path::PathBuf],recursive:bool,media_root:&Path,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(&str,usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    let (revision,state)=checked_owned_snapshot(dest,expected_sha,cancel)?;
    if recursive&&paths.len()!=1{return Err("Choose one recursive folder".into())}
    let root=managed_root_checked(&revision.source,paths,media_root)?;
    let library=revision.projection["Library Persistent ID"].as_str().ok_or("Missing native library ID")?;
    let mut known_hashes=HashMap::new();let mut batches=HashSet::new();
    if let Some(ledger)=&state.ledger{for proof in &ledger.entries{
        let path=checked_local_copy_uri(&proof.copy_uri)?;let batch=crate::folder::native_batch_path(&path,library).ok_or("Invalid existing managed path")?;
        if !fs::symlink_metadata(&batch).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()){return Err("Existing managed batch is missing or unsafe; review required".into())}
        if batch.starts_with(root.join(crate::folder::NATIVE_COPY_LAYOUT).join(library)){batches.insert(batch);}
        known_hashes.insert(proof.sha256.clone(),path);
    }}
    let known=known_native_references(&revision.projection)?;
    let selected=crate::folder::expand_native_paths(paths,cancel)?;
    let (files,verified)=select_nonmanaged_origins(selected.files,state.ledger.as_ref(),cancel)?;
    let mut scan=if files.is_empty(){empty_native_scan()}else{crate::folder::scan_files_with_known(&files,cancel,&known,|a,b|progress("scan",a,b))?};
    scan.other_unscanned_files+=selected.other_unscanned_files;scan.ignored+=selected.other_unscanned_files;
    // Refuse unsupported native metadata/codec before creating any copy.
    let _=scan_track_specs(&scan,false,cancel)?;
    let (after_scan,_)=checked_owned_snapshot(dest,expected_sha,cancel)?;
    if after_scan.marker_sha256!=revision.marker_sha256{return Err("Native ownership changed during scan".into())}
    let mut stage=crate::folder::stage_native_managed_media(&root,library,scan,&known_hashes,batches,cancel,|phase,a,b|progress(phase,a,b))?;
    let result=(||->Result<Value,String>{
        let (current,_)=checked_owned_snapshot(dest,expected_sha,cancel)?;
        if current.marker_sha256!=revision.marker_sha256{return Err("Native ownership changed while media copies were staged".into())}
        let (specs,omitted)=scan_track_specs(&stage.scan,false,cancel)?;
        let mut report=if specs.is_empty(){json!({"added":0,"sha256":expected_sha,"no_op":true,"mode":"native-copy-organized","media_copied":false,"tracks":known.len(),"batch":null,"copied_bytes":0})}
            else{if cancel.load(Ordering::Relaxed){return Err("Ajout ITL annulé avant publication".into())}
                let mut report=edit_native_candidate_inner(dest,expected_sha,Some(&revision.marker_sha256),NativeEdit::AppendTracks{tracks:specs},Some(&mut stage),cancel)?;
                report["batch"]=json!(stage.batch_path());report["copied_bytes"]=json!(stage.copies.iter().map(|e|e.size).sum::<u64>());report};
        add_scan_report(&mut report,&stage.scan,&omitted,verified+stage.duplicate_bytes);Ok(report)
    })();
    match result{
        Ok(report)=>Ok(report),
        Err(e)=>{
            // Roll back our media only when exact previous native authority
            // (both ITL hash and ownership marker including provenance) is
            // still confirmed. Unknown/committed/crashed revisions retain
            // all copied bytes for recovery, never delete referenced files.
            if owned_native_revision(dest).is_ok_and(|v|v.sha256==revision.sha256&&v.marker_sha256==revision.marker_sha256){
                if let Err(recovery)=stage.rollback(){return Err(format!("{e}; {recovery}; originaux intacts"))}Err(e)
            }else{stage.retain();Err(format!("{e}; native revision uncertain, managed copies retained for recovery at {:?}; originaux intacts",stage.batch_path()))}
        }
    }
}

#[cfg(test)]
mod native_managed_commit_tests{
    use super::*;use std::{path::PathBuf,sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}}};
    struct Lab{root:PathBuf,library:PathBuf,media:PathBuf,source:PathBuf,old:Vec<u8>,marker:Vec<u8>,sha:String}
    impl Lab{
        fn new()->Self{
            let root=std::env::temp_dir().join(format!("native-managed-commit-{}-{:016x}",std::process::id(),Pids::new().unwrap().create().unwrap()));fs::create_dir(&root).unwrap();
            let library=root.join("library").join("Music.itl");let media=root.join("media");let originals=root.join("originals");fs::create_dir(&originals).unwrap();
            fs::write(originals.join("old.flac"),include_bytes!("../tests/fixtures/synthetic-silence.flac")).unwrap();
            create_empty_at(&library).unwrap();fill_owned_default(&originals,&library,&AtomicBool::new(false),|_,_|{}).unwrap();
            let source=originals.join("new.mp3");fs::write(&source,include_bytes!("../tests/fixtures/synthetic-silence.mp3")).unwrap();
            let old=fs::read(&library).unwrap();let marker=fs::read(edit_marker(&library).unwrap()).unwrap();let sha=native_sha(&old);Self{root,library,media,source,old,marker,sha}
        }
        fn unchanged(&self){assert_eq!(fs::read(&self.library).unwrap(),self.old);assert_eq!(fs::read(edit_marker(&self.library).unwrap()).unwrap(),self.marker);assert_eq!(fs::read(&self.source).unwrap(),include_bytes!("../tests/fixtures/synthetic-silence.mp3"));}
    }
    impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.root);}}
    #[test]
    fn actual_published_batch_cancellation_rolls_back_if_old_authority_exact(){
        let lab=Lab::new();let c=Arc::new(AtomicBool::new(false));let cc=c.clone();COPY_AFTER_PUBLISH_HOOK.with(|h|*h.borrow_mut()=Some(Box::new(move |_|cc.store(true,Ordering::Relaxed))));
        let err=append_native_managed(&lab.library,&lab.sha,&[lab.source.clone()],false,&lab.media,&c,|_,_,_|{}).unwrap_err();assert!(err.contains("annulé"),"{err}");lab.unchanged();assert!(!lab.media.exists(),"published own verified batch withdrawn");
    }
    #[test]
    fn changed_published_batch_retained_and_next_operation_refuses_orphan(){
        let lab=Lab::new();let captured=Arc::new(Mutex::new(None::<PathBuf>));let path=captured.clone();
        COPY_AFTER_PUBLISH_HOOK.with(|h|*h.borrow_mut()=Some(Box::new(move |batch|{fs::write(batch.join("unrelated.txt"),b"must retain external file").unwrap();*path.lock().unwrap()=Some(batch.to_owned());})));
        let err=append_native_managed(&lab.library,&lab.sha,&[lab.source.clone()],false,&lab.media,&AtomicBool::new(false),|_,_,_|{}).unwrap_err();assert!(err.contains("retained"),"{err}");lab.unchanged();let batch=captured.lock().unwrap().clone().unwrap();assert_eq!(fs::read(batch.join("unrelated.txt")).unwrap(),b"must retain external file");
        let again=append_native_managed(&lab.library,&lab.sha,&[lab.source.clone()],false,&lab.media,&AtomicBool::new(false),|_,_,_|{}).unwrap_err();assert!(again.contains("Unknown managed ITL batch"),"{again}");lab.unchanged();assert!(batch.exists());
    }
    #[test]
    fn external_owner_change_after_publish_retains_batch_for_review(){
        let lab=Lab::new();let mark=edit_marker(&lab.library).unwrap();let captured=Arc::new(Mutex::new(None::<PathBuf>));let path=captured.clone();let edit=mark.clone();
        COPY_AFTER_PUBLISH_HOOK.with(|h|*h.borrow_mut()=Some(Box::new(move |batch|{fs::write(&edit,b"external marker change").unwrap();*path.lock().unwrap()=Some(batch.to_owned());})));
        let err=append_native_managed(&lab.library,&lab.sha,&[lab.source.clone()],false,&lab.media,&AtomicBool::new(false),|_,_,_|{}).unwrap_err();assert!(err.contains("revision uncertain"),"{err}");assert_eq!(fs::read(&lab.library).unwrap(),lab.old);assert_eq!(fs::read(&mark).unwrap(),b"external marker change");assert!(!is_native_editable(&lab.library));assert!(captured.lock().unwrap().as_ref().unwrap().exists());
    }
    #[test]
    fn first_managed_post_publish_cancel_restores_empty_and_withdraws_exact_artifacts(){
        let lab=Lab::new();let lib=lab.root.join("empty").join("Music.itl");create_empty_at(&lib).unwrap();
        let old=fs::read(&lib).unwrap();let sha=native_sha(&old);let oldmark=fs::read(marker(&lib)).unwrap();let names=||{let mut p=fs::read_dir(lib.parent().unwrap()).unwrap().map(|e|e.unwrap().file_name()).collect::<Vec<_>>();p.sort();p};let files=names();
        let c=Arc::new(AtomicBool::new(false));let cc=c.clone();COPY_AFTER_PUBLISH_HOOK.with(|h|*h.borrow_mut()=Some(Box::new(move |_|cc.store(true,Ordering::Relaxed))));
        let e=fill_owned_managed_default_observed(lab.source.parent().unwrap(),&lib,&sha,&lab.media,&c,|_,_,_|{},|_|Ok(())).unwrap_err();
        assert!(e.contains("annulé"),"{e}");
        assert_eq!(fs::read(&lib).unwrap(),old);assert_eq!(fs::read(marker(&lib)).unwrap(),oldmark);assert_eq!(names(),files);assert!(!lab.media.exists());assert!(!is_native_editable(&lib));
    }
    #[test]
    fn first_managed_changed_empty_owner_retains_batch_but_grants_no_edit(){
        let lab=Lab::new();let lib=lab.root.join("empty").join("Music.itl");create_empty_at(&lib).unwrap();
        let old=fs::read(&lib).unwrap();let sha=native_sha(&old);let mark=marker(&lib);
        let changed=mark.clone();let captured=Arc::new(Mutex::new(None::<PathBuf>));let path=captured.clone();
        COPY_AFTER_PUBLISH_HOOK.with(|h|*h.borrow_mut()=Some(Box::new(move |batch|{fs::write(&changed,b"external authority mutation").unwrap();*path.lock().unwrap()=Some(batch.to_owned());})));
        let e=fill_owned_managed_default_observed(lab.source.parent().unwrap(),&lib,&sha,&lab.media,&AtomicBool::new(false),|_,_,_|{},|_|Ok(())).unwrap_err();
        assert!(e.contains("uncertain"),"{e}");assert_eq!(fs::read(&lib).unwrap(),old);assert_eq!(fs::read(&mark).unwrap(),b"external authority mutation");assert!(!edit_marker(&lib).unwrap().exists());assert!(!is_native_editable(&lib));assert!(captured.lock().unwrap().as_ref().unwrap().exists());
    }

    #[test]
    fn native_undo_mid_swap_cancel_rolls_back_exactly(){
        let lab=Lab::new();let r=edit_native_candidate(&lab.library,&lab.sha,NativeEdit::CreatePlaylist{name:"Fiction".into(),members:vec![]}).unwrap();assert_eq!(r["undo_available"],true);
        let sha=r["sha256"].as_str().unwrap();let old=fs::read(&lab.library).unwrap();let mark=edit_marker(&lab.library).unwrap();let oldmark=fs::read(&mark).unwrap();
        let preview=preview_native_undo(&lab.library,sha).unwrap();let token=preview["review_token"].as_str().unwrap();let c=Arc::new(AtomicBool::new(false));let cc=c.clone();
        UNDO_AFTER_ITL_EXCHANGE.with(|h|*h.borrow_mut()=Some(Box::new(move |_|cc.store(true,Ordering::Relaxed))));
        assert!(apply_reviewed_native_undo(&lab.library,sha,token,true,&c).is_err());
        assert_eq!(fs::read(&lab.library).unwrap(),old);assert_eq!(fs::read(&mark).unwrap(),oldmark);assert!(preview_native_undo(&lab.library,sha).is_ok());
        assert_eq!(fs::read(&lab.source).unwrap(),include_bytes!("../tests/fixtures/synthetic-silence.mp3"));
    }
    #[test]
    fn native_undo_mid_swap_foreign_marker_preserves_exact_current_and_external_data(){
        let lab=Lab::new();let r=edit_native_candidate(&lab.library,&lab.sha,NativeEdit::CreatePlaylist{name:"Fiction".into(),members:vec![]}).unwrap();assert_eq!(r["undo_available"],true);
        let sha=r["sha256"].as_str().unwrap();let current=fs::read(&lab.library).unwrap();let mark=edit_marker(&lab.library).unwrap();
        let preview=preview_native_undo(&lab.library,sha).unwrap();
        UNDO_AFTER_ITL_EXCHANGE.with(|h|*h.borrow_mut()=Some(Box::new(move |path|fs::write(path,b"external owner").unwrap())));
        assert!(apply_reviewed_native_undo(&lab.library,sha,preview["review_token"].as_str().unwrap(),true,&AtomicBool::new(false)).is_err());
        assert_eq!(fs::read(&lab.library).unwrap(),current);assert_eq!(fs::read(&mark).unwrap(),b"external owner");assert!(!is_native_editable(&lab.library));assert!(preview_native_undo(&lab.library,sha).is_err());
        assert_eq!(fs::read(&lab.source).unwrap(),include_bytes!("../tests/fixtures/synthetic-silence.mp3"));
    }

    #[test]
    fn native_undo_receipt_binding_failure_is_saved_edit_without_false_grant(){
        use std::os::fd::AsRawFd;
        let lab=Lab::new();
        UNDO_BEFORE_RECEIPT_BIND.with(|h|*h.borrow_mut()=Some(Box::new(move |mark|{
            let file=fs::File::open(mark).unwrap();let sentinel=b"foreign receipt binding";
            assert_eq!(unsafe{libc::fsetxattr(file.as_raw_fd(),UNDO_RECEIPT_XATTR.as_ptr().cast(),sentinel.as_ptr().cast(),sentinel.len(),libc::XATTR_CREATE)},0);
        })));
        let r=edit_native_candidate(&lab.library,&lab.sha,NativeEdit::CreatePlaylist{name:"Fiction saved".into(),members:vec![]}).unwrap();
        assert_eq!(r["undo_available"],false);assert!(r["undo_warning"].as_str().is_some());assert!(is_native_editable(&lab.library));
        let sha=r["sha256"].as_str().unwrap();assert!(preview_native_undo(&lab.library,sha).is_err());
        assert!(!undo_receipt_path(&lab.library,sha).unwrap().exists());
        assert_eq!(fs::read(r["backup"].as_str().unwrap()).unwrap(),lab.old);assert_eq!(fs::read(r["previous_marker_backup"].as_str().unwrap()).unwrap(),lab.marker);
        assert!(crate::itl::import_experimental(&lab.library).unwrap()["Playlists"].as_array().unwrap().iter().any(|v|v["Name"]=="Fiction saved"));
        let f=fs::File::open(edit_marker(&lab.library).unwrap()).unwrap();let mut bytes=[0u8;64];let n=unsafe{libc::fgetxattr(f.as_raw_fd(),UNDO_RECEIPT_XATTR.as_ptr().cast(),bytes.as_mut_ptr().cast(),bytes.len())};
        assert_eq!(&bytes[..n as usize],b"foreign receipt binding");
    }

}
