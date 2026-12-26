// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit local media-file replacement transactions. Ordinary library/tag
//! edits remain catalogue/ITL operations. No external media/device access.
//! Keep unrelated tag frames/blocks and the complete media tail verbatim.
mod flac_text;
mod mp3_text;
use lofty::{
    config::ParseOptions, file::{AudioFile,FileType,TaggedFileExt},
    picture::{Picture,PictureInformation,PictureType}, probe::Probe, tag::{Accessor,ItemKey,TagType},
};
use serde::Serialize;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{
    ffi::{CString,OsStr}, fs::{self,File,Metadata,OpenOptions},
    io::{self,BufReader,Read,Seek,SeekFrom,Write},
    os::{fd::{AsRawFd,FromRawFd},unix::{ffi::OsStrExt,fs::{MetadataExt,OpenOptionsExt}}},
    path::{Path,PathBuf}, process::{Command,Stdio}, sync::atomic::{AtomicBool,Ordering}, time::{Duration,Instant},
};
const ART_MAX:usize=8*1024*1024;
const TAG_MAX:usize=32*1024*1024;
const MEDIA_MAX:u64=2*1024*1024*1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct Stamp{dev:u64,ino:u64,nlink:u64,mode:u32,uid:u32,gid:u32,size:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64}
impl Stamp{
    fn of(m:&Metadata)->Self{Self{dev:m.dev(),ino:m.ino(),nlink:m.nlink(),mode:m.mode(),uid:m.uid(),gid:m.gid(),size:m.len(),mtime:m.mtime(),mtime_ns:m.mtime_nsec(),ctime:m.ctime(),ctime_ns:m.ctime_nsec()}}
    fn identity(&self,other:&Self)->bool{self.dev==other.dev&&self.ino==other.ino}
    fn same_except_ctime(&self,other:&Self)->bool{
        self.identity(other)&&self.nlink==other.nlink&&self.mode==other.mode&&self.uid==other.uid&&self.gid==other.gid&&self.size==other.size&&self.mtime==other.mtime&&self.mtime_ns==other.mtime_ns
    }
}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn c(s:&OsStr)->Result<CString,String>{CString::new(s.as_bytes()).map_err(|_|"NUL in file name".into())}
fn stamp(f:&File)->Result<Stamp,String>{f.metadata().map(|m|Stamp::of(&m)).map_err(err)}
fn owned_regular(f:&File)->Result<Stamp,String>{
    let m=f.metadata().map_err(err)?;let s=Stamp::of(&m);
    if !m.is_file()||s.uid!=unsafe{libc::geteuid()}||s.nlink!=1||s.mode&0o7000!=0||s.mode&0o200==0||s.size>MEDIA_MAX{
        return Err("Only owned writable regular single-link files, no special mode bits, up to 2 GiB are supported".into());
    }
    let attrs=unsafe{libc::flistxattr(f.as_raw_fd(),std::ptr::null_mut(),0)};
    if attrs!=0{return Err("Extended attributes, ACLs or unavailable xattr inspection: source not changed".into())}
    Ok(s)
}
fn regular_read(path:&Path)->Result<File,String>{
    if !path.is_absolute()||path.canonicalize().ok().as_deref()!=Some(path){return Err("Absolute canonical local regular file path required; symlinks are refused".into())}
    let f=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).map_err(err)?;
    if !f.metadata().map_err(err)?.is_file(){return Err("Regular local file required".into())}Ok(f)
}
fn openat(dir:&File,name:&OsStr,flags:i32,mode:u32)->Result<File,String>{
    let n=c(name)?;let raw=unsafe{libc::openat(dir.as_raw_fd(),n.as_ptr(),flags|libc::O_CLOEXEC|libc::O_NOFOLLOW|libc::O_NONBLOCK,mode as libc::mode_t)};
    if raw<0{return Err(err(io::Error::last_os_error()))}Ok(unsafe{File::from_raw_fd(raw)})
}
fn rename_exchange(dir:&File,a:&OsStr,b:&OsStr)->Result<(),String>{
    let a=c(a)?;let b=c(b)?;
    let result=unsafe{libc::syscall(libc::SYS_renameat2,dir.as_raw_fd(),a.as_ptr(),dir.as_raw_fd(),b.as_ptr(),libc::RENAME_EXCHANGE)};
    if result!=0{return Err(format!("Atomic file exchange unavailable/refused: {}",io::Error::last_os_error()))}Ok(())
}
fn unlink_owned(dir:&File,name:&OsStr,expected:&Stamp){
    if let Ok(f)=openat(dir,name,libc::O_RDONLY,0){
        if stamp(&f).is_ok_and(|s|s.identity(expected)){
            if let Ok(n)=c(name){unsafe{libc::unlinkat(dir.as_raw_fd(),n.as_ptr(),0)};}
        }
    }
}
fn sha_at(f:&mut File,at:u64)->Result<String,String>{
    f.seek(SeekFrom::Start(at)).map_err(err)?;
    let mut h=Sha256::new();let mut buf=[0;65536];
    loop {let n=f.read(&mut buf).map_err(err)?;if n==0{break}h.update(&buf[..n])}
    Ok(format!("{:x}",h.finalize()))
}
fn sha_at_checked(f:&mut File,at:u64,cancel:&AtomicBool)->Result<String,String>{
    f.seek(SeekFrom::Start(at)).map_err(err)?;
    let mut h=Sha256::new();let mut buf=[0;65536];
    loop{cancelled(cancel)?;let n=f.read(&mut buf).map_err(err)?;if n==0{break}h.update(&buf[..n])}
    Ok(format!("{:x}",h.finalize()))
}
fn sha(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
enum Format{Mp3,Flac}
impl Format{
    fn label(self)->&'static str{match self{Self::Mp3=>"MP3 / ID3v2",Self::Flac=>"FLAC / PICTURE"}}
    fn expected(self)->FileType{match self{Self::Mp3=>FileType::Mpeg,Self::Flac=>FileType::Flac}}
}
fn format(path:&Path)->Result<Format,String>{
    let ext=path.extension().and_then(|s|s.to_str()).ok_or("Unsupported selected format")?;
    if ext.eq_ignore_ascii_case("mp3"){Ok(Format::Mp3)}else if ext.eq_ignore_ascii_case("flac"){Ok(Format::Flac)}else{Err("Explicit file cover editing supports only MP3 and FLAC".into())}
}
#[derive(Debug,Clone,Serialize,PartialEq,Eq)]
struct NativeBinding{source:PathBuf,sha256:String,marker_sha256:String,library_pid:String,track_pid:String,rules_sha256:String}
fn source_from_catalog(catalog:&Path,id:&str)->Result<(PathBuf,Value,Option<NativeBinding>),String>{
    let raw=crate::catalog::track_metadata(catalog,id)?;
    if crate::media_categories::protected(&raw){return Err("Protected media is not supported".into())}
    let path=crate::catalog::decode_local_file_uri(raw["Location"].as_str().ok_or("No selected local media location")?)?;
    let meta=crate::catalog::library_metadata(catalog)?;
    let direct=meta.as_object().is_some_and(|m|m.keys().any(|key|key.starts_with("Wapititune Direct ")))
        ||meta["RockDock Import Format"].as_str().is_some_and(|v|v.to_ascii_lowercase().contains("itl"));
    if !direct{return Ok((path,raw,None))}
    // A direct/historical native projection is never a sufficient physical
    // write authorization. Re-open the actual owned library and marker,
    // bind exact revision + identity, and independently map the selected row.
    let source=Path::new(meta["Wapititune Direct ITL Source"].as_str().ok_or("Historical ITL projection: no owned native source for file edit")?);
    let expected=meta["Wapititune Direct Source SHA256"].as_str().ok_or("Direct ITL revision missing; reload owned library")?;
    let rules:Vec<crate::media_map::Rule>=serde_json::from_value(meta["Wapititune Direct Rules"].clone()).map_err(|_|"Direct ITL mapping rules missing or invalid")?;
    let revision=crate::itl_constructor::owned_native_revision(source).map_err(|e|format!("Owned native ITL required for file edit: {e}"))?;
    if revision.source!=source||revision.sha256!=expected{return Err("Direct ITL source or revision changed; reload the owned library before file edit".into())}
    let library_pid=revision.projection["Library Persistent ID"].as_str().ok_or("Owned ITL library PID missing")?;
    if meta["Library Persistent ID"].as_str()!=Some(library_pid){return Err("Direct ITL library identity changed; file not modified".into())}
    let track_pid=raw["Persistent ID"].as_str().ok_or("Selected track PID missing")?;
    let track_id=id.parse::<u64>().map_err(|_|"Selected track ID invalid")?;
    let mut selected=revision.projection["Tracks"].get(id).cloned().ok_or("Selected track no longer exists in actual ITL")?;
    if selected["Track ID"].as_u64()!=Some(track_id)||raw["Track ID"].as_u64()!=Some(track_id)||selected["Persistent ID"].as_str()!=Some(track_pid){return Err("Selected track identity differs from actual ITL; reload before file edit".into())}
    if crate::media_categories::protected(&selected){return Err("Actual ITL indicates protected media".into())}
    // A managed copy is bound to immutable original/copy bytes in the owned
    // schema2 ledger. Editing its embedded tags now would invalidate that
    // provenance; never pretend a per-file backup can also update native
    // authority. Check the authoritative path before any optional mapping.
    if selected["Location"].as_str().and_then(|uri|crate::catalog::decode_local_file_uri(uri).ok()).is_some_and(|p|crate::folder::native_batch_path(&p,library_pid).is_some()){
        return Err("Cette copie organisée est liée à sa preuve SHA-256. La modification physique de sa pochette est indisponible; les fichiers référencés ordinaires restent pris en charge. Aucune modification effectuée.".into())
    }
    let maps=crate::media_map::parse_rules(&rules)?;
    let mut single=serde_json::Map::new();single.insert(id.to_owned(),selected);
    let mut projection=json!({"Tracks":single});
    crate::media_map::apply(&mut projection,&maps)?;
    selected=projection["Tracks"][id].clone();
    let actual=crate::catalog::decode_local_file_uri(selected["Location"].as_str().ok_or("Actual ITL selected track lacks local mapped reference")?)?;
    if actual!=path{return Err("Selected file path differs from actual owned ITL mapping; reload before file edit".into())}
    let binding=NativeBinding{source:revision.source,sha256:revision.sha256,marker_sha256:revision.marker_sha256,library_pid:library_pid.to_owned(),track_pid:track_pid.to_owned(),rules_sha256:sha(&serde_json::to_vec(&rules).map_err(err)?)};
    Ok((path,raw,Some(binding)))
}
fn inspect(f:&mut File,fmt:Format)->Result<lofty::file::TaggedFile,String>{
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    let tagged=Probe::new(BufReader::new(f)).guess_file_type().map_err(err)?.options(ParseOptions::new().read_cover_art(true)).read().map_err(err)?;
    if tagged.file_type()!=fmt.expected(){return Err("File content does not match selected format".into())}
    if tagged.properties().duration().is_zero(){return Err("No valid audio duration".into())}Ok(tagged)
}
fn decode_image(data:&[u8],picture:&Picture)->Result<PictureInformation,String>{
    if data.len()>ART_MAX||data.len()<8{return Err("Artwork must be a PNG/JPEG under 8 MiB".into())}
    let (mut info,codec)=if data.starts_with(b"\x89PNG\r\n\x1a\n"){
        (PictureInformation::from_png(data).map_err(err)?,"png")
    }else if data.starts_with(&[0xff,0xd8,0xff]){
        (PictureInformation::from_jpeg(data).map_err(err)?,"mjpeg")
    }else{return Err("Artwork must be PNG or JPEG".into())};
    if codec=="png"{
        let bit_depth=u32::from(*data.get(24).ok_or("PNG bit depth absent")?);
        let channels=match data.get(25){Some(0|3)=>1,Some(2)=>3,Some(4)=>2,Some(6)=>4,_=>return Err("Unsupported PNG color type".into())};
        info.color_depth=bit_depth*channels;
    }
    if !(1..=4096).contains(&info.width)||!(1..=4096).contains(&info.height)||info.color_depth==0{return Err("Artwork exceeds 4096×4096 or invalid dimensions".into())}
    if !picture.mime_type().is_some_and(|m|m.as_str()==if codec=="png"{"image/png"}else{"image/jpeg"}){return Err("Picture MIME and signature disagree".into())}
    // Require a full decoder to produce one actual pixel; dimensions alone
    // and successful metadata sniffing do not establish image validity.
    let mut child=Command::new("/usr/bin/ffmpeg")
        .args(["-nostdin","-v","error","-xerror","-threads","1","-filter_threads","1","-protocol_whitelist","pipe","-max_pixels","16777216","-f","image2pipe","-c:v",codec,"-i","pipe:0","-frames:v","1","-vf","scale=1:1","-pix_fmt","rgb24","-f","rawvideo","pipe:1"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_|"ffmpeg is required to verify the selected image")?;
    let mut input=child.stdin.take().ok_or("Image decoder input unavailable")?;
    let output=child.stdout.take().ok_or("Image decoder output unavailable")?;
    let bytes=data.to_vec();
    let writer=std::thread::spawn(move||input.write_all(&bytes));
    let reader=std::thread::spawn(move||{let mut data=vec![];output.take(4).read_to_end(&mut data).map(|_|data)});
    let end=Instant::now()+Duration::from_secs(8);
    let status=loop{
        match child.try_wait(){Ok(Some(v))=>break Ok(v),Ok(None)if Instant::now()<end=>std::thread::sleep(Duration::from_millis(10)),
            _=>{let _=child.kill();let _=child.wait();break Err("Image decoder timed out")}}
    };
    let wrote=writer.join().map_err(|_|"Image input worker failed")?;
    let rgb=reader.join().map_err(|_|"Image output worker failed")?.map_err(err)?;
    if !status?.success()||wrote.is_err()||rgb.len()!=3{return Err("Full PNG/JPEG decoding failed; source not changed".into())}Ok(info)
}
struct Cover{bytes:Vec<u8>,pic:Picture,info:PictureInformation,sha:String}
fn load_cover(path:&Path)->Result<Cover,String>{
    let f=regular_read(path)?;let before=stamp(&f)?;
    let mut data=vec![];(&f).take(ART_MAX as u64+1).read_to_end(&mut data).map_err(err)?;
    if stamp(&f)?!=before||data.len()>ART_MAX{return Err("Cover changed during read or exceeds 8 MiB".into())}
    let mut pic=Picture::from_reader(&mut io::Cursor::new(&data)).map_err(err)?;
    pic.set_pic_type(PictureType::CoverFront);
    let info=decode_image(&data,&pic)?;let digest=sha(&data);
    Ok(Cover{bytes:data,pic,info,sha:digest})
}
fn syncsafe(b:&[u8])->Result<usize,String>{
    if b.len()!=4||b.iter().any(|v|*v>=128){return Err("Invalid ID3 syncsafe size".into())}
    Ok(b.iter().fold(0usize,|n,v|(n<<7)|usize::from(*v)))
}
fn syncbytes(n:usize)->Result<[u8;4],String>{
    if n>=1<<28{return Err("ID3 size limit".into())}
    Ok([((n>>21)&127)as u8,((n>>14)&127)as u8,((n>>7)&127)as u8,(n&127)as u8])
}
#[derive(Clone)]
struct TagLayout{prefix:Vec<u8>,tail_at:u64,nonfront:Vec<Vec<u8>>,front_count:usize}
// Preserve all untouched raw frame/block payloads for independent read-back.
fn mp3_layout(f:&mut File,cover:Option<&Cover>)->Result<TagLayout,String>{
    f.seek(SeekFrom::Start(0)).map_err(err)?;let mut h=[0u8;10];f.read_exact(&mut h).map_err(err)?;
    let (version,body,tail)=if &h[..3]==b"ID3"{
        if !matches!(h[3],3|4)||h[4]!=0||h[5]!=0{return Err("Only plain ID3v2.3/v2.4 without special header flags are supported".into())}
        let n=syncsafe(&h[6..10])?;if n>TAG_MAX{return Err("ID3 tag exceeds 32 MiB".into())}
        let mut b=vec![0;n];f.read_exact(&mut b).map_err(err)?;(h[3],b,(10+n)as u64)
    }else{(3,vec![],0)};
    f.seek(SeekFrom::Start(tail)).map_err(err)?;let mut sync=[0u8;2];f.read_exact(&mut sync).map_err(err)?;
    if sync[0]!=0xff||sync[1]&0xe0!=0xe0{return Err("No MPEG audio header after ID3".into())}
    let mut pos=0;let mut nonfront=vec![];let mut front_count=0;let mut new_body=vec![];let mut pad=0;
    while pos<body.len(){
        if body[pos]==0{
            if body[pos..].iter().any(|v|*v!=0){return Err("Unexpected ID3 padding".into())}
            pad=body.len()-pos;break
        }
        let head=body.get(pos..pos+10).ok_or("Truncated ID3 frame")?;
        if !head[..4].iter().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()){return Err("Unknown ID3 frame header".into())}
        let n=if version==4{syncsafe(&head[4..8])?}else{u32::from_be_bytes(head[4..8].try_into().unwrap())as usize};
        let end=pos.checked_add(10+n).filter(|v|*v<=body.len()).ok_or("Truncated ID3 frame body")?;
        let mut front=false;
        if &head[..4]==b"APIC"{
            if head[8]!=0||head[9]!=0||n<4{return Err("Special or malformed APIC frame; no edit".into())}
            let p=&body[pos+10..end];if p[0]>3{return Err("Unknown APIC encoding".into())}
            let mime_end=p[1..].iter().position(|b|*b==0).ok_or("Malformed APIC MIME")?+1;
            let kind=*p.get(mime_end+1).ok_or("APIC type missing")?;front=kind==3;
        }
        if front{front_count+=1}else{nonfront.push(body[pos..end].to_vec());new_body.extend_from_slice(&body[pos..end])}pos=end;
    }
    if let Some(cover)=cover{
        let mime=cover.pic.mime_type().ok_or("Image MIME unavailable")?.as_str();
        let mut p=Vec::with_capacity(cover.bytes.len()+mime.len()+4);p.push(0);p.extend(mime.as_bytes());p.extend([0,3,0]);p.extend(&cover.bytes);
        new_body.extend(b"APIC");new_body.extend(if version==4{syncbytes(p.len())?}else{(p.len()as u32).to_be_bytes()});new_body.extend([0,0]);new_body.extend(p);
    }
    new_body.resize(new_body.len()+pad,0);
    if new_body.len()>TAG_MAX{return Err("Resulting ID3 tag exceeds 32 MiB".into())}
    let mut prefix=vec![b'I',b'D',b'3',version,0,0];prefix.extend(syncbytes(new_body.len())?);prefix.extend(new_body);
    Ok(TagLayout{prefix,tail_at:tail,nonfront,front_count})
}
fn flac_layout(f:&mut File,cover:Option<&Cover>)->Result<TagLayout,String>{
    f.seek(SeekFrom::Start(0)).map_err(err)?;let mut magic=[0;4];f.read_exact(&mut magic).map_err(err)?;
    if &magic!=b"fLaC"{return Err("Native FLAC envelope required".into())}
    let mut nonfront=vec![];let mut front_count=0;let mut blocks:Vec<(u8,Vec<u8>)>=vec![];let mut total=0usize;let mut last=false;
    for i in 0..128{
        let mut h=[0;4];f.read_exact(&mut h).map_err(err)?;last=h[0]&0x80!=0;let typ=h[0]&0x7f;
        let n=u32::from_be_bytes([0,h[1],h[2],h[3]])as usize;
        total=total.checked_add(n+4).filter(|v|*v<=TAG_MAX).ok_or("FLAC metadata exceeds 32 MiB")?;
        if typ==127||(i==0&&(typ!=0||n!=34))||(i>0&&typ==0){return Err("Invalid FLAC metadata sequence".into())}
        let mut p=vec![0;n];f.read_exact(&mut p).map_err(err)?;
        let front=if typ==6{
            let first=p.get(..4).ok_or("Malformed FLAC picture block")?;
            u32::from_be_bytes(first.try_into().unwrap())==3
        }else{false};
        if front{front_count+=1}else{let mut raw=vec![typ];raw.extend(&p);nonfront.push(raw);blocks.push((typ,p))}
        if last{break}
    }
    if !last{return Err("FLAC metadata block limit".into())}
    let tail=f.stream_position().map_err(err)?;
    if let Some(c)=cover{blocks.push((6,c.pic.as_flac_bytes(c.info,false)))}
    let mut prefix=b"fLaC".to_vec();let count=blocks.len();
    for (i,(typ,p)) in blocks.into_iter().enumerate(){if p.len()>=1<<24{return Err("FLAC picture block exceeds format limit".into())}prefix.push(typ|if i+1==count{0x80}else{0});prefix.extend(&(p.len()as u32).to_be_bytes()[1..]);prefix.extend(p)}
    if prefix.len()>TAG_MAX{return Err("Resulting FLAC metadata exceeds 32 MiB".into())}
    Ok(TagLayout{prefix,tail_at:tail,nonfront,front_count})
}
fn layout(f:&mut File,fmt:Format,cover:Option<&Cover>)->Result<TagLayout,String>{match fmt{Format::Mp3=>mp3_layout(f,cover),Format::Flac=>flac_layout(f,cover)}}
fn old_cover_report(tagged:&lofty::file::TaggedFile)->Result<Vec<Value>,String>{
    let pics=tagged.tags().iter().flat_map(|t|t.pictures()).filter(|p|p.pic_type()==PictureType::CoverFront).collect::<Vec<_>>();
    if pics.len()>4{return Err("More than four embedded front covers; manual tag review required".into())}
    Ok(pics.into_iter().map(|p|{
        let i=PictureInformation::from_picture(p).ok().filter(|i|i.width>0&&i.height>0);
        let decoded=decode_image(p.data(),p).is_ok();
        json!({"mime":p.mime_type().map(|m|m.as_str()),"size":p.data().len(),"sha256":sha(p.data()),"width":i.map(|v|v.width),"height":i.map(|v|v.height),"fully_decoded":decoded})
    }).collect())
}
#[derive(Clone,Serialize,PartialEq,Eq)]
struct TextBinding{catalog_stamp:Stamp,row_sha256:String,library_sha256:String}
enum Change{Cover(Cover),FlacText(flac_text::TextPlan,TextBinding),Mp3Text(mp3_text::TextPlan,TextBinding)}
struct Prepared{
    file:File,dir:File,source:PathBuf,backup:PathBuf,source_stamp:Stamp,catalog:PathBuf,id:String,native:Option<NativeBinding>,
    source_sha:String,tail_sha:String,tag_layout:TagLayout,change:Change,fmt:Format,report:Value,
}
fn prepare(catalog:&Path,id:&str,cover_path:&Path,backup_path:Option<&Path>)->Result<Prepared,String>{
    let (source,meta,native)=source_from_catalog(catalog,id)?;
    let fmt=format(&source)?;
    if source.to_str().is_none()||cover_path.to_str().is_none()||backup_path.is_some_and(|p|p.to_str().is_none()){return Err("UTF-8 paths required for an exact visible file review".into())}
    if !source.is_absolute()||source.canonicalize().ok().as_deref()!=Some(source.as_path()){return Err("Canonical local source required; symlinks are refused".into())}
    let dir_path=source.parent().ok_or("Source directory missing")?;
    let dir=OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW).open(dir_path).map_err(err)?;
    let dm=dir.metadata().map_err(err)?;
    if dm.uid()!=unsafe{libc::geteuid()}||dm.mode()&0o022!=0{return Err("Source directory must be owned and not group/world writable".into())}
    let name=source.file_name().ok_or("Source filename missing")?;
    let mut file=openat(&dir,name,libc::O_RDONLY,0)?;
    let source_stamp=owned_regular(&file)?;
    let source_sha=sha_at(&mut file,0)?;
    let cover=load_cover(cover_path)?;
    let tag_layout=layout(&mut file,fmt,Some(&cover))?;
    let tail_sha=sha_at(&mut file,tag_layout.tail_at)?;
    let tagged=inspect(&mut file,fmt)?;
    let old=old_cover_report(&tagged)?;
    if tag_layout.front_count!=old.len(){return Err("Embedded cover structure differs from decoded tags; no edit".into())}
    if stamp(&file)?!=source_stamp||sha_at(&mut file,0)?!=source_sha{return Err("Source changed while previewing".into())}
    let backup=backup_path.map(Path::to_owned).unwrap_or_else(||{
        let mut n=name.to_os_string();n.push(format!(".wapititune-backup-{}",&source_sha[..12]));dir_path.join(n)
    });
    if !backup.is_absolute()||backup.parent()!=Some(dir_path)||backup.file_name().is_none()||backup==source{return Err("Choose a different sibling backup file path".into())}
    if fs::symlink_metadata(&backup).is_ok(){return Err("Backup path exists; no overwrite".into())}
    let no_change=old.len()==1&&old[0]["sha256"]==cover.sha;
    let mut report=json!({"source":source,"source_stamp":source_stamp,"source_sha256":source_sha,"backup":backup,
      "track_id":id,"persistent_id":meta["Persistent ID"],"name":meta["Name"],"format":fmt.label(),
      "source_tag_title":tagged.primary_tag().and_then(|t|t.title().map(|v|v.into_owned())),
      "source_tag_artist":tagged.primary_tag().and_then(|t|t.artist().map(|v|v.into_owned())),
      "source_tag_album":tagged.primary_tag().and_then(|t|t.album().map(|v|v.into_owned())),
      "old_front_covers":old,"new_cover":{"path":cover_path,"sha256":cover.sha,"size":cover.bytes.len(),"mime":cover.pic.mime_type().map(|m|m.as_str()),"width":cover.info.width,"height":cover.info.height,"fully_decoded":true},
      "media_tail_sha256":tail_sha,"changes_required":!no_change,"source_untouched":true,"catalog_untouched":true,
      "native_owned_revision":native,"operation":"Replace embedded front-cover art only; exact backup retained on success"});
    let token=sha(&serde_json::to_vec(&report).map_err(err)?);report["token"]=json!(token);
    Ok(Prepared{file,dir,source,backup,source_stamp,catalog:catalog.to_owned(),id:id.to_owned(),native,source_sha,tail_sha,tag_layout,change:Change::Cover(cover),fmt,report})
}
pub fn preview(catalog:&Path,id:&str,cover:&Path,backup:Option<&Path>)->Result<Value,String>{Ok(prepare(catalog,id,cover,backup)?.report)}
// Physical text editing is deliberately narrower than artwork: only
// independent local catalogues, never direct/historical ITL or managed copies.
fn text_catalog_binding(catalog:&Path,id:&str)->Result<(PathBuf,Value,TextBinding),String>{
    let cat=regular_read(catalog)?;let catalog_stamp=stamp(&cat)?;
    let meta=crate::catalog::library_metadata(catalog)?;
    let direct=meta.as_object().is_some_and(|m|m.keys().any(|key|key.starts_with("Wapititune Direct ")))
        ||meta["RockDock Import Format"].as_str().is_some_and(|v|v.to_ascii_lowercase().contains("itl"));
    if direct{return Err("Physical text tags are unavailable for all direct or imported historical ITL libraries".into())}
    let row=crate::catalog::track_metadata(catalog,id)?;
    if crate::media_categories::protected(&row){return Err("Protected media is not supported".into())}
    if row["Track ID"].as_u64().map(|v|v.to_string()).as_deref()!=Some(id){return Err("Selected catalogue identity changed".into())}
    let source=crate::catalog::decode_local_file_uri(row["Location"].as_str().ok_or("No selected local media location")?)?;
    // No aliases, managed native SHA proof paths or ordinary organized batch
    // paths, even if referenced through another local catalogue.
    if source.components().any(|part|{let p=part.as_os_str().to_string_lossy();p.eq_ignore_ascii_case("Ajouts-ITL")||p.eq_ignore_ascii_case("Ajouts")})
        ||row.as_object().is_some_and(|m|m.keys().any(|k|k.contains("Managed Copy"))){
        return Err("Managed-copy path or proof; physical text tags refused".into())
    }
    if stamp(&cat)?!=catalog_stamp||stamp(&regular_read(catalog)?)?!=catalog_stamp{return Err("Catalogue changed during review".into())}
    let binding=TextBinding{catalog_stamp,row_sha256:sha(&serde_json::to_vec(&row).map_err(err)?),library_sha256:sha(&serde_json::to_vec(&meta).map_err(err)?)};
    Ok((source,row,binding))
}
/// Cheap authority/format gate for showing the separate physical-text UI.
/// This does not open media or grant write access; preview still verifies all
/// source/parent identities, payloads and backup constraints.
fn text_candidate_format(catalog:&Path,id:&str)->Result<Format,String>{
    let (source,_,_)=text_catalog_binding(catalog,id)?;
    match source.extension().and_then(OsStr::to_str).map(str::to_ascii_lowercase).as_deref(){
        Some("flac")=>Ok(Format::Flac),Some("mp3")=>Ok(Format::Mp3),
        _=>Err("Only local FLAC or strict MP3 ID3v2 profiles are supported".into())
    }
}
pub fn text_candidate(catalog:&Path,id:&str)->bool{text_candidate_format(catalog,id).is_ok()}
/// Dispatch from the authoritative catalogue path, never a caller's format hint.
/// Both preview and apply revalidate the current binding and format.
pub fn reviewed_text_preview_cancellable(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,cancel:&AtomicBool)->Result<Value,String>{
    let fmt=text_candidate_format(catalog,id)?;
    Ok(prepare_text(catalog,id,patch,backup,cancel,fmt)?.report)
}
pub fn reviewed_text_apply_cancellable(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,token:&str,confirmed:bool,cancel:&AtomicBool)->Result<Value,String>{
    let fmt=text_candidate_format(catalog,id)?;
    text_apply_format(catalog,id,patch,backup,token,confirmed,cancel,fmt,||{})
}
fn prepare_text(catalog:&Path,id:&str,patch:&Value,backup_path:Option<&Path>,cancel:&AtomicBool,fmt:Format)->Result<Prepared,String>{
    cancelled(cancel)?;
    let (source,row,binding)=text_catalog_binding(catalog,id)?;
    let extension=match fmt{Format::Flac=>"flac",Format::Mp3=>"mp3"};
    if !source.extension().and_then(OsStr::to_str).is_some_and(|s|s.eq_ignore_ascii_case(extension)){
        return Err(match fmt{Format::Flac=>"This physical text command supports native FLAC only",Format::Mp3=>"This physical text command supports the strict MP3 ID3v2 profile only"}.into())
    }
    if source.to_str().is_none()||backup_path.is_some_and(|p|p.to_str().is_none()){return Err("UTF-8 paths required for exact visible file review".into())}
    if !source.is_absolute()||source.canonicalize().ok().as_deref()!=Some(source.as_path()){return Err("Canonical local source required; symlinks refused".into())}
    let dir_path=source.parent().ok_or("Source directory missing")?;
    let dir=OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW).open(dir_path).map_err(err)?;
    let dm=dir.metadata().map_err(err)?;
    if dm.uid()!=unsafe{libc::geteuid()}||dm.mode()&0o022!=0{return Err("Source directory must be owned and not group/world writable".into())}
    let name=source.file_name().ok_or("Source filename missing")?;
    let mut file=openat(&dir,name,libc::O_RDONLY,0)?;
    let source_stamp=owned_regular(&file)?;
    let source_sha=sha_at_checked(&mut file,0,cancel)?;
    let (prefix,tail_at,changes,changed,format_name,change)=match fmt{
        Format::Flac=>{
            let mut p=flac_text::plan(&mut file,patch)?;
            (std::mem::take(&mut p.prefix),p.tail_at,p.changes.clone(),p.changed,"FLAC / VorbisComment".to_owned(),Change::FlacText(p,binding.clone()))
        },
        Format::Mp3=>{
            let mut p=mp3_text::plan(&mut file,patch)?;
            (std::mem::take(&mut p.prefix),p.tail_at,p.changes.clone(),p.changed,format!("MP3 / ID3v2.{}",p.major),Change::Mp3Text(p,binding.clone()))
        }
    };
    let tail_sha=sha_at_checked(&mut file,tail_at,cancel)?;
    let tagged=inspect(&mut file,fmt)?;
    if fmt==Format::Mp3{
        if tagged.tags().iter().any(|t|t.tag_type()!=TagType::Id3v2){return Err("Independent reader found a secondary MP3 tag; no edit".into())}
        let tag=tagged.primary_tag().ok_or("Independent reader cannot read the original ID3 tag")?;
        let previous=changes.as_object().ok_or("Invalid MP3 field review")?;
        for (name,row) in previous{
            let expected=row["previous"].as_str().map(|value|if name=="Year"||name=="Track Number"{value.parse::<u32>().map(|n|n.to_string()).unwrap_or_else(|_|value.to_owned())}else{value.to_owned()});
            // An independent reader must agree with the raw old value too:
            // e.g. an alternate tag/frame must not silently mask it.
            let actual=read_text_value(tag,name);
            if actual.as_deref().filter(|s|!s.is_empty())!=expected.as_deref().filter(|s|!s.is_empty()){return Err(format!("Independent reader disagrees on original ID3 field {name}; no edit"))}
        }
    }
    if stamp(&file)?!=source_stamp||sha_at_checked(&mut file,0,cancel)?!=source_sha{return Err("Source changed while reviewing".into())}
    if text_catalog_binding(catalog,id)?.2!=binding{return Err("Catalogue changed while reviewing".into())}
    let backup=backup_path.map(Path::to_owned).unwrap_or_else(||{
        let mut n=name.to_os_string();n.push(format!(".wapititune-backup-{}",&source_sha[..12]));dir_path.join(n)
    });
    if !backup.is_absolute()||backup.parent()!=Some(dir_path)||backup.file_name().is_none()||backup==source{return Err("Choose a different sibling backup file path".into())}
    if fs::symlink_metadata(&backup).is_ok(){return Err("Backup path exists; no overwrite".into())}
    let tag_layout=TagLayout{prefix,tail_at,nonfront:vec![],front_count:0};
    let mut report=json!({"source":source,"source_stamp":source_stamp,"source_sha256":source_sha,"backup":backup,
        "catalog":catalog,"catalog_binding":binding,"track_id":id,"persistent_id":row["Persistent ID"],"name":row["Name"],
        "format":format_name,"fields":changes,"media_tail_sha256":tail_sha,
        "changes_required":changed,"source_untouched":true,"catalog_untouched":true,
        "operation":format!("Set selected {format_name} text fields only; exact backup retained on success; catalogue not automatically changed")});
    let token=sha(&serde_json::to_vec(&report).map_err(err)?);report["token"]=json!(token);
    Ok(Prepared{file,dir,source,backup,source_stamp,catalog:catalog.to_owned(),id:id.to_owned(),native:None,
        source_sha,tail_sha,tag_layout,change,fmt,report})
}
pub fn text_preview(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>)->Result<Value,String>{text_preview_cancellable(catalog,id,patch,backup,&AtomicBool::new(false))}
pub fn text_preview_cancellable(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,cancel:&AtomicBool)->Result<Value,String>{Ok(prepare_text(catalog,id,patch,backup,cancel,Format::Flac)?.report)}
pub fn text_apply_cancellable(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,token:&str,confirmed:bool,cancel:&AtomicBool)->Result<Value,String>{
    text_apply_inner(catalog,id,patch,backup,token,confirmed,cancel,||{})
}
fn text_apply_inner(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,token:&str,confirmed:bool,cancel:&AtomicBool,before_exchange:impl FnOnce())->Result<Value,String>{
    text_apply_format(catalog,id,patch,backup,token,confirmed,cancel,Format::Flac,before_exchange)
}
pub fn mp3_text_preview(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>)->Result<Value,String>{
    Ok(prepare_text(catalog,id,patch,backup,&AtomicBool::new(false),Format::Mp3)?.report)
}
pub fn mp3_text_apply_cancellable(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,token:&str,confirmed:bool,cancel:&AtomicBool)->Result<Value,String>{
    text_apply_format(catalog,id,patch,backup,token,confirmed,cancel,Format::Mp3,||{})
}
fn text_apply_format(catalog:&Path,id:&str,patch:&Value,backup:Option<&Path>,token:&str,confirmed:bool,cancel:&AtomicBool,fmt:Format,before_exchange:impl FnOnce())->Result<Value,String>{
    cancelled(cancel)?;
    if !confirmed{return Err("Explicit confirmation of original media file replacement required".into())}
    let p=prepare_text(catalog,id,patch,backup,cancel,fmt)?;
    apply_prepared(p,token,cancel,before_exchange)
}
fn stage_name()->Result<std::ffi::OsString,String>{
    let mut b=[0u8;16];File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut b)).map_err(err)?;
    Ok(format!(".wapititune-cover-stage-{}",b.iter().map(|v|format!("{v:02x}")).collect::<String>()).into())
}
fn cancelled(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Relaxed){Err("Cancelled before original replacement; source untouched".into())}else{Ok(())}}
fn copy_at(f:&mut File,at:u64,out:&mut File,cancel:&AtomicBool)->Result<(),String>{
    f.seek(SeekFrom::Start(at)).map_err(err)?;let mut buf=[0;65536];loop{cancelled(cancel)?;let n=f.read(&mut buf).map_err(err)?;if n==0{break}out.write_all(&buf[..n]).map_err(err)?}Ok(())
}
fn current_stamp(dir:&File,name:&OsStr)->Result<Stamp,String>{stamp(&openat(dir,name,libc::O_RDONLY,0)?)}
fn current_sha(dir:&File,name:&OsStr)->Result<String,String>{sha_at(&mut openat(dir,name,libc::O_RDONLY,0)?,0)}
fn verify_native(p:&Prepared)->Result<(),String>{
    if let Some(expected)=&p.native{
        let (source,_,actual)=source_from_catalog(&p.catalog,&p.id)?;
        if source!=p.source||actual.as_ref()!=Some(expected){return Err("Owned ITL binding changed; reload before file edit".into())}
    }
    if let Change::FlacText(_,expected)|Change::Mp3Text(_,expected)=&p.change{
        let (source,_,actual)=text_catalog_binding(&p.catalog,&p.id)?;
        if source!=p.source||&actual!=expected{return Err("Catalogue binding changed; no file replacement".into())}
    }
    Ok(())
}
fn verify_parent(p:&Prepared)->Result<(),String>{
    let parent=p.source.parent().ok_or("Source directory missing")?;
    let actual=fs::symlink_metadata(parent).map_err(err)?;
    let pinned=p.dir.metadata().map_err(err)?;
    if !actual.is_dir()||actual.dev()!=pinned.dev()||actual.ino()!=pinned.ino()||
        actual.uid()!=unsafe{libc::geteuid()}||actual.mode()&0o022!=0||parent.canonicalize().ok().as_deref()!=Some(parent){
        return Err("Source directory changed since review; no edit".into())
    }
    Ok(())
}
fn verify_source(p:&mut Prepared,cancel:&AtomicBool)->Result<(),String>{
    let name=p.source.file_name().unwrap();
    verify_parent(p)?;
    if stamp(&p.file)?!=p.source_stamp||current_stamp(&p.dir,name)?!=p.source_stamp||sha_at_checked(&mut p.file,0,cancel)?!=p.source_sha{return Err("Source changed since review; no edit".into())}
    Ok(())
}
fn read_text_value(tag:&lofty::tag::Tag,name:&str)->Option<String>{
    match name{
        "Name"=>tag.title().map(|v|v.into_owned()),
        "Artist"=>tag.artist().map(|v|v.into_owned()),
        "Album"=>tag.album().map(|v|v.into_owned()),
        "Album Artist"=>tag.get_string(ItemKey::AlbumArtist).map(str::to_owned),
        "Genre"=>tag.genre().map(|v|v.into_owned()),
        "Track Number"=>tag.track().map(|n|n.to_string()),
        "Year"=>tag.date().filter(|d|d.month.is_none()&&d.day.is_none()&&d.hour.is_none()&&d.minute.is_none()&&d.second.is_none()).map(|d|d.year.to_string()),
        _=>None
    }
}
fn verify_text_values(stage:&mut File,fmt:Format,desired:&std::collections::BTreeMap<String,String>)->Result<(),String>{
    let after=inspect(stage,fmt)?;
    if fmt==Format::Mp3&&after.tags().iter().any(|t|t.tag_type()!=TagType::Id3v2){return Err("Independent reader found a secondary MP3 tag; no edit".into())}
    let tag=after.primary_tag().ok_or("Rewritten text tag not readable")?;
    for(name,value)in desired{
        let actual=read_text_value(tag,name);
        if actual.as_deref()!=Some(value.as_str()){return Err(format!("Independent tag reader disagrees on {name}; no edit"))}
    }
    Ok(())
}
fn verify_stage(p:&mut Prepared,stage:&mut File)->Result<(),String>{
    match &p.change{
        Change::Cover(cover)=>{
            let raw=layout(stage,p.fmt,None)?;
            if raw.nonfront!=p.tag_layout.nonfront||raw.front_count!=1||sha_at(stage,raw.tail_at)?!=p.tail_sha{return Err("Unrelated raw metadata or audio/container tail changed; source untouched".into())}
            let after=inspect(stage,p.fmt)?;
            let pics=after.tags().iter().flat_map(|t|t.pictures()).filter(|v|v.pic_type()==PictureType::CoverFront).collect::<Vec<_>>();
            if pics.len()!=1||pics[0].data()!=cover.bytes||pics[0].mime_type()!=cover.pic.mime_type(){return Err("Embedded front cover verification failed".into())}
        },
        Change::FlacText(plan,_)=>{
            let tail=flac_text::verify(stage,plan)?;
            if sha_at(stage,tail)?!=p.tail_sha{return Err("FLAC audio tail changed; source untouched".into())}
            verify_text_values(stage,p.fmt,&plan.desired)?;
        },
        Change::Mp3Text(plan,_)=>{
            let tail=mp3_text::verify(stage,plan)?;
            if sha_at(stage,tail)?!=p.tail_sha{return Err("MP3 audio/container tail changed; source untouched".into())}
            verify_text_values(stage,p.fmt,&plan.desired)?;
        }
    }
    let before=inspect(&mut p.file,p.fmt)?;let after=inspect(stage,p.fmt)?;
    if before.properties().duration()!=after.properties().duration()||before.properties().sample_rate()!=after.properties().sample_rate()||before.properties().channels()!=after.properties().channels(){return Err("Audio properties changed; source untouched".into())}
    Ok(())
}
/// Apply requires the exact preview token and a separately supplied explicit
/// caller confirmation. Never call from routine library metadata edits.
pub fn apply(catalog:&Path,id:&str,cover:&Path,backup:Option<&Path>,token:&str,confirm_original:bool)->Result<Value,String>{
    apply_cancellable(catalog,id,cover,backup,token,confirm_original,&AtomicBool::new(false))
}
pub fn apply_cancellable(catalog:&Path,id:&str,cover:&Path,backup:Option<&Path>,token:&str,confirm_original:bool,cancel:&AtomicBool)->Result<Value,String>{
    apply_inner(catalog,id,cover,backup,token,confirm_original,cancel,||{})
}
fn apply_inner(catalog:&Path,id:&str,cover:&Path,backup:Option<&Path>,token:&str,confirm_original:bool,cancel:&AtomicBool,before_exchange:impl FnOnce())->Result<Value,String>{
    cancelled(cancel)?;
    if !confirm_original{return Err("Explicit confirmation of original file replacement required".into())}
    let p=prepare(catalog,id,cover,backup)?;
    apply_prepared(p,token,cancel,before_exchange)
}
fn apply_prepared(mut p:Prepared,token:&str,cancel:&AtomicBool,before_exchange:impl FnOnce())->Result<Value,String>{
    cancelled(cancel)?;
    if p.report["token"].as_str()!=Some(token){return Err("Review token changed; create a fresh preview".into())}
    if p.report["changes_required"]==false{return Ok(json!({"source":p.source,"changed":false,"source_untouched":true,"catalog_untouched":true,"reason":if matches!(&p.change,Change::Cover(_)){"Selected cover already present"}else{"Selected text values already present"}}))}
    // Advisory lock blocks cooperative concurrent writers; SHA and identity
    // checks also detect other changes, including a race at exchange time.
    if unsafe{libc::flock(p.file.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}!=0{return Err("Source busy; no edit".into())}
    verify_source(&mut p,cancel)?;cancelled(cancel)?;
    let src=p.source.file_name().unwrap().to_os_string();let bak=p.backup.file_name().unwrap().to_os_string();let staging=stage_name()?;
    let mut stage=openat(&p.dir,&staging,libc::O_CREAT|libc::O_EXCL|libc::O_RDWR,0o600)?;
    let stage_stamp=stamp(&stage)?;if let Err(e)=owned_regular(&stage){unlink_owned(&p.dir,&staging,&stage_stamp);return Err(e)}
    let mut exchanged=false;let mut keep_stage=false;let mut backup_verified=false;
    let result=(||{
        if stage_stamp.uid!=p.source_stamp.uid||stage_stamp.gid!=p.source_stamp.gid{return Err("Staging owner/group differs from source; no edit".into())}
        stage.write_all(&p.tag_layout.prefix).map_err(err)?;copy_at(&mut p.file,p.tag_layout.tail_at,&mut stage,cancel)?;
        if unsafe{libc::fchmod(stage.as_raw_fd(),p.source_stamp.mode&0o777)}!=0{return Err("Preserving source file mode failed".into())}
        stage.sync_all().map_err(err)?;
        verify_stage(&mut p,&mut stage)?;
        let new_sha=sha_at_checked(&mut stage,0,cancel)?;let staged_final=stamp(&stage)?;
        verify_source(&mut p,cancel)?;cancelled(cancel)?;
        let mut b=openat(&p.dir,&bak,libc::O_CREAT|libc::O_EXCL|libc::O_RDWR,0o600)?;
        let b_stamp=stamp(&b)?;if let Err(e)=owned_regular(&b){unlink_owned(&p.dir,&bak,&b_stamp);return Err(e)}
        let backed=(||{copy_at(&mut p.file,0,&mut b,cancel)?;b.sync_all().map_err(err)?;
          if sha_at_checked(&mut b,0,cancel)?!=p.source_sha{return Err("Backup differs from reviewed source".into())}p.dir.sync_all().map_err(err)?;Ok::<(),String>(())})();
        if let Err(e)=backed{unlink_owned(&p.dir,&bak,&b_stamp);return Err(e)}
        let b_final=stamp(&b)?;
        let expected_backup_sha=p.source_sha.clone();
        let backup_still_exact=|dir:&File|current_stamp(dir,&bak).is_ok_and(|s|s.same_except_ctime(&b_final))&&current_sha(dir,&bak).is_ok_and(|h|h==expected_backup_sha);
        if !backup_still_exact(&p.dir){return Err("Backup path changed during preparation; source untouched".into())}
        backup_verified=true;
        verify_source(&mut p,cancel)?;verify_native(&p)?;cancelled(cancel)?;
        before_exchange();cancelled(cancel)?;
        rename_exchange(&p.dir,&src,&staging)?;exchanged=true;
        let old_now=current_stamp(&p.dir,&staging);let new_now=current_stamp(&p.dir,&src);
        let valid=old_now.as_ref().is_ok_and(|s|s.same_except_ctime(&p.source_stamp))&&
            new_now.as_ref().is_ok_and(|s|s.same_except_ctime(&staged_final))&&
            current_sha(&p.dir,&staging).is_ok_and(|h|h==p.source_sha)&&
            current_sha(&p.dir,&src).is_ok_and(|h|h==new_sha);
        backup_verified=backup_still_exact(&p.dir);
        let native_valid=verify_native(&p).is_ok()&&verify_parent(&p).is_ok();
        if !valid||!native_valid||!backup_verified||p.dir.sync_all().is_err(){
            // Exchange captured any external replacement at staging. Only
            // roll back when the visible source is still exactly our new
            // stage and the captured file is still the same observed inode.
            let safe=new_now.as_ref().is_ok_and(|s|s.same_except_ctime(&staged_final))&&
                current_stamp(&p.dir,&src).is_ok_and(|s|s.same_except_ctime(&staged_final))&&
                current_sha(&p.dir,&src).is_ok_and(|h|h==new_sha)&&
                old_now.as_ref().is_ok_and(|old|current_stamp(&p.dir,&staging).is_ok_and(|n|n==*old));
            if safe&&rename_exchange(&p.dir,&src,&staging).is_ok(){
                exchanged=false;let _=p.dir.sync_all();
                return Err(if backup_verified{format!("Concurrent source or ITL revision change or sync error; atomic rollback completed; verified backup retained: {}",p.backup.display())}else{"Backup path concurrently changed; atomic rollback completed; source restored; external backup-path content not overwritten".into()})
            }
            keep_stage=true;return Err(format!("Concurrent change after exchange; automatic rollback refused to avoid clobber. Preserve original capture {} and backup path {} for manual recovery (backup verified: {backup_verified})",p.source.with_file_name(&staging).display(),p.backup.display()))
        }
        // The old source resides under staging after a successful exchange.
        // Its exact original bytes are already in the durable private backup.
        unlink_owned(&p.dir,&staging,&p.source_stamp);
        let _=p.dir.sync_all();
        let mut report=json!({"source":p.source,"backup":p.backup,"changed":true,"source_sha256_before":p.source_sha,
          "source_sha256_after":new_sha,"backup_sha256":p.source_sha,"audio_payload_verified":true,
          "unrelated_tag_payloads_verified":true,"catalog_untouched":true});
        match &p.change{
            Change::Cover(cover)=>report["new_cover_sha256"]=json!(cover.sha),
            Change::FlacText(plan,_)=>{report["fields"]=plan.changes.clone();report["format"]=json!("FLAC / VorbisComment");}
            Change::Mp3Text(plan,_)=>{report["fields"]=plan.changes.clone();report["format"]=json!(format!("MP3 / ID3v2.{}",plan.major));}
        }
        Ok(report)
    })();
    if !exchanged&&!keep_stage{unlink_owned(&p.dir,&staging,&stage_stamp)}
    match result{Err(e)if backup_verified&&!e.contains("backup")=>Err(format!("{e}; verified backup retained: {}",p.backup.display())),other=>other}
}

#[cfg(test)]
mod tests{
    use super::*;
    use lofty::{config::WriteOptions,tag::{Tag,Accessor}};
    use std::os::unix::fs::{DirBuilderExt,PermissionsExt};
    struct Lab(PathBuf);
    impl Lab{
        fn new(label:&str)->Self{
            let name=stage_name().unwrap();let d=std::env::temp_dir().join(format!("artwork-write-{label}-{}",name.to_string_lossy()));
            fs::DirBuilder::new().mode(0o700).create(&d).unwrap();Self(d)
        }
        fn file(&self,n:&str)->PathBuf{self.0.join(n)}
    }
    impl Drop for Lab{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    fn png()->Vec<u8>{
        let s="89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360606060000000050001a5f645400000000049454e44ae426082";
        (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
    }
    fn jpeg(path:&Path){
        assert!(Command::new("/usr/bin/ffmpeg").args(["-nostdin","-v","error","-threads","1","-filter_threads","1","-f","lavfi","-i","color=c=red:s=16x16","-frames:v","1","-c:v","mjpeg","-threads","1"]).arg(path).status().unwrap().success())
    }
    fn decoded_pcm(path:&Path)->Vec<u8>{
        let out=Command::new("/usr/bin/ffmpeg").args(["-nostdin","-v","error","-threads","1","-protocol_whitelist","file,pipe","-i"]).arg(path).args(["-map","0:a:0","-vn","-f","s16le","-c:a","pcm_s16le","pipe:1"]).output().unwrap();
        assert!(out.status.success());assert!(!out.stdout.is_empty());out.stdout
    }
    fn catalog_for(l:&Lab,path:&Path,protected:bool)->PathBuf{
        let db=l.file("fixture.sqlite");
        crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Synthetic silence","Location":format!("file://{}",path.display()),"Protected":protected}}}),&db).unwrap();db
    }
    fn add_initial_tags(path:&Path,png:&[u8]){
        let mut f=regular_read(path).unwrap();let fmt=format(path).unwrap();let mut tagged=inspect(&mut f,fmt).unwrap();
        let kind=tagged.file_type();
        if tagged.primary_tag().is_none(){tagged.insert_tag(Tag::new(kind.primary_tag_type()));}
        let tag=tagged.primary_tag_mut().unwrap();
        tag.set_title("Synthetic silence".into());tag.set_artist("Fictional Artist".into());
        tag.set_album("Fictional Album".into());tag.set_comment("Synthetic-only metadata".into());tag.set_track(2);
        for kind in [PictureType::CoverFront,PictureType::CoverBack]{
            let mut picture=Picture::from_reader(&mut io::Cursor::new(png)).unwrap();picture.set_pic_type(kind);tag.push_picture(picture);
        }
        tagged.save_to_path(path,WriteOptions::default()).unwrap();
    }
    // Independent synthetic FLAC frame/block oracle used only in tests.
    fn raw_flac(bytes:&[u8])->(Vec<(u8,Vec<u8>)>,Vec<u8>){
        assert_eq!(&bytes[..4],b"fLaC");let mut at=4;let mut blocks=vec![];
        loop{
            let h=&bytes[at..at+4];let n=u32::from_be_bytes([0,h[1],h[2],h[3]])as usize;
            let typ=h[0]&0x7f;let last=h[0]&0x80!=0;at+=4;
            blocks.push((typ,bytes[at..at+n].to_vec()));at+=n;
            if last{return(blocks,bytes[at..].to_vec())}
        }
    }
    fn raw_flac_encode(blocks:&[(u8,Vec<u8>)],tail:&[u8])->Vec<u8>{
        let mut out=b"fLaC".to_vec();
        for(i,(kind,body))in blocks.iter().enumerate(){
            out.push(*kind|if i+1==blocks.len(){0x80}else{0});
            out.extend(&(body.len()as u32).to_be_bytes()[1..]);out.extend(body)
        }
        out.extend(tail);out
    }
    fn raw_comments(vendor:&[u8],entries:&[&str])->Vec<u8>{
        let mut out=vec![];out.extend((vendor.len()as u32).to_le_bytes());out.extend(vendor);
        out.extend((entries.len()as u32).to_le_bytes());
        for e in entries{out.extend((e.len()as u32).to_le_bytes());out.extend(e.as_bytes())}out
    }
    fn decode_raw_comments(bytes:&[u8])->(Vec<u8>,Vec<Vec<u8>>){
        fn take_n(b:&[u8],at:&mut usize)->usize{let n=u32::from_le_bytes(b[*at..*at+4].try_into().unwrap())as usize;*at+=4;n}
        let mut at=0;let n=take_n(bytes,&mut at);let vendor=bytes[at..at+n].to_vec();at+=n;let n=take_n(bytes,&mut at);
        let mut entries=vec![];for _ in 0..n{let n=take_n(bytes,&mut at);entries.push(bytes[at..at+n].to_vec());at+=n}
        assert_eq!(at,bytes.len());(vendor,entries)
    }
    fn text_fixture(path:&Path,entries:&[&str]){
        fs::write(path,include_bytes!("../tests/fixtures/synthetic-silence.flac")).unwrap();
        add_initial_tags(path,&png());
        let (mut blocks,tail)=raw_flac(&fs::read(path).unwrap());
        blocks.iter_mut().find(|b|b.0==4).unwrap().1=raw_comments(b"Fictional vendor preserved",entries);
        blocks.insert(1,(2,b"TEST\x01\x02\x03".to_vec()));
        fs::write(path,raw_flac_encode(&blocks,&tail)).unwrap();
    }
    #[test]
    fn flac_text_transaction_exact_vendor_unrelated_blocks_comments_and_pcm(){
        let lab=Lab::new("flac-text");let source=lab.file("synthetic.flac");
        text_fixture(&source,&["TiTlE=Initial Fiction","ARTIST=Initial Artist","ALBUM=Initial Album","ALBUMARTIST=Initial Ensemble","GENRE=Rock","TRACKNUMBER=2","TRACKTOTAL=12","DATE=1980","COMMENT=Preserve exactly","X-CUSTOM=One","x-custom=Two"]);
        fs::set_permissions(&source,fs::Permissions::from_mode(0o640)).unwrap();
        let original=fs::read(&source).unwrap();let db=catalog_for(&lab,&source,false);let db_before=fs::read(&db).unwrap();
        let audio=if Path::new("/usr/bin/ffmpeg").is_file(){Some(decoded_pcm(&source))}else{None};
        let patch=json!({"Name":"Nouvelle piste","Artist":"Artiste fictif","Album":"Album synthétique","Album Artist":"Ensemble fictif","Genre":"Blues","Track Number":3,"Year":2020});
        let backup=lab.file("original.backup");let review=text_preview(&db,"1",&patch,Some(&backup)).unwrap();
        assert_eq!(review["fields"]["Name"]["previous"],"Initial Fiction");assert_eq!(review["fields"]["Name"]["proposed"],"Nouvelle piste");
        let token=review["token"].as_str().unwrap();
        assert!(text_apply_cancellable(&db,"1",&patch,Some(&backup),token,false,&AtomicBool::new(false)).is_err());
        assert!(text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(true)).is_err());
        assert!(!backup.exists());assert_eq!(fs::read(&source).unwrap(),original);
        let result=text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(false)).unwrap();
        assert_eq!(result["changed"],true);assert_eq!(result["audio_payload_verified"],true);assert_eq!(result["unrelated_tag_payloads_verified"],true);
        assert_eq!(fs::read(&backup).unwrap(),original);assert_eq!(fs::read(&db).unwrap(),db_before);
        assert_eq!(fs::metadata(&source).unwrap().mode()&0o777,0o640);assert_eq!(fs::metadata(&backup).unwrap().mode()&0o777,0o600);
        if let Some(pcm)=audio{assert_eq!(decoded_pcm(&source),pcm)}
        let (before,oldtail)=raw_flac(&original);let(after,newtail)=raw_flac(&fs::read(&source).unwrap());assert_eq!(oldtail,newtail);
        assert_eq!(before.iter().filter(|b|b.0!=4).collect::<Vec<_>>(),after.iter().filter(|b|b.0!=4).collect::<Vec<_>>());
        let (v,entries)=decode_raw_comments(&after.iter().find(|b|b.0==4).unwrap().1);assert_eq!(v,b"Fictional vendor preserved");
        let expected=["TiTlE=Nouvelle piste","ARTIST=Artiste fictif","ALBUM=Album synthétique","ALBUMARTIST=Ensemble fictif","GENRE=Blues","TRACKNUMBER=3","TRACKTOTAL=12","DATE=2020","COMMENT=Preserve exactly","X-CUSTOM=One","x-custom=Two"];
        assert_eq!(entries,expected.iter().map(|s|s.as_bytes().to_vec()).collect::<Vec<_>>());
        let no_backup=lab.file("unused.backup");let again=text_preview(&db,"1",&patch,Some(&no_backup)).unwrap();
        assert_eq!(again["changes_required"],false);
        assert_eq!(text_apply_cancellable(&db,"1",&patch,Some(&no_backup),again["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap()["changed"],false);
        assert!(!no_backup.exists());
    }
    #[test]
    fn flac_text_rejects_ambiguity_managed_historical_stale_collision_and_links(){
        let lab=Lab::new("flac-text-guard");let source=lab.file("source.flac");let db=catalog_for(&lab,&source,false);
        text_fixture(&source,&["TITLE=Fiction","ARTIST=One","artist=Two","ALBUMARTIST=One","ALBUM ARTIST=Two","TRACKNUMBER=2/12","DATE=2024-02-01"]);
        let original=fs::read(&source).unwrap();
        for patch in [json!({"Artist":"Replacement"}),json!({"Album Artist":"Other"}),json!({"Track Number":3}),json!({"Year":2020}),json!({"Name":""}),json!({"Comments":"Outside scope"}),json!({"Track Number":"3"})]{
            assert!(text_preview(&db,"1",&patch,None).is_err(),"{patch}");
        }
        assert_eq!(fs::read(&source).unwrap(),original);
        let patch=json!({"Name":"Changed"});let backup=lab.file("backup");let r=text_preview(&db,"1",&patch,Some(&backup)).unwrap();let token=r["token"].as_str().unwrap();
        assert!(text_apply_cancellable(&db,"1",&json!({"Name":"Other"}),Some(&backup),token,true,&AtomicBool::new(false)).is_err());
        fs::write(&backup,b"never overwrite").unwrap();
        assert!(text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(false)).is_err());
        assert_eq!(fs::read(&backup).unwrap(),b"never overwrite");fs::remove_file(&backup).unwrap();
        let alias=lab.file("hardlink.flac");fs::hard_link(&source,&alias).unwrap();assert!(text_preview(&db,"1",&patch,None).is_err());fs::remove_file(&alias).unwrap();
        let moved=lab.file("real.flac");fs::rename(&source,&moved).unwrap();std::os::unix::fs::symlink(&moved,&source).unwrap();assert!(text_preview(&db,"1",&patch,None).is_err());fs::remove_file(&source).unwrap();fs::rename(&moved,&source).unwrap();
        assert!(text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(false)).is_err());
        let historical=lab.file("hist.sqlite");crate::catalog::build_catalog(&json!({"RockDock Import Format":"ITL experimental","Tracks":{"1":{"Track ID":1,"Name":"Fiction","Location":format!("file://{}",source.display())}}}),&historical).unwrap();
        assert!(text_preview(&historical,"1",&patch,None).unwrap_err().contains("historical ITL"));
        let managed=lab.file("Ajouts-ITL/ABCD/Lot/a.flac");fs::create_dir_all(managed.parent().unwrap()).unwrap();fs::copy(&source,&managed).unwrap();let md=lab.file("managed.sqlite");crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Fiction","Location":format!("file://{}",managed.display())}}}),&md).unwrap();
        assert!(text_preview(&md,"1",&patch,None).unwrap_err().contains("Managed-copy"));
        assert_eq!(fs::read(&managed).unwrap(),original);assert_eq!(fs::read(&source).unwrap(),original);assert!(!backup.exists());
    }
    #[test]
    fn flac_text_exchange_race_and_late_cancel_preserve_source_and_backup(){
        let lab=Lab::new("flac-text-race");let source=lab.file("source.flac");
        text_fixture(&source,&["TITLE=Fiction","ARTIST=Artist"]);
        let original=fs::read(&source).unwrap();let db=catalog_for(&lab,&source,false);let patch=json!({"Name":"New fictional title"});
        let cancel=AtomicBool::new(false);let backup=lab.file("cancel.backup");let preview=text_preview(&db,"1",&patch,Some(&backup)).unwrap();
        assert!(text_apply_inner(&db,"1",&patch,Some(&backup),preview["token"].as_str().unwrap(),true,&cancel,||cancel.store(true,Ordering::Relaxed)).is_err());
        assert_eq!(fs::read(&source).unwrap(),original);assert_eq!(fs::read(&backup).unwrap(),original);
        let backup=lab.file("race.backup");let r=text_preview(&db,"1",&patch,Some(&backup)).unwrap();
        let external=lab.file("external.flac");text_fixture(&external,&["TITLE=Externally replaced","ARTIST=Other"]);let replacement=fs::read(&external).unwrap();
        let error=text_apply_inner(&db,"1",&patch,Some(&backup),r["token"].as_str().unwrap(),true,&AtomicBool::new(false),||fs::rename(&external,&source).unwrap()).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");
        assert_eq!(fs::read(&source).unwrap(),replacement);assert_eq!(fs::read(&backup).unwrap(),original);
    }
    #[test]
    fn flac_text_missing_field_adds_one_and_refuses_multiple_comments_mp3_and_owned_itl(){
        let lab=Lab::new("flac-text-block");let source=lab.file("source.flac");text_fixture(&source,&["TITLE=Fiction","ARTIST=Artist"]);
        let db=catalog_for(&lab,&source,false);let original=fs::read(&source).unwrap();let patch=json!({"Album":"New Fiction Album"});
        let preview=text_preview(&db,"1",&patch,None).unwrap();assert!(preview["fields"]["Album"]["previous"].is_null());
        assert!(text_preview_cancellable(&db,"1",&patch,None,&AtomicBool::new(true)).is_err());
        let mut broken=raw_flac(&original);let extra=broken.0.iter().find(|b|b.0==4).unwrap().clone();broken.0.push(extra);
        fs::write(&source,raw_flac_encode(&broken.0,&broken.1)).unwrap();assert!(text_preview(&db,"1",&patch,None).unwrap_err().contains("Multiple Vorbis"));
        fs::write(&source,&original).unwrap();
        let itl=lab.file("management/Wapititune Library.itl");crate::itl_constructor::create_empty_at(&itl).unwrap();
        let media=lab.file("ordinary");fs::create_dir(&media).unwrap();let song=media.join("a.flac");fs::copy(&source,&song).unwrap();
        crate::itl_constructor::fill_owned_default(&media,&itl,&AtomicBool::new(false),|_,_|{}).unwrap();
        let idx=crate::itl::direct_index(&itl,&lab.file("cache"),&[],&AtomicBool::new(false)).unwrap();let direct=PathBuf::from(idx["catalog"].as_str().unwrap());
        let projection=crate::itl::import_experimental(&itl).unwrap();let id=projection["Tracks"].as_object().unwrap().keys().next().unwrap();
        assert!(text_preview(&direct,id,&patch,None).unwrap_err().contains("historical ITL"));assert_eq!(fs::read(&song).unwrap(),original);
        let mp3=lab.file("source.mp3");fs::write(&mp3,include_bytes!("../tests/fixtures/synthetic-silence.mp3")).unwrap();
        let dbmp3=lab.file("mp3.sqlite");crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Fiction","Location":format!("file://{}",mp3.display())}}}),&dbmp3).unwrap();
        assert!(text_preview(&dbmp3,"1",&patch,None).unwrap_err().contains("FLAC only"));
        let review=text_preview(&db,"1",&patch,None).unwrap();text_apply_cancellable(&db,"1",&patch,None,review["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap();
        let (blocks,_)=raw_flac(&fs::read(&source).unwrap());let (_,entries)=decode_raw_comments(&blocks.iter().find(|b|b.0==4).unwrap().1);
        assert_eq!(entries,vec![b"TITLE=Fiction".to_vec(),b"ARTIST=Artist".to_vec(),b"ALBUM=New Fiction Album".to_vec()]);
    }
    #[test]
    fn flac_text_catalog_and_parent_replacement_races_rollback(){
        let lab=Lab::new("flac-text-parent");let media=lab.file("media");fs::create_dir(&media).unwrap();let source=media.join("source.flac");
        text_fixture(&source,&["TITLE=Fiction","ARTIST=Artist"]);let original=fs::read(&source).unwrap();let db=catalog_for(&lab,&source,false);let patch=json!({"Name":"Edit"});
        let backup=media.join("cat.backup");let plan=text_preview(&db,"1",&patch,Some(&backup)).unwrap();
        let error=text_apply_inner(&db,"1",&patch,Some(&backup),plan["token"].as_str().unwrap(),true,&AtomicBool::new(false),||{
            crate::catalog::edit_track_metadata(&db,&["1".to_owned()],&json!({"Name":"Concurrent catalogue edit"})).unwrap();
        }).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");assert_eq!(fs::read(&source).unwrap(),original);assert_eq!(fs::read(&backup).unwrap(),original);
        let backup=media.join("parent.backup");let plan=text_preview(&db,"1",&patch,Some(&backup)).unwrap();let captured=lab.file("captured");
        let error=text_apply_inner(&db,"1",&patch,Some(&backup),plan["token"].as_str().unwrap(),true,&AtomicBool::new(false),||{
            fs::rename(&media,&captured).unwrap();fs::create_dir(&media).unwrap();fs::write(&source,b"Unrelated path content").unwrap();
        }).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");assert_eq!(fs::read(&source).unwrap(),b"Unrelated path content");assert_eq!(fs::read(captured.join("source.flac")).unwrap(),original);assert_eq!(fs::read(captured.join("parent.backup")).unwrap(),original);
    }
    fn independent_mp3_raw(bytes:&[u8])->(u8,Vec<Vec<u8>>,usize,Vec<u8>){
        assert_eq!(&bytes[..3],b"ID3");let major=bytes[3];
        let read_sync=|data:&[u8]|data.iter().fold(0usize,|n,v|n*128+usize::from(*v));
        let end=10+read_sync(&bytes[6..10]);let mut at=10;let mut frames=vec![];
        while at<end&&bytes[at]!=0{
            let len=if major==3{u32::from_be_bytes(bytes[at+4..at+8].try_into().unwrap())as usize}else{read_sync(&bytes[at+4..at+8])};
            frames.push(bytes[at..at+10+len].to_vec());at+=10+len
        }
        assert!(bytes[at..end].iter().all(|b|*b==0));
        (major,frames,end-at,bytes[end..].to_vec())
    }
    fn mp3_frame(major:u8,id:&[u8;4],payload:&[u8])->Vec<u8>{
        let mut frame=id.to_vec();
        frame.extend(if major==3{(payload.len()as u32).to_be_bytes()}else{syncbytes(payload.len()).unwrap()});
        frame.extend([0,0]);frame.extend(payload);frame
    }
    fn mp3_original_tail()->Vec<u8>{
        independent_mp3_raw(include_bytes!("../tests/fixtures/synthetic-silence.mp3")).3
    }
    fn mp3_build(major:u8,frames:&[Vec<u8>],padding:usize,tail:&[u8])->Vec<u8>{
        let n=frames.iter().map(Vec::len).sum::<usize>()+padding;
        let mut out=vec![b'I',b'D',b'3',major,0,0];out.extend(syncbytes(n).unwrap());
        for f in frames{out.extend(f)}
        out.resize(10+n,0);out.extend(tail);out
    }
    fn utf16_payload(value:&str,little:bool,bom:bool)->Vec<u8>{
        let mut out=vec![if bom{1}else{2}];
        if bom{out.extend(if little{[0xff,0xfe]}else{[0xfe,0xff]})}
        for u in value.encode_utf16(){out.extend(if little{u.to_le_bytes()}else{u.to_be_bytes()})}
        out
    }
    fn mp3_text_fixture(major:u8)->Vec<u8>{
        let mut picture=b"\0image/png\0\x03\0".to_vec();picture.extend(png());
        let frames=vec![
            mp3_frame(major,b"TIT2",if major==3{b"\0Fictional caf\xe9"}else{b"\x03Fictional caf\xc3\xa9"}),
            mp3_frame(major,b"PRIV",b"synthetic-owner\0\x01\x02\x03"),
            mp3_frame(major,b"TPE1",&utf16_payload("Fictional Artist",false,major==3)),
            mp3_frame(major,b"TXXX",if major==3{b"\0Picard custom\0Original value"}else{b"\x03Picard custom\0First\0Second"}),
            mp3_frame(major,b"TALB",&utf16_payload("Fictional Album",true,true)),
            mp3_frame(major,b"TPE2",b"\0Fictional Ensemble"),
            mp3_frame(major,b"APIC",&picture),
            mp3_frame(major,b"TCON",b"\0Rock"),
            mp3_frame(major,b"TRCK",b"\x002"),
            mp3_frame(major,if major==3{b"TYER"}else{b"TDRC"},b"\x001980"),
            mp3_frame(major,b"COMM",b"\0eng\0Preserve this comment")
        ];
        mp3_build(major,&frames,73,&mp3_original_tail())
    }
    #[test]
    fn mp3_text_both_versions_exact_untouched_frames_padding_tail_pcm_and_noop(){
        for major in [3,4]{
            let lab=Lab::new(&format!("mp3-text-{major}"));let source=lab.file("source.mp3");let original=mp3_text_fixture(major);
            fs::write(&source,&original).unwrap();fs::set_permissions(&source,fs::Permissions::from_mode(0o640)).unwrap();
            let db=catalog_for(&lab,&source,false);let db_before=fs::read(&db).unwrap();
            let pcm=if Path::new("/usr/bin/ffmpeg").is_file(){Some(decoded_pcm(&source))}else{None};
            let unchanged=json!({"Name":"Fictional café"});let noop=lab.file("initial-noop");
            let unchanged_review=mp3_text_preview(&db,"1",&unchanged,Some(&noop)).unwrap();
            assert_eq!(unchanged_review["changes_required"],false);
            mp3_text_apply_cancellable(&db,"1",&unchanged,Some(&noop),unchanged_review["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap();
            assert_eq!(fs::read(&source).unwrap(),original);assert!(!noop.exists());
            let patch=json!({"Name":"Piste fictive nouvelle","Artist":"Artiste fictif","Album":"Album synthétique","Album Artist":"Ensemble fictif","Genre":"Blues","Track Number":3,"Year":2020});
            let backup=lab.file("original.backup");let review=mp3_text_preview(&db,"1",&patch,Some(&backup)).unwrap();
            assert_eq!(review["fields"]["Name"]["previous"],"Fictional café");assert_eq!(review["format"],format!("MP3 / ID3v2.{major}"));
            let token=review["token"].as_str().unwrap();
            assert!(mp3_text_apply_cancellable(&db,"1",&patch,Some(&backup),token,false,&AtomicBool::new(false)).is_err());
            assert!(mp3_text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(true)).is_err());
            assert_eq!(fs::read(&source).unwrap(),original);assert!(!backup.exists());
            let result=mp3_text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(false)).unwrap();
            assert_eq!(result["audio_payload_verified"],true);assert_eq!(result["unrelated_tag_payloads_verified"],true);
            assert_eq!(fs::read(&backup).unwrap(),original);assert_eq!(fs::read(&db).unwrap(),db_before);
            assert_eq!(fs::metadata(&source).unwrap().mode()&0o777,0o640);
            let (old_major,old_frames,old_pad,old_tail)=independent_mp3_raw(&original);
            let (new_major,new_frames,new_pad,new_tail)=independent_mp3_raw(&fs::read(&source).unwrap());
            assert_eq!((old_major,old_pad,old_tail),(new_major,new_pad,new_tail));
            let target=[b"TIT2",b"TPE1",b"TALB",b"TPE2",b"TCON",b"TRCK",if major==3{b"TYER"}else{b"TDRC"}];
            assert_eq!(old_frames.iter().filter(|f|!target.iter().any(|id|&f[..4]==*id)).collect::<Vec<_>>(),new_frames.iter().filter(|f|!target.iter().any(|id|&f[..4]==*id)).collect::<Vec<_>>());
            assert_eq!(old_frames.iter().map(|f|&f[..4]).collect::<Vec<_>>(),new_frames.iter().map(|f|&f[..4]).collect::<Vec<_>>());
            assert!(new_frames.iter().filter(|f|target.iter().any(|id|&f[..4]==*id)).all(|f|f[10]==if major==3{1}else{3}));
            if let Some(audio)=pcm{assert_eq!(decoded_pcm(&source),audio)}
            let no_backup=lab.file("unused");let again=mp3_text_preview(&db,"1",&patch,Some(&no_backup)).unwrap();
            assert_eq!(again["changes_required"],false);assert_eq!(mp3_text_apply_cancellable(&db,"1",&patch,Some(&no_backup),again["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap()["changed"],false);
            assert!(!no_backup.exists());
        }
    }
    #[test]
    fn mp3_text_guard_ambiguity_flags_encodings_dates_secondary_and_aliases(){
        let lab=Lab::new("mp3-text-guards");let source=lab.file("source.mp3");fs::write(&source,mp3_text_fixture(4)).unwrap();let db=catalog_for(&lab,&source,false);
        let tail=mp3_original_tail();let reject=|frames:Vec<Vec<u8>>,major:u8,patch:Value|{
            let raw=mp3_build(major,&frames,4,&tail);fs::write(&source,&raw).unwrap();
            assert!(mp3_text_preview(&db,"1",&patch,None).is_err(),"{patch} admitted");
            assert_eq!(fs::read(&source).unwrap(),raw);
        };
        reject(vec![mp3_frame(4,b"TIT2",b"\0one"),mp3_frame(4,b"TIT2",b"\0two")],4,json!({"Name":"New"}));
        reject(vec![mp3_frame(4,b"TPE1",b"\x03one\0two")],4,json!({"Artist":"New"}));
        reject(vec![mp3_frame(4,b"TPE1",b"\0one/two")],4,json!({"Artist":"New"}));
        reject(vec![mp3_frame(4,b"TPE1",b"\0one")],4,json!({"Artist":"AC/DC"}));
        reject(vec![mp3_frame(4,b"TIT2",b"\x03\xff")],4,json!({"Name":"New"}));
        reject(vec![mp3_frame(3,b"TIT2",b"\x01noBOM")],3,json!({"Name":"New"}));
        reject(vec![mp3_frame(3,b"TIT2",b"\x03v23 UTF8")],3,json!({"Name":"New"}));
        reject(vec![mp3_frame(4,b"TIT2",b"\x01\xff\xfeA")],4,json!({"Name":"New"}));
        reject(vec![mp3_frame(4,b"TRCK",b"\x032/9")],4,json!({"Track Number":3}));
        reject(vec![mp3_frame(4,b"TDRC",b"\x032020-01-01")],4,json!({"Year":2022}));
        reject(vec![mp3_frame(3,b"TYER",b"\x001980"),mp3_frame(3,b"TDAT",b"\x000101")],3,json!({"Year":2022}));
        reject(vec![mp3_frame(4,b"TYER",b"\x001980"),mp3_frame(4,b"TDRC",b"\x032020")],4,json!({"Year":2022}));
        reject(vec![mp3_frame(3,b"TCON",b"\0(17)Rock")],3,json!({"Genre":"Blues"}));
        reject(vec![mp3_frame(4,b"TXXX",b"\x03ALBUM ARTIST\0Conflicting")],4,json!({"Album Artist":"New"}));
        let mut flagged=mp3_frame(4,b"PRIV",b"owner\0content");flagged[9]=2;
        reject(vec![mp3_frame(4,b"TIT2",b"\0Old"),flagged],4,json!({"Name":"New"}));
        for flag in [0x80,0x40,0x10]{
            let mut raw=mp3_text_fixture(4);raw[5]=flag;fs::write(&source,&raw).unwrap();assert!(mp3_text_preview(&db,"1",&json!({"Name":"New"}),None).is_err());
        }
        for suffix in [b"TAG".iter().copied().chain(std::iter::repeat_n(0,125)).collect::<Vec<_>>(),b"APETAGEX".iter().copied().chain(std::iter::repeat_n(0,24)).collect::<Vec<_>>(),b"LYRICS200".to_vec()]{
            let mut raw=mp3_text_fixture(4);raw.extend(suffix);fs::write(&source,&raw).unwrap();
            assert!(mp3_text_preview(&db,"1",&json!({"Name":"New"}),None).is_err());assert_eq!(fs::read(&source).unwrap(),raw)
        }
        fs::write(&source,tail).unwrap();assert!(mp3_text_preview(&db,"1",&json!({"Name":"New"}),None).is_err());
    }
    #[test]
    fn mp3_text_missing_field_stale_backup_and_external_race_guards(){
        let lab=Lab::new("mp3-text-race");let source=lab.file("source.mp3");
        let original=mp3_build(4,&[mp3_frame(4,b"TIT2",b"\x03Fiction")],16,&mp3_original_tail());
        fs::write(&source,&original).unwrap();let db=catalog_for(&lab,&source,false);let patch=json!({"Artist":"Artiste absent"});let backup=lab.file("backup");
        let review=mp3_text_preview(&db,"1",&patch,Some(&backup)).unwrap();assert!(review["fields"]["Artist"]["previous"].is_null());
        let token=review["token"].as_str().unwrap();
        assert!(mp3_text_apply_cancellable(&db,"1",&json!({"Artist":"Changed after preview"}),Some(&backup),token,true,&AtomicBool::new(false)).is_err());
        fs::write(&backup,b"Unrelated backup").unwrap();assert!(mp3_text_apply_cancellable(&db,"1",&patch,Some(&backup),token,true,&AtomicBool::new(false)).is_err());assert_eq!(fs::read(&backup).unwrap(),b"Unrelated backup");fs::remove_file(&backup).unwrap();
        let alias=lab.file("alias.mp3");fs::hard_link(&source,&alias).unwrap();assert!(mp3_text_preview(&db,"1",&patch,None).is_err());fs::remove_file(&alias).unwrap();
        let review=mp3_text_preview(&db,"1",&patch,Some(&backup)).unwrap();
        let cancelled=AtomicBool::new(false);
        assert!(text_apply_format(&db,"1",&patch,Some(&backup),review["token"].as_str().unwrap(),true,&cancelled,Format::Mp3,||cancelled.store(true,Ordering::Relaxed)).is_err());
        assert_eq!(fs::read(&source).unwrap(),original);assert_eq!(fs::read(&backup).unwrap(),original);
        let race_backup=lab.file("race.backup");let review=mp3_text_preview(&db,"1",&patch,Some(&race_backup)).unwrap();
        let external=lab.file("external.mp3");let replacement=mp3_text_fixture(3);fs::write(&external,&replacement).unwrap();
        let error=text_apply_format(&db,"1",&patch,Some(&race_backup),review["token"].as_str().unwrap(),true,&AtomicBool::new(false),Format::Mp3,||fs::rename(&external,&source).unwrap()).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");assert_eq!(fs::read(&source).unwrap(),replacement);assert_eq!(fs::read(&race_backup).unwrap(),original);
        fs::write(&source,&original).unwrap();let dest=lab.file("final.backup");let r=mp3_text_preview(&db,"1",&patch,Some(&dest)).unwrap();
        mp3_text_apply_cancellable(&db,"1",&patch,Some(&dest),r["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap();
        let (_,frames,pad,tail)=independent_mp3_raw(&fs::read(&source).unwrap());
        assert_eq!(frames.len(),2);assert_eq!(&frames[0][..4],b"TIT2");assert_eq!(&frames[1][..4],b"TPE1");assert_eq!(pad,16);assert_eq!(tail,mp3_original_tail());
    }
    #[test]
    fn mp3_text_local_only_and_unselected_target_like_frames_preserved(){
        let lab=Lab::new("mp3-text-scope");let source=lab.file("source.mp3");
        let original=mp3_text_fixture(4);fs::write(&source,&original).unwrap();let db=catalog_for(&lab,&source,false);
        let patch=json!({"Name":"Only title"});
        let media=lab.file("managed/Ajouts-ITL/Library/Lot");fs::create_dir_all(&media).unwrap();let copied=media.join("source.mp3");fs::copy(&source,&copied).unwrap();
        let managed_db=lab.file("managed.sqlite");crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Fiction","Location":format!("file://{}",copied.display())}}}),&managed_db).unwrap();
        assert!(mp3_text_preview(&managed_db,"1",&patch,None).unwrap_err().contains("Managed-copy"));
        let hist=lab.file("historical.sqlite");crate::catalog::build_catalog(&json!({"RockDock Import Format":"ITL experimental","Tracks":{"1":{"Track ID":1,"Name":"Fiction","Location":format!("file://{}",source.display())}}}),&hist).unwrap();
        assert!(mp3_text_preview(&hist,"1",&patch,None).unwrap_err().contains("historical ITL"));
        let songs=lab.file("ordinary");fs::create_dir(&songs).unwrap();let owned=songs.join("a.mp3");fs::copy(&source,&owned).unwrap();
        let itl=lab.file("management/Wapititune Library.itl");crate::itl_constructor::create_empty_at(&itl).unwrap();
        crate::itl_constructor::fill_owned_default(&songs,&itl,&AtomicBool::new(false),|_,_|{}).unwrap();
        let idx=crate::itl::direct_index(&itl,&lab.file("cache"),&[],&AtomicBool::new(false)).unwrap();let direct=PathBuf::from(idx["catalog"].as_str().unwrap());
        let parsed=crate::itl::import_experimental(&itl).unwrap();let id=parsed["Tracks"].as_object().unwrap().keys().next().unwrap();
        assert!(mp3_text_preview(&direct,id,&patch,None).unwrap_err().contains("historical ITL"));
        assert_eq!(fs::read(&source).unwrap(),original);assert_eq!(fs::read(&copied).unwrap(),original);assert_eq!(fs::read(&owned).unwrap(),original);
        let review=mp3_text_preview(&db,"1",&patch,None).unwrap();mp3_text_apply_cancellable(&db,"1",&patch,None,review["token"].as_str().unwrap(),true,&AtomicBool::new(false)).unwrap();
        let (_,before,padding,tail)=independent_mp3_raw(&original);let (_,after,newpadding,newtail)=independent_mp3_raw(&fs::read(&source).unwrap());
        assert_eq!((padding,tail),(newpadding,newtail));assert_eq!(before.iter().filter(|f|&f[..4]!=b"TIT2").collect::<Vec<_>>(),after.iter().filter(|f|&f[..4]!=b"TIT2").collect::<Vec<_>>());
    }
    #[test]
    fn real_mp3_flac_front_cover_and_pcm_exact_backup(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){eprintln!("ffmpeg missing, image/audio decode test skipped");return}
        for (ext,clip) in [("mp3",include_bytes!("../tests/fixtures/synthetic-silence.mp3").as_slice()),
                           ("flac",include_bytes!("../tests/fixtures/synthetic-silence.flac").as_slice())]{
            let lab=Lab::new(ext);let file=lab.file(&format!("source.{ext}"));fs::write(&file,clip).unwrap();
            add_initial_tags(&file,&png());fs::set_permissions(&file,fs::Permissions::from_mode(0o640)).unwrap();
            let original=fs::read(&file).unwrap();let pcm=decoded_pcm(&file);
            let cover=lab.file("red.jpg");jpeg(&cover);
            let db=catalog_for(&lab,&file,false);let db_original=fs::read(&db).unwrap();
            let backup=lab.file("old-file.backup");let p=preview(&db,"1",&cover,Some(&backup)).unwrap();
            assert_eq!(p["old_front_covers"].as_array().unwrap().len(),1);assert_eq!(p["old_front_covers"][0]["fully_decoded"],true);
            assert_eq!(p["new_cover"]["fully_decoded"],true);assert_eq!(p["new_cover"]["width"],16);
            assert_eq!(p["new_cover"]["mime"],"image/jpeg");assert!(p["changes_required"]==true);
            let token=p["token"].as_str().unwrap();
            assert!(apply(&db,"1",&cover,Some(&backup),token,false).is_err());
            assert_eq!(fs::read(&file).unwrap(),original);assert!(!backup.exists());
            let result=apply(&db,"1",&cover,Some(&backup),token,true).unwrap_or_else(|e|panic!("{ext}: {e}"));
            assert_eq!(result["changed"],true);assert_eq!(result["audio_payload_verified"],true);assert_eq!(result["unrelated_tag_payloads_verified"],true);
            assert_eq!(fs::read(&backup).unwrap(),original);assert_eq!(fs::read(&db).unwrap(),db_original);
            assert_eq!(decoded_pcm(&file),pcm);assert_ne!(fs::read(&file).unwrap(),original);
            assert_eq!(fs::metadata(&file).unwrap().mode()&0o777,0o640);
            assert_eq!(fs::metadata(&backup).unwrap().mode()&0o777,0o600);
            let mut f=regular_read(&file).unwrap();let tagged=inspect(&mut f,format(&file).unwrap()).unwrap();
            let primary=tagged.primary_tag().unwrap();assert_eq!(primary.title().as_deref(),Some("Synthetic silence"));assert_eq!(primary.artist().as_deref(),Some("Fictional Artist"));assert_eq!(primary.track(),Some(2));
            let pictures=tagged.tags().iter().flat_map(|t|t.pictures()).collect::<Vec<_>>();
            assert!(pictures.iter().any(|p|p.pic_type()==PictureType::CoverBack&&p.data()==png()));
            assert!(pictures.iter().any(|p|p.pic_type()==PictureType::CoverFront&&p.data()==fs::read(&cover).unwrap()));
            assert!(!fs::read_dir(&lab.0).unwrap().any(|x|x.unwrap().file_name().to_string_lossy().starts_with(".wapititune-cover-stage-")));
            // Same cover, new backup path: no needless mutation or backup.
            let dest=lab.file("unused.backup");let p=preview(&db,"1",&cover,Some(&dest)).unwrap();
            assert_eq!(p["changes_required"],false);assert_eq!(apply(&db,"1",&cover,Some(&dest),p["token"].as_str().unwrap(),true).unwrap()["changed"],false);
            assert!(!dest.exists());
        }
    }
    #[test]
    fn stale_review_collision_symlink_hardlink_invalid_image_and_protected_refused(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        let lab=Lab::new("guard");let source=lab.file("source.mp3");let original=include_bytes!("../tests/fixtures/synthetic-silence.mp3");fs::write(&source,original).unwrap();
        let db=catalog_for(&lab,&source,false);let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();
        let dest=lab.file("old.backup");let plan=preview(&db,"1",&cover,Some(&dest)).unwrap();let token=plan["token"].as_str().unwrap();
        fs::write(&dest,b"existing unrelated backup").unwrap();
        assert!(apply(&db,"1",&cover,Some(&dest),token,true).is_err());assert_eq!(fs::read(&dest).unwrap(),b"existing unrelated backup");
        fs::remove_file(&dest).unwrap();
        let changed=lab.file("changed.jpg");jpeg(&changed);fs::copy(&changed,&cover).unwrap();
        assert!(apply(&db,"1",&cover,Some(&dest),token,true).is_err());assert!(!dest.exists());assert_eq!(fs::read(&source).unwrap(),original);
        let too_large=lab.file("oversized.png");File::create(&too_large).unwrap().set_len((ART_MAX+1)as u64).unwrap();assert!(preview(&db,"1",&too_large,Some(&dest)).is_err());
        let review=preview(&db,"1",&cover,Some(&dest)).unwrap();let alternate=lab.file("alternate.mp3");fs::write(&alternate,original).unwrap();
        // An unrelated inode with identical file bytes cannot reuse review.
        fs::rename(&alternate,&source).unwrap();assert!(apply(&db,"1",&cover,Some(&dest),review["token"].as_str().unwrap(),true).is_err());assert!(!dest.exists());
        let f=regular_read(&source).unwrap();let name=c(OsStr::new("user.wapititune_test")).unwrap();let attr=b"synthetic";
        if unsafe{libc::fsetxattr(f.as_raw_fd(),name.as_ptr(),attr.as_ptr().cast(),attr.len(),0)}==0{
            assert!(preview(&db,"1",&cover,Some(&dest)).is_err());assert_eq!(unsafe{libc::fremovexattr(f.as_raw_fd(),name.as_ptr())},0);
        }
        let invalid=lab.file("invalid.png");let data=png();fs::write(&invalid,&data[..33]).unwrap();
        assert!(preview(&db,"1",&invalid,Some(&dest)).is_err());
        fs::set_permissions(&source,fs::Permissions::from_mode(0o400)).unwrap();assert!(preview(&db,"1",&cover,Some(&dest)).is_err());fs::set_permissions(&source,fs::Permissions::from_mode(0o600)).unwrap();
        let alias=lab.file("alias.mp3");fs::hard_link(&source,&alias).unwrap();assert!(preview(&db,"1",&cover,Some(&dest)).is_err());fs::remove_file(&alias).unwrap();
        let moved=lab.file("real.mp3");fs::rename(&source,&moved).unwrap();std::os::unix::fs::symlink(&moved,&source).unwrap();assert!(preview(&db,"1",&cover,Some(&dest)).is_err());assert_eq!(fs::read(&moved).unwrap(),original);
        let protected_lab=Lab::new("protected");let p=protected_lab.file("protected.mp3");fs::write(&p,original).unwrap();let d=catalog_for(&protected_lab,&p,true);
        assert!(preview(&d,"1",&cover,None).is_err());
    }
    #[test]
    fn direct_itl_requires_current_owned_revision_and_exact_mapped_reference(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        use crate::itl_constructor::{create_empty_at,fill_owned_default,edit_native_candidate,NativeEdit};
        let lab=Lab::new("owned-itl");let itl=lab.file("management/Wapititune Library.itl");create_empty_at(&itl).unwrap();
        let media=lab.file("media");fs::DirBuilder::new().mode(0o700).create(&media).unwrap();let song=media.join("silence.flac");
        let original=include_bytes!("../tests/fixtures/synthetic-silence.flac");fs::write(&song,original).unwrap();
        fill_owned_default(&media,&itl,&AtomicBool::new(false),|_,_|{}).unwrap();
        let actual=crate::itl::import_experimental(&itl).unwrap();let id=actual["Tracks"].as_object().unwrap().keys().next().unwrap().clone();
        let itl_bytes=fs::read(&itl).unwrap();let cache=lab.file("cache");
        let index=crate::itl::direct_index(&itl,&cache,&[],&AtomicBool::new(false)).unwrap();
        let db=PathBuf::from(index["catalog"].as_str().unwrap());let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();
        let plan=preview(&db,&id,&cover,None).unwrap();
        assert_eq!(plan["native_owned_revision"]["sha256"],index["sha256"]);assert_eq!(plan["source"],song.to_str().unwrap());
        // Genuine direct index of identical native bytes, but no ownership marker.
        let unowned=lab.file("unowned.itl");fs::copy(&itl,&unowned).unwrap();
        let historical_index=crate::itl::direct_index(&unowned,&cache,&[],&AtomicBool::new(false)).unwrap();
        let historical_db=PathBuf::from(historical_index["catalog"].as_str().unwrap());
        assert!(preview(&historical_db,&id,&cover,None).unwrap_err().contains("Owned native ITL required"));
        let imported=lab.file("historical.sqlite");crate::catalog::build_catalog(&actual,&imported).unwrap();
        assert!(preview(&imported,&id,&cover,None).unwrap_err().contains("Historical ITL projection"));
        // Explicit mapping has to be re-evaluated from current native bytes;
        // success edits only the mapped fixture, not the historical path.
        let mapped=lab.file("mapped");fs::DirBuilder::new().mode(0o700).create(&mapped).unwrap();let mapped_song=mapped.join("silence.flac");fs::write(&mapped_song,original).unwrap();
        let rules=[crate::media_map::Rule{source:media.to_str().unwrap().to_string(),destination:mapped.clone()}];
        let mapped_index=crate::itl::direct_index(&itl,&cache,&rules,&AtomicBool::new(false)).unwrap();
        let mapped_db=PathBuf::from(mapped_index["catalog"].as_str().unwrap());
        let mapped_plan=preview(&mapped_db,&id,&cover,None).unwrap();assert_eq!(mapped_plan["source"],mapped_song.to_str().unwrap());
        let applied=apply(&mapped_db,&id,&cover,None,mapped_plan["token"].as_str().unwrap(),true).unwrap();
        assert_eq!(applied["changed"],true);assert_ne!(fs::read(&mapped_song).unwrap(),original);assert_eq!(fs::read(&song).unwrap(),original);assert_eq!(fs::read(&itl).unwrap(),itl_bytes);
        // A cached row repointed to another file, or swapped PID, is refused
        // despite still carrying the real current ITL metadata.
        let mut fake=crate::catalog::library_metadata(&mapped_db).unwrap();let mut row=crate::catalog::track_metadata(&mapped_db,&id).unwrap();
        row["Location"]=json!(format!("file://{}",song.display()));fake["Tracks"]=json!({});fake["Tracks"][&id]=row;fake["Playlists"]=json!([]);
        let tampered=lab.file("tampered.sqlite");crate::catalog::build_catalog(&fake,&tampered).unwrap();assert!(preview(&tampered,&id,&cover,None).unwrap_err().contains("path differs"));
        fake["Tracks"][&id]["Persistent ID"]=json!("0011223344556677");let wrong_pid=lab.file("wrong-pid.sqlite");crate::catalog::build_catalog(&fake,&wrong_pid).unwrap();
        assert!(preview(&wrong_pid,&id,&cover,None).unwrap_err().contains("identity differs"));
        edit_native_candidate(&itl,index["sha256"].as_str().unwrap(),NativeEdit::CreatePlaylist{name:"Synthetic edit".into(),members:vec![]}).unwrap();
        assert!(preview(&db,&id,&cover,None).unwrap_err().contains("revision changed"));
        assert!(apply(&db,&id,&cover,None,plan["token"].as_str().unwrap(),true).is_err());assert_eq!(fs::read(&song).unwrap(),original);
    }
    #[test]
    fn managed_native_copy_artwork_refuses_without_changing_ledger_or_files(){
        use crate::itl_constructor::{create_empty_at,fill_owned_default,append_native_managed};
        let lab=Lab::new("managed-artwork");let itl=lab.file("management/Wapititune Library.itl");create_empty_at(&itl).unwrap();
        let origins=lab.file("originals");fs::DirBuilder::new().mode(0o700).create(&origins).unwrap();let ordinary=origins.join("a.flac");fs::write(&ordinary,include_bytes!("../tests/fixtures/synthetic-silence.flac")).unwrap();
        fill_owned_default(&origins,&itl,&AtomicBool::new(false),|_,_|{}).unwrap();
        let initial=sha(&fs::read(&itl).unwrap());let source=origins.join("b.mp3");fs::write(&source,include_bytes!("../tests/fixtures/synthetic-silence.mp3")).unwrap();
        let report=append_native_managed(&itl,&initial,&[source.clone()],false,&lab.file("outside-media"),&AtomicBool::new(false),|_,_,_|{}).unwrap();
        let expected=report["managed_copy_ledger_sha256"].as_str().unwrap();let marker=lab.file("management/.Wapititune Library.itl.wapititune-edit-owner.json");let ledger=lab.file(&format!("management/.Wapititune Library.itl.wapititune-copy-{expected}.json"));
        let read=crate::itl::import_experimental(&itl).unwrap();let (id,row)=read["Tracks"].as_object().unwrap().iter().find(|(_,r)|r["Location"].as_str().unwrap_or("").contains("Ajouts-ITL")).unwrap();
        let actual=crate::catalog::decode_local_file_uri(row["Location"].as_str().unwrap()).unwrap();
        let check_paths=[&itl,&marker,&ledger,&source,&actual,&ordinary];let before:Vec<Vec<u8>>=check_paths.iter().map(|p|fs::read(p).unwrap()).collect();
        let index=crate::itl::direct_index(&itl,&lab.file("cache"),&[],&AtomicBool::new(false)).unwrap();let db=PathBuf::from(index["catalog"].as_str().unwrap());let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();
        let db_before=fs::read(&db).unwrap();assert!(preview(&db,id,&cover,None).unwrap_err().contains("copie organisée"));
        assert!(apply(&db,id,&cover,None,"unapproved",true).unwrap_err().contains("copie organisée"));
        assert_eq!(fs::read(&db).unwrap(),db_before);for (p,bytes) in check_paths.iter().zip(before){assert_eq!(fs::read(p).unwrap(),bytes)}
        assert!(crate::itl_constructor::is_native_editable(&itl));
    }
    #[test]
    fn native_revision_race_rolls_back_physical_artwork_without_changing_library(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        use crate::itl_constructor::{create_empty_at,fill_owned_default,edit_native_candidate,NativeEdit};
        let lab=Lab::new("native-race");let itl=lab.file("management/Wapititune Library.itl");create_empty_at(&itl).unwrap();
        let media=lab.file("media");fs::DirBuilder::new().mode(0o700).create(&media).unwrap();let song=media.join("silence.mp3");
        let original=include_bytes!("../tests/fixtures/synthetic-silence.mp3");fs::write(&song,original).unwrap();
        fill_owned_default(&media,&itl,&AtomicBool::new(false),|_,_|{}).unwrap();
        let actual=crate::itl::import_experimental(&itl).unwrap();let id=actual["Tracks"].as_object().unwrap().keys().next().unwrap().clone();
        let index=crate::itl::direct_index(&itl,&lab.file("cache"),&[],&AtomicBool::new(false)).unwrap();
        let db=PathBuf::from(index["catalog"].as_str().unwrap());let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();
        let plan=preview(&db,&id,&cover,None).unwrap();
        let error=apply_inner(&db,&id,&cover,None,plan["token"].as_str().unwrap(),true,&AtomicBool::new(false),||{
            edit_native_candidate(&itl,index["sha256"].as_str().unwrap(),NativeEdit::CreatePlaylist{name:"Concurrent synthetic edit".into(),members:vec![]}).unwrap();
        }).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");assert_eq!(fs::read(&song).unwrap(),original);
        let current=crate::itl::import_experimental(&itl).unwrap();assert!(current["Playlists"].as_array().unwrap().iter().any(|p|p["Name"]=="Concurrent synthetic edit"));
    }
    #[test]
    fn backup_replacement_race_rolls_back_and_never_clobbers_external_backup(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        let lab=Lab::new("backuprace");let source=lab.file("source.mp3");let original=include_bytes!("../tests/fixtures/synthetic-silence.mp3");fs::write(&source,original).unwrap();
        let db=catalog_for(&lab,&source,false);let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();let backup=lab.file("backup");let external=lab.file("external");let unrelated=b"concurrently placed user file";fs::write(&external,unrelated).unwrap();
        let plan=preview(&db,"1",&cover,Some(&backup)).unwrap();
        let error=apply_inner(&db,"1",&cover,Some(&backup),plan["token"].as_str().unwrap(),true,&AtomicBool::new(false),||fs::rename(&external,&backup).unwrap()).unwrap_err();
        assert!(error.contains("Backup path concurrently changed"),"{error}");assert_eq!(fs::read(&source).unwrap(),original);assert_eq!(fs::read(&backup).unwrap(),unrelated);
    }
    #[test]
    fn atomic_exchange_race_rolls_back_external_replacement_without_clobber(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        let lab=Lab::new("race");let source=lab.file("source.flac");let original=include_bytes!("../tests/fixtures/synthetic-silence.flac");fs::write(&source,original).unwrap();
        let db=catalog_for(&lab,&source,false);let cover=lab.file("cover.png");fs::write(&cover,png()).unwrap();let backup=lab.file("old.backup");
        let plan=preview(&db,"1",&cover,Some(&backup)).unwrap();
        let external=lab.file("external-replacement.flac");fs::write(&external,original).unwrap();add_initial_tags(&external,&png());let unrelated=fs::read(&external).unwrap();assert_ne!(unrelated,original);
        let error=apply_inner(&db,"1",&cover,Some(&backup),plan["token"].as_str().unwrap(),true,&AtomicBool::new(false),||fs::rename(&external,&source).unwrap()).unwrap_err();
        assert!(error.contains("rollback completed"),"{error}");assert_eq!(fs::read(&source).unwrap(),unrelated);assert_eq!(fs::read(&backup).unwrap(),original);
    }
}

#[cfg(test)]
mod format_tests{
    use super::*;
    use std::os::unix::fs::DirBuilderExt;
    #[test]
    fn id3v23_unknown_frame_is_preserved_exactly_and_flagged_tag_refused(){
        if !Path::new("/usr/bin/ffmpeg").is_file(){return}
        let dir=std::env::temp_dir().join(stage_name().unwrap());fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}let _cleanup=Cleanup(dir.clone());
        let mp3=dir.join("old.mp3");fs::write(&mp3,include_bytes!("../tests/fixtures/synthetic-silence.mp3")).unwrap();
        let mut original=regular_read(&mp3).unwrap();let l=mp3_layout(&mut original,None).unwrap();original.seek(SeekFrom::Start(l.tail_at)).unwrap();let mut tail=vec![];original.read_to_end(&mut tail).unwrap();
        let frame=|id:&[u8;4],p:&[u8]|{let mut b=id.to_vec();b.extend((p.len()as u32).to_be_bytes());b.extend([0,0]);b.extend(p);b};
        let private=frame(b"PRIV",b"synthetic-owner\0\x01\x02\x03");let title=frame(b"TIT2",b"\0Synthetic ID3v2.3 title");let custom=frame(b"TXXX",b"\0Picard custom test\0Original value");
        let mut tag=vec![];tag.extend(&title);tag.extend(&private);tag.extend(&custom);tag.extend([0;64]);
        let mut bytes=b"ID3\x03\0\0".to_vec();bytes.extend(syncbytes(tag.len()).unwrap());bytes.extend(tag);bytes.extend(&tail);fs::write(&mp3,&bytes).unwrap();
        let img=dir.join("cover.png");let s="89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360606060000000050001a5f645400000000049454e44ae426082";
        fs::write(&img,(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect::<Vec<_>>()).unwrap();
        let db=dir.join("catalog.sqlite");crate::catalog::build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Synthetic","Location":format!("file://{}",mp3.display())}}}),&db).unwrap();
        let p=preview(&db,"1",&img,None).unwrap();let token=p["token"].as_str().unwrap();
        assert!(apply_cancellable(&db,"1",&img,None,token,true,&AtomicBool::new(true)).is_err());assert_eq!(fs::read(&mp3).unwrap(),bytes);
        let result=apply(&db,"1",&img,None,token,true).unwrap();assert!(result["changed"]==true);
        let mut f=regular_read(&mp3).unwrap();let rewritten=mp3_layout(&mut f,None).unwrap();assert_eq!(rewritten.nonfront,vec![title,private,custom]);assert_eq!(rewritten.front_count,1);assert_eq!(sha_at(&mut f,rewritten.tail_at).unwrap(),sha(&tail));
        let mut flagged=fs::read(&mp3).unwrap();flagged[5]=0x80;fs::write(&mp3,&flagged).unwrap();assert!(preview(&db,"1",&img,Some(&dir.join("another.backup"))).is_err());assert_eq!(fs::read(&mp3).unwrap(),flagged);
    }
}
