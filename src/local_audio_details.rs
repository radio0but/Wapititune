// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit, bounded read-only audio properties of one selected local file.
//! These are observations, never ITL metadata updates or decoder support claims.
use lofty::{config::ParseOptions,file::{AudioFile,FileType,TaggedFile},probe::Probe};
use serde_json::{Value,json};
use std::{fs::{self,File,Metadata,OpenOptions},io::{self,BufReader,Read,Seek,SeekFrom},os::unix::fs::{MetadataExt,OpenOptionsExt},path::Path,sync::atomic::{AtomicBool,Ordering}};

const BYTE_BUDGET:u64=8*1024*1024;
const OP_BUDGET:u32=8192;

struct Bounded<'a>{file:BufReader<&'a File>,left:u64,operations:u32,len:u64,pos:u64,cancel:&'a AtomicBool}
impl Bounded<'_>{
    fn step(&mut self)->io::Result<()>{
        if self.cancel.load(Ordering::Relaxed)||self.operations==0{return Err(io::Error::other("Audio inspection interrupted or operation limit reached"))}
        self.operations-=1;Ok(())
    }
}
impl Read for Bounded<'_>{
    fn read(&mut self,out:&mut[u8])->io::Result<usize>{
        self.step()?;
        if out.is_empty(){return Ok(0)}
        if self.pos>=self.len{return Ok(0)}
        if self.left==0{return Err(io::Error::other("Audio inspection byte limit reached"))}
        let n=out.len().min(self.left.min(self.len-self.pos) as usize);
        let got=self.file.read(&mut out[..n])?;self.left-=got as u64;self.pos+=got as u64;Ok(got)
    }
}
impl Seek for Bounded<'_>{
    fn seek(&mut self,from:SeekFrom)->io::Result<u64>{
        self.step()?;
        let pos=match from{SeekFrom::Start(n)=>Some(n),SeekFrom::Current(n)=>self.pos.checked_add_signed(n),SeekFrom::End(n)=>self.len.checked_add_signed(n)}.filter(|n|*n<=self.len).ok_or_else(||io::Error::other("Audio inspection seek outside file"))?;
        self.file.seek(SeekFrom::Start(pos))?;self.pos=pos;Ok(pos)
    }
}
fn same(a:&Metadata,b:&Metadata)->bool{
    a.is_file()&&b.is_file()&&a.dev()==b.dev()&&a.ino()==b.ino()&&a.len()==b.len()&&a.mtime()==b.mtime()&&a.mtime_nsec()==b.mtime_nsec()&&a.ctime()==b.ctime()&&a.ctime_nsec()==b.ctime_nsec()
}
fn path_metadata(path:&Path)->Result<Metadata,String>{
    let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if !meta.is_file()||path.canonicalize().ok().as_deref()!=Some(path){return Err("Only an exact local regular file path is inspected; links are refused".into())}
    Ok(meta)
}
fn inspect(file:&File,len:u64,cancel:&AtomicBool)->Result<(TaggedFile,&'static str,Option<String>),String>{
    let options=ParseOptions::new().read_tags(false).read_cover_art(false).read_properties(true);
    let probe=Probe::new(Bounded{file:BufReader::new(file),left:BYTE_BUDGET,operations:OP_BUDGET,len,pos:0,cancel}).guess_file_type().map_err(|e|e.to_string())?;
    let kind=probe.file_type().ok_or("Unrecognized audio container")?;
    let (container,codec)=match kind{
        FileType::Mp4|FileType::Mpeg|FileType::Wav=>{
            let mut reader=probe.into_inner();reader.seek(SeekFrom::Start(0)).map_err(|e|e.to_string())?;
            return match kind{
                FileType::Mp4=>{
                    let f=lofty::mp4::Mp4File::read_from(&mut reader,options).map_err(|e|e.to_string())?;
                    if f.properties().is_drm_protected(){return Err("Protected media is not inspected".into())}
                    let codec=f.properties().codec().map(|c|format!("{c:?}"));
                    Ok((f.into(),"MPEG-4",codec))
                }
                FileType::Mpeg=>{
                    let f=lofty::mpeg::MpegFile::read_from(&mut reader,options).map_err(|e|e.to_string())?;
                    let codec=Some(format!("MPEG Audio {:?}",f.properties().layer()));
                    Ok((f.into(),"MPEG audio",codec))
                }
                FileType::Wav=>{
                    let f=lofty::iff::wav::WavFile::read_from(&mut reader,options).map_err(|e|e.to_string())?;
                    let codec=match f.properties().format(){
                        lofty::iff::wav::WavFormat::PCM=>Some("PCM".into()),
                        lofty::iff::wav::WavFormat::IEEE_FLOAT=>Some("IEEE floating-point".into()),
                        lofty::iff::wav::WavFormat::Other(_)=>None,
                    };
                    Ok((f.into(),"WAV / RIFF",codec))
                }
                _=>unreachable!(),
            }
        }
        FileType::Flac=>("FLAC",Some("FLAC")),
        FileType::Vorbis=>("Ogg",Some("Vorbis")),
        FileType::Opus=>("Ogg",Some("Opus")),
        FileType::Speex=>("Ogg",Some("Speex")),
        FileType::Aac=>("ADTS",Some("AAC")),
        FileType::Aiff=>("AIFF",None),
        FileType::Ape=>("APE",Some("Monkey's Audio")),
        FileType::Mpc=>("Musepack",Some("Musepack")),
        FileType::Dff=>("DSDIFF",Some("DSD")),
        FileType::Dsf=>("DSF",Some("DSD")),
        FileType::WavPack=>("WavPack",Some("WavPack")),
        _=>return Err("Audio container not supported by this inspection".into()),
    };
    let data=probe.options(options).read().map_err(|e|e.to_string())?;
    Ok((data,container,codec.map(str::to_owned)))
}

pub fn inspect_track(catalog:&Path,id:&str,cancel:&AtomicBool)->Result<Value,String>{
    let raw=crate::catalog::track_metadata(catalog,id)?;
    if crate::media_categories::protected(&raw){return Err("Protected media is not inspected".into())}
    if !matches!(crate::media_categories::category(&raw).0,"music"|"audiobooks"|"podcasts"){
        return Err("Local technical inspection currently supports audio, not video or books".into())
    }
    let location=raw["Location"].as_str().ok_or("No local media location")?;
    let path=crate::catalog::decode_local_file_uri(location)?;
    let expected=path_metadata(&path)?;
    let file=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(&path).map_err(|e|e.to_string())?;
    let before=file.metadata().map_err(|e|e.to_string())?;
    if !same(&expected,&before){return Err("Media changed while opening".into())}
    let (data,container,codec)=inspect(&file,before.len(),cancel)?;
    let p=data.properties();
    if p.sample_rate().filter(|n|*n>0).is_none()||p.channels().filter(|n|*n>0).is_none(){return Err("No verified audio properties available".into())}
    if cancel.load(Ordering::Relaxed)||!same(&before,&file.metadata().map_err(|e|e.to_string())?)||!same(&before,&path_metadata(&path)?){
        return Err("Inspection cancelled or local source changed".into())
    }
    if crate::catalog::track_metadata(catalog,id)?!=raw{return Err("Selected library record changed during inspection".into())}
    Ok(json!({"track_id":id,"location":location,"container":container,"codec":codec,
        "duration_ms":u64::try_from(p.duration().as_millis()).ok(),"size":before.len(),"audio_bitrate":p.audio_bitrate(),
        "sample_rate":p.sample_rate(),"channels":p.channels(),"bit_depth":p.bit_depth(),"read_only":true}))
}
