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
impl Interns{fn id(&mut self,kind:u32,v:&str)->u32{let m=self.0.entry(kind).or_default();let n=m.len() as u32+1;*m.entry(v.to_owned()).or_insert(n)}}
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
    let mut fields=vec![];
    for (k,v) in [(2,spec.name.as_str()),(4,&spec.artist),(3,&spec.album),(6,fmt.kind),(5,&spec.genre),(0x1b,&spec.album_artist),(0xc,&spec.composer),(8,&spec.comments)]{
        if !v.is_empty(){fields.push(text(k,interns.id(k,v),v,false))}
    }
    fields.push(text(0xd,1,&spec.native_path,false));fields.push(text(0xb,2,&spec.location,true));
    let mut b=master(b"mith",756,(756+fields.iter().map(Vec::len).sum::<usize>()) as u32);
    put(&mut b,12,fields.len() as u32);put(&mut b,16,id);put(&mut b,20,1);
    for (o,v) in [(24,if fmt.aac{0}else{0x10000}),(32,date),(36,spec.size),(40,spec.duration),(80,fmt.tag),(92,u32::MAX),(120,spec.date_added.unwrap_or(date)),(144,0xffff0000),(152,(spec.sample_rate as f32).to_bits()),(200,if fmt.aac{0x100}else{0}),(220,album),(240,if spec.format=="alac"{0}else if fmt.aac{0x400}else{0x210}),(244,0x15d20),(256,if spec.format=="alac"{0}else if fmt.aac{0x378}else{0x450}),(260,fmt.flags),(288,if fmt.aac{0}else{0x73ea}),(296,if spec.format=="alac"{0x102}else if fmt.aac{0x100}else{0x10000}),(324,spec.size),(332,0x80808080),(336,0x8080),(476,if fmt.aac{0x100}else{0}),(480,artist),(500,secondary),(520,if spec.format=="alac"{0}else{0x20000}),(628,1),(736,0x10000),(76,spec.play_count)]{put(&mut b,o,v)}
    put16(&mut b,44,spec.track);put16(&mut b,48,spec.track_count);put16(&mut b,52,spec.year);put16(&mut b,56,spec.bitrate);put16(&mut b,104,spec.disc);put16(&mut b,106,spec.disc_count);
    b[108]=spec.rating;put64(&mut b,128,pid);b[140..144].copy_from_slice(&fmt.code);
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
    let mut assigned=Vec::with_capacity(spec.tracks.len());
    for t in &spec.tracks{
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
    let mut albums:BTreeMap<(String,String),(u32,u64)>=BTreeMap::new();let mut artists:BTreeMap<String,(u32,u64)>=BTreeMap::new();
    for t in &spec.tracks{
        let album_artist=if t.album_artist.is_empty(){&t.artist}else{&t.album_artist};
        let k=(t.album.clone(),album_artist.clone());
        if !albums.contains_key(&k){albums.insert(k,(next(),pids.create()?));}
        if !artists.contains_key(&t.artist){artists.insert(t.artist.clone(),(next(),pids.create()?));}
    }
    let mut interns=Interns::default();
    let mut album_section=master(b"mlah",92,albums.len() as u32);put(&mut album_section,12,1);
    for ((name,artist),(id,pid)) in &albums{
        album_section.extend(association(b"miah",88,*id,*pid,vec![text(0x12c,interns.id(0x12c,name),name,false),text(0x12d,interns.id(0x12d,artist),artist,false)],0x10002));
    }
    let mut artist_section=master(b"mlih",100,artists.len() as u32);
    for (name,(id,pid)) in &artists{artist_section.extend(association(b"miih",100,*id,*pid,vec![text(0x190,interns.id(0x190,name),name,false)],2));}
    let mut track_section=master(b"mlth",92,spec.tracks.len() as u32);
    let mut track_report=Vec::new();
    for (t,pid) in spec.tracks.iter().zip(assigned){
        let k=(t.album.clone(),if t.album_artist.is_empty(){t.artist.clone()}else{t.album_artist.clone()});
        let id=track_ids[&t.source_id];let secondary=next();
        track_section.extend(track(t,id,pid,albums[&k].0,artists[&t.artist].0,secondary,date,&mut interns)?);
        track_report.push(json!({"source_id":t.source_id,"track_id":id,"persistent_id":format!("{pid:016X}"),"location":t.location}));
    }
    let mut lists=master(b"mlph",92,(SYSTEM.len()+spec.playlists.len()) as u32);
    let mut playlist_report=Vec::new();
    for (i,(number,title,flags,dist,intern)) in SYSTEM.iter().enumerate(){
        let mut items=vec![];
        if i<3{for t in &spec.tracks{items.push(occurrence(track_ids[&t.source_id],next(),pids.create()?));}}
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
    let (bytes,report)=build_candidate(spec)?;
    let parent=dest.parent().unwrap_or(Path::new("."));
    if fs::symlink_metadata(dest).is_ok(){return Err("New ITL output already exists; no overwrite".into())}
    let mut pids=Pids::new()?;let stage=parent.join(format!(".wapititune-constructor-{:016x}.itl",pids.create()?));
    let result=(||{
        let mut f=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&stage).map_err(|e|e.to_string())?;
        f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
        let parsed=crate::itl::import_experimental(&stage)?;
        verify_projection(spec,&report,&parsed)?;
        if cancel.load(Ordering::Relaxed){return Err("Construction cancelled; no ITL published".into())}
        fs::hard_link(&stage,dest).map_err(|e|e.to_string())?;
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
        if row["Persistent ID"]!=r["persistent_id"]||!same_reference(&row["Location"],&t.location)||row["Name"]!=t.name||row["Size"]!=t.size||row["Total Time"]!=t.duration {
            return Err(format!("Read-back track identity/location/name/size/duration differs (source ID {})",t.source_id))
        }
    }
    for r in report["playlists"].as_array().ok_or("Missing list report")?{
        let row=parsed["Playlists"].as_array().ok_or("Missing parsed playlists")?.iter().find(|p|p["Playlist Persistent ID"]==r["persistent_id"]).ok_or("Generated playlist ID missing")?;
        let members=row["Playlist Items"].as_array().ok_or("No parsed membership")?.iter().map(|v|v["Track ID"].clone()).collect::<Vec<_>>();
        if row["Name"]!=r["name"]||json!(members)!=r["members"]{return Err("Generated playlist differs".into())}
    }
    Ok(())
}

/// Folder scan to a new, experimental ITL, preserving external references.
pub fn scan_to_new_itl(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    scan_to_new_itl_inner(source,dest,None,false,cancel,progress)
}
fn scan_to_new_itl_inner(source:&Path,dest:&Path,library_pid:Option<String>,owned_empty:bool,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if dest.extension().and_then(|v|v.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("itl"){return Err("Choose a new .itl file".into())}
    if fs::symlink_metadata(dest).is_ok(){return Err("Choose a new file; existing library will not be overwritten".into())}
    let parent=dest.parent().ok_or("Missing ITL destination folder")?.canonicalize().map_err(|e|e.to_string())?;
    let source=source.canonicalize().map_err(|e|e.to_string())?;
    if source.starts_with(&parent){return Err("Choose music outside the management directory".into())}
    if !owned_empty && parent.starts_with(&source) && fs::read_dir(&parent).map_err(|e|e.to_string())?.next().is_some(){
        return Err("When scanning the parent music directory, the new management directory must be empty".into())
    }
    let scan=crate::folder::scan(&source,cancel,|a,b|progress(a,b))?;
    if cancel.load(Ordering::Relaxed){return Err("Scan cancelled; no ITL created".into())}
    let rows=scan.library["Tracks"].as_object().ok_or("Missing scanned tracks")?;
    let mut counts=BTreeMap::<String,usize>::new();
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
        // Lofty reports container types, not the specific MP4/Ogg codec.
        // The M4A/Ogg labels are intentionally generic reference metadata.
        let fmt=match (kind.as_str(),ext.as_str()){
            ("Mpeg","mp3")=>"mp3",("Flac","flac")=>"flac",
            ("Mp4","m4a"|"mp4"|"m4b") if row["RockDock MP4 Codec"]=="AAC"=>"aac",
            ("Mp4","m4a"|"mp4"|"m4b") if row["RockDock MP4 Codec"]=="ALAC"=>"alac",
            ("Wav","wav")=>"wav",("Vorbis","ogg"|"oga")=>"vorbis",
            ("Opus","opus"|"ogg"|"oga")=>"opus",("Aiff","aiff"|"aif"|"aifc")=>"aiff",
            _=>{*counts.entry(format!("{kind}/{ext}/{}",row["RockDock MP4 Codec"].as_str().unwrap_or("?"))).or_default()+=1;continue}
        };
        if number("Size")>u32::MAX as u64||number("Total Time")>u32::MAX as u64||number("Track ID")>u32::MAX as u64{
            *counts.entry("metadata exceeds native field capacity".into()).or_default()+=1;continue
        }
        for k in row.as_object().ok_or("Invalid scan row")?.keys(){
            if !represented.contains(&k.as_str())&&!k.starts_with("RockDock "){*omitted_fields.entry(k.clone()).or_default()+=1;}
        }
        tracks.push(TrackSpec{source_id:number("Track ID") as u32,persistent_id:row["Persistent ID"].as_str().map(str::to_owned),
            name:field("Name"),artist:field("Artist"),album:field("Album"),album_artist:field("Album Artist"),genre:field("Genre"),composer:field("Composer"),comments:field("Comments"),
            location:loc,native_path:path.to_str().ok_or("Non-UTF8 media path is not yet supported by this ITL writer")?.to_owned(),format:fmt.into(),size:number("Size") as u32,duration:number("Total Time") as u32,
            year:u16::try_from(number("Year")).unwrap_or(0),track:u16::try_from(number("Track Number")).unwrap_or(0),track_count:u16::try_from(number("Track Count")).unwrap_or(0),
            disc:u16::try_from(number("Disc Number")).unwrap_or(0),disc_count:u16::try_from(number("Disc Count")).unwrap_or(0),bitrate:u16::try_from(number("Bit Rate")).unwrap_or(0),sample_rate:number("Sample Rate") as u32,
            play_count:number("Play Count") as u32,rating:number("Rating") as u8,date_added:None});
    }
    if !counts.is_empty(){return Err(format!("{} tracks scanned; no ITL written because these formats/fields are unverified: {}",scan.imported,json!(counts)))}
    if tracks.is_empty(){return Err("No recognized media; no ITL created".into())}
    let management_uri=format!("{}/",crate::media_map::uri(&parent).replacen("file:///","file://localhost/",1).trim_end_matches('/'));
    let spec=LibrarySpec{name:if owned_empty{"Wapititune Library".into()}else{dest.file_stem().and_then(|v|v.to_str()).unwrap_or("Wapititune Preview").into()},library_persistent_id:library_pid,management_uri,tracks,playlists:vec![]};
    let mut report=write_new_candidate_cancellable(&spec,dest,cancel)?;
    report["scan"]=json!({"imported":scan.imported,"ignored":scan.ignored,"warning_count":scan.warnings.len(),"omitted_metadata_fields":omitted_fields,"complete_metadata_fidelity":false});
    Ok(report)
}


/// Default OOBE path. Create the directory only after confirmation; if the
/// operation fails remove only empty directories that this operation created.
pub fn scan_to_default_itl(source:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<(std::path::PathBuf,Value),String>{
    let dest=crate::itunes_folder::default_itl_path()?;
    if is_owned_empty(&dest){fill_owned_default(source,&dest,cancel,progress).map(|v|(dest,v))}
    else{scan_to_default_path(source,&dest,cancel,progress).map(|v|(dest,v))}
}
pub fn scan_to_default_path(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    if cancel.load(Ordering::Relaxed){return Err("Scan cancelled; no folder created".into())}
    let folder=dest.parent().ok_or("Missing default folder")?;
    if fs::symlink_metadata(dest).is_ok(){return Err("Existing default library; open it or choose another location".into())}
    let mut created=Vec::new();
    let result=(||{
        prepare_default_folder(folder,&mut created)?;
        scan_to_new_itl(source,dest,cancel,progress)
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
        Ok(dest.clone())
    })();
    if result.is_err()&&!dest.exists(){for p in created.iter().rev(){let _=fs::remove_dir(p);}}
    result
}
/// Only an exact Wapititune-owned empty candidate may be filled. Keep the
/// displaced original as a separately named backup. Linux atomic exchange
/// means even a concurrent external replacement is never silently destroyed.
pub fn fill_owned_default(source:&Path,dest:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::{ffi::CString,os::unix::ffi::OsStrExt,sync::atomic::Ordering};
    let pid=owned_empty_pid(dest)?;let old_hash=file_hash(dest)?;
    let mut ids=Pids::new()?;
    let token=ids.create()?;
    let candidate=dest.with_file_name(format!(".wapititune-initial-fill-{token:016x}.itl"));
    let lock=dest.with_file_name(".wapititune-initial-fill.lock");
    let _guard=fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&lock).map_err(|_|"Another initial import is in progress")?;
    let result=(||{
        let report=scan_to_new_itl_inner(source,&candidate,Some(pid.clone()),true,cancel,progress)?;
        if cancel.load(Ordering::Relaxed){return Err("Import cancelled; initial library intact".into())}
        if owned_empty_pid(dest)?!=pid||file_hash(dest)?!=old_hash{return Err("Initial library changed; candidate not installed".into())}
        let a=CString::new(candidate.as_os_str().as_bytes()).map_err(|_|"Invalid destination")?;
        let b=CString::new(dest.as_os_str().as_bytes()).map_err(|_|"Invalid destination")?;
        let exchange=||if unsafe{libc::renameat2(libc::AT_FDCWD,a.as_ptr(),libc::AT_FDCWD,b.as_ptr(),libc::RENAME_EXCHANGE)}==0{Ok(())}else{Err(std::io::Error::last_os_error().to_string())};
        exchange()?;
        if file_hash(&candidate).ok().as_deref()!=Some(old_hash.as_str()){
            exchange().map_err(|e|format!("Unexpected concurrent change; recover both files: {e}"))?;
            return Err("Initial library changed concurrently; original restored".into())
        }
        // The original survives at the unique hidden candidate path. No
        // deletion is attempted after a successful exchange.
        let _=fs::remove_file(marker(dest));
        fs::File::open(dest.parent().ok_or("Missing parent")?).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;
        Ok(report)
    })();
    let _=fs::remove_file(&lock);
    if result.is_err(){
        // Avoid deleting the displaced original on an ambiguous exchange.
        if file_hash(dest).ok().as_deref()==Some(old_hash.as_str()){let _=fs::remove_file(&candidate);}
    }
    result
}
