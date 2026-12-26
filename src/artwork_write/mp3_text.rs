// SPDX-License-Identifier: AGPL-3.0-only
//! Strict scalar set-only ID3v2.3/2.4 profile. No secondary ID3v1/APE or
//! flagged/ambiguous frames. Preserve every unrelated raw frame, byte order,
//! original zero padding and complete MP3 tail.
use super::{err,syncsafe,syncbytes,TAG_MAX};
use serde_json::{Value,json};
use std::{collections::BTreeMap,fs::File,io::{Read,Seek,SeekFrom}};
const FRAME_MAX:usize=65_536;
const TEXT_MAX:usize=64*1024;
const FIELDS:&[(&str,&[u8;4])]=&[
    ("Name",b"TIT2"),("Artist",b"TPE1"),("Album",b"TALB"),("Album Artist",b"TPE2"),
    ("Genre",b"TCON"),("Track Number",b"TRCK"),
];
fn frame_id(name:&str,major:u8)->Option<&'static [u8;4]>{
    if name=="Year"{Some(if major==3{b"TYER"}else{b"TDRC"})}
    else{FIELDS.iter().find(|(k,_)|*k==name).map(|(_,id)|*id)}
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct RawTag{major:u8,frames:Vec<Vec<u8>>,padding:usize,tail_at:u64}
fn ending(f:&mut File,n:usize)->Result<Option<Vec<u8>>,String>{
    let len=f.metadata().map_err(err)?.len();
    if len<n as u64{return Ok(None)}
    f.seek(SeekFrom::End(-(n as i64))).map_err(err)?;
    let mut b=vec![0;n];f.read_exact(&mut b).map_err(err)?;Ok(Some(b))
}
fn refuse_secondary(f:&mut File)->Result<(),String>{
    if ending(f,128)?.is_some_and(|b|b.starts_with(b"TAG")){
        return Err("ID3v1 secondary tag may conflict with ID3v2; no physical text edit".into())
    }
    if ending(f,32)?.is_some_and(|b|b.starts_with(b"APETAGEX")){
        return Err("APEv2 secondary tag may conflict; no physical text edit".into())
    }
    if ending(f,9)?.is_some_and(|b|b.as_slice()==b"LYRICS200"||b.as_slice()==b"LYRICSEND")||ending(f,10)?.is_some_and(|b|b.starts_with(b"3DI")){
        return Err("Secondary Lyrics3 or trailing ID3v2 tag; no physical text edit".into())
    }
    Ok(())
}
fn read_tag(f:&mut File)->Result<RawTag,String>{
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    let mut h=[0;10];f.read_exact(&mut h).map_err(err)?;
    if &h[..3]!=b"ID3"||!matches!(h[3],3|4)||h[4]!=0||h[5]!=0{
        return Err("Existing plain ID3v2.3/v2.4 only; unsync, extended, footer or other header flags refused".into())
    }
    let major=h[3];
    let n=syncsafe(&h[6..10])?;if n>TAG_MAX{return Err("ID3 tag exceeds 32 MiB".into())}
    let mut body=vec![0;n];f.read_exact(&mut body).map_err(err)?;let tail_at=(10+n)as u64;
    let mut sync=[0;2];f.read_exact(&mut sync).map_err(err)?;
    if sync[0]!=0xff||sync[1]&0xe0!=0xe0{return Err("No MPEG audio header immediately after ID3".into())}
    refuse_secondary(f)?;
    let mut at=0;let mut frames=vec![];let mut padding=0;
    while at<body.len(){
        if body[at]==0{
            if body[at..].iter().any(|b|*b!=0){return Err("Nonzero bytes inside ID3 padding".into())}
            padding=body.len()-at;break
        }
        if frames.len()>=FRAME_MAX{return Err("ID3 frame count limit".into())}
        let head=body.get(at..at+10).ok_or("Truncated ID3 frame header")?;
        if !head[..4].iter().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()){return Err("Invalid ID3 frame identifier".into())}
        if head[8]!=0||head[9]!=0{return Err("ID3 frame flags (including unsync/compression/grouping) refused".into())}
        let len=if major==3{u32::from_be_bytes(head[4..8].try_into().unwrap())as usize}else{syncsafe(&head[4..8])?};
        if len==0{return Err("Zero-length ID3 frame unsupported".into())}
        let end=at.checked_add(10+len).filter(|v|*v<=body.len()).ok_or("Truncated ID3 frame body")?;
        frames.push(body[at..end].to_vec());at=end;
    }
    Ok(RawTag{major,frames,padding,tail_at})
}
fn encode_tag(tag:&RawTag)->Result<Vec<u8>,String>{
    let mut total=tag.padding;
    for frame in &tag.frames{total=total.checked_add(frame.len()).filter(|n|*n<=TAG_MAX).ok_or("Resulting ID3 body limit exceeded")?}
    let mut out=vec![b'I',b'D',b'3',tag.major,0,0];out.extend(syncbytes(total)?);
    for frame in &tag.frames{out.extend(frame)}
    out.resize(10+total,0);Ok(out)
}
fn ensure_scalar(s:String)->Result<String,String>{
    if s.chars().any(|c|c.is_control()||c=='\u{feff}'||c=='\u{fffe}'){
        return Err("ID3 scalar contains control, multiple-value separator or ambiguous BOM".into())
    }
    Ok(s)
}
fn utf16_units(enc:u8,data:&[u8])->Result<Vec<u16>,String>{
    let (little,body)=if enc==1{
        if data.starts_with(&[0xff,0xfe]){(true,&data[2..])}
        else if data.starts_with(&[0xfe,0xff]){(false,&data[2..])}
        else{return Err("ID3 UTF-16 BOM required".into())}
    }else{(false,data)};
    if body.len()%2!=0{return Err("Odd ID3 UTF-16 byte count".into())}
    Ok(body.chunks_exact(2).map(|u|if little{u16::from_le_bytes([u[0],u[1]])}else{u16::from_be_bytes([u[0],u[1]])}).collect())
}
fn scalar(frame:&[u8],major:u8)->Result<String,String>{
    if frame.len()>TEXT_MAX+10{return Err("Selected ID3 text frame exceeds 64 KiB".into())}
    let enc=*frame.get(10).ok_or("Missing ID3 text encoding")?;
    let data=&frame[11..];
    let s=match enc{
        0|3 if enc==0||major==4=>{
            let b=data.strip_suffix(&[0]).unwrap_or(data);
            if b.contains(&0){return Err("Multiple values in selected ID3 text frame".into())}
            if enc==0{b.iter().map(|v|char::from(*v)).collect()}else{std::str::from_utf8(b).map_err(|_|"Invalid ID3 UTF-8 scalar")?.to_owned()}
        },
        1|2 if enc==1||major==4=>{
            let mut units=utf16_units(enc,data)?;
            if units.last()==Some(&0){units.pop();}
            if units.contains(&0){return Err("Multiple values in selected ID3 UTF-16 frame".into())}
            String::from_utf16(&units).map_err(|_|"Invalid ID3 UTF-16 scalar")?
        },
        _=>return Err("Unsupported ID3 encoding for this tag version".into())
    };
    ensure_scalar(s)
}
// TXXX can be custom metadata (which remains raw), but if its description
// aliases a selected text field then independent readers can disagree.
fn txxx_description(frame:&[u8],major:u8)->Result<String,String>{
    if frame.len()>TAG_MAX{return Err("TXXX size limit".into())}
    let enc=*frame.get(10).ok_or("Missing TXXX encoding")?;let data=&frame[11..];
    let description=match enc{
        0|3 if enc==0||major==4=>{
            let end=data.iter().position(|b|*b==0).ok_or("Missing TXXX description terminator")?;
            if end>TEXT_MAX{return Err("TXXX description limit".into())}
            if enc==0{data[..end].iter().map(|v|char::from(*v)).collect()}else{std::str::from_utf8(&data[..end]).map_err(|_|"Invalid UTF-8 TXXX description")?.to_owned()}
        },
        1|2 if enc==1||major==4=>{
            // Find first code-unit terminator only; the custom value is not
            // interpreted or rewritten and may be a legitimate multi-value.
            let offset=if enc==1{if !data.starts_with(&[0xff,0xfe])&&!data.starts_with(&[0xfe,0xff]){return Err("TXXX UTF-16 BOM required".into())}2}else{0};
            let end=data[offset..].chunks_exact(2).position(|v|v==[0,0]).map(|i|offset+i*2).ok_or("Missing TXXX UTF-16 description terminator")?;
            if end>TEXT_MAX{return Err("TXXX description limit".into())}
            String::from_utf16(&utf16_units(enc,&data[..end])?).map_err(|_|"Invalid TXXX UTF-16 description")?
        },
        _=>return Err("Unsupported TXXX encoding".into())
    };
    ensure_scalar(description)
}
fn alias_for(description:&str,name:&str)->bool{
    let key=description.trim().to_ascii_uppercase();
    match name{
        "Name"=>matches!(key.as_str(),"TITLE"|"NAME"),
        "Artist"=>matches!(key.as_str(),"ARTIST"|"ARTISTS"|"TRACK ARTIST"|"TRACKARTIST"),
        "Album"=>key=="ALBUM",
        "Album Artist"=>matches!(key.as_str(),"ALBUMARTIST"|"ALBUM ARTIST"|"ALBUM ARTISTS"|"ALBUMARTISTS"),
        "Genre"=>matches!(key.as_str(),"GENRE"|"GENRES"),
        "Track Number"=>matches!(key.as_str(),"TRACK"|"TRACKNUMBER"|"TRACK NUMBER"),
        "Year"=>matches!(key.as_str(),"DATE"|"YEAR"|"RECORDINGDATE"|"RECORDING DATE"),
        _=>false
    }
}
fn matches<'a>(tag:&'a RawTag,id:&[u8;4])->Vec<(usize,&'a Vec<u8>)>{
    tag.frames.iter().enumerate().filter(|(_,f)|&f[..4]==id).collect()
}
fn strict_value(name:&str,s:&str)->Result<(),String>{
    if name=="Artist"||name=="Album Artist"||name=="Genre"{
        if s.contains(['/', ';']){return Err(format!("{name} has ambiguous multi-value separators; no edit"))}
    }
    if name=="Genre"&&(s.trim_start().starts_with('(')||(!s.is_empty()&&s.bytes().all(|b|b.is_ascii_digit()))){
        return Err("Numeric or compound ID3 genre; no edit".into())
    }
    if name=="Track Number"&&(!s.bytes().all(|b|b.is_ascii_digit())||!s.parse::<u32>().is_ok_and(|n|(1..=65535).contains(&n))){
        return Err("Track number contains total or unsupported value; no edit".into())
    }
    if name=="Year"&&(s.len()!=4||!s.bytes().all(|b|b.is_ascii_digit())||!s.parse::<u32>().is_ok_and(|n|(1000..=9999).contains(&n))){
        return Err("Full date or non-year ID3 value; no edit".into())
    }
    Ok(())
}
fn make_frame(major:u8,id:&[u8;4],value:&str)->Result<Vec<u8>,String>{
    let mut payload=vec![];
    if major==3{
        payload.extend([1,0xff,0xfe]);
        for u in value.encode_utf16(){payload.extend(u.to_le_bytes())}
    }else{payload.push(3);payload.extend(value.as_bytes())}
    if payload.len()>TEXT_MAX{return Err("Resulting ID3 text frame exceeds limit".into())}
    let mut frame=id.to_vec();
    frame.extend(if major==3{(payload.len()as u32).to_be_bytes()}else{syncbytes(payload.len())?});
    frame.extend([0,0]);frame.extend(payload);Ok(frame)
}
fn unrelated(tag:&RawTag,desired:&BTreeMap<String,String>)->Vec<Vec<u8>>{
    tag.frames.iter().filter(|f|!desired.keys().any(|name|frame_id(name,tag.major).is_some_and(|id|&f[..4]==id))).cloned().collect()
}
fn validate_aliases(tag:&RawTag,desired:&BTreeMap<String,String>)->Result<(),String>{
    if desired.contains_key("Year"){
        let conflicts=if tag.major==3{[b"TDRC",b"TDAT",b"TIME",b"TRDA"]}else{[b"TYER",b"TDAT",b"TIME",b"TRDA"]};
        if tag.frames.iter().any(|f|conflicts.iter().any(|id|&f[..4]==*id)){
            return Err("Conflicting or compound ID3 recording-date frames; no year edit".into())
        }
    }
    for f in tag.frames.iter().filter(|f|&f[..4]==b"TXXX"){
        let desc=txxx_description(f,tag.major)?;
        if desired.keys().any(|k|alias_for(&desc,k)){
            return Err(format!("Custom TXXX field aliases selected standard text: {desc}; no edit"))
        }
    }
    Ok(())
}
pub(super) struct TextPlan{
    pub(super) prefix:Vec<u8>,pub(super) tail_at:u64,pub(super) desired:BTreeMap<String,String>,
    pub(super) changes:Value,pub(super) changed:bool,pub(super) major:u8,
    expected:RawTag,unrelated:Vec<Vec<u8>>,
}
pub(super) fn plan(f:&mut File,patch:&Value)->Result<TextPlan,String>{
    let desired=super::flac_text::validate_patch(patch)?;
    let mut tag=read_tag(f)?;
    validate_aliases(&tag,&desired)?;
    let untouched=unrelated(&tag,&desired);
    let mut changes=serde_json::Map::new();let mut changed=false;
    for(name,value)in &desired{
        ensure_scalar(value.clone())?;strict_value(name,value)?;
        let id=frame_id(name,tag.major).ok_or("Unknown ID3 field")?;
        let indexes=tag.frames.iter().enumerate().filter(|(_,f)|&f[..4]==id).map(|(i,_)|i).collect::<Vec<_>>();
        if indexes.len()>1{return Err(format!("Duplicate ID3 {name} frames; no destructive merge"))}
        let old=if let Some(i)=indexes.first(){
            let old=scalar(&tag.frames[*i],tag.major)?;
            strict_value(name,&old)?;
            if old!=*value{let new=make_frame(tag.major,id,value)?;tag.frames[*i]=new;changed=true}
            Some(old)
        }else{tag.frames.push(make_frame(tag.major,id,value)?);changed=true;None};
        changes.insert(name.clone(),json!({"previous":old,"proposed":value}));
    }
    if tag.frames.len()>FRAME_MAX{return Err("Resulting ID3 frame count limit".into())}
    let prefix=encode_tag(&tag)?;
    Ok(TextPlan{prefix,tail_at:tag.tail_at,major:tag.major,desired,changes:Value::Object(changes),changed,expected:tag,unrelated:untouched})
}
pub(super) fn verify(f:&mut File,p:&TextPlan)->Result<u64,String>{
    let after=read_tag(f)?;
    if after.major!=p.expected.major||after.padding!=p.expected.padding||after.frames!=p.expected.frames||
        unrelated(&after,&p.desired)!=p.unrelated{return Err("Staged ID3 raw frames/order/padding differ from exact plan; no edit".into())}
    validate_aliases(&after,&p.desired)?;
    for(name,expected)in &p.desired{
        let id=frame_id(name,after.major).ok_or("Unknown verified ID3 field")?;
        let found=matches(&after,id);
        if found.len()!=1||scalar(found[0].1,after.major)?!=*expected{return Err(format!("ID3 raw read-back mismatch: {name}"))}
    }
    Ok(after.tail_at)
}
