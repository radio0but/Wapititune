// SPDX-License-Identifier: AGPL-3.0-only
//! Strict FLAC VorbisComment set-only patch. Keep the original vendor, every
//! unrelated entry byte-for-byte, block order/type/payload and audio body.
use super::{err,TAG_MAX};
use serde_json::{Value,json};
use std::{collections::BTreeMap,fs::File,io::{Read,Seek,SeekFrom}};
const COMMENT_MAX:usize=8*1024*1024;
const VALUE_MAX:usize=4096;
const ENTRY_MAX:usize=65_536;
const FIELDS:&[(&str,&str)]=&[
    ("Name","TITLE"),("Artist","ARTIST"),("Album","ALBUM"),("Album Artist","ALBUMARTIST"),
    ("Genre","GENRE"),("Track Number","TRACKNUMBER"),("Year","DATE"),
];
#[derive(Clone,Debug,PartialEq,Eq)]
struct Blocks{blocks:Vec<(u8,Vec<u8>)>,tail_at:u64}
fn read_blocks(f:&mut File)->Result<Blocks,String>{
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    let mut magic=[0;4];f.read_exact(&mut magic).map_err(err)?;
    if &magic!=b"fLaC"{return Err("Native FLAC envelope required; leading ID3/other containers are unsupported".into())}
    let mut blocks=vec![];let mut total=4usize;
    for i in 0..128{
        let mut h=[0;4];f.read_exact(&mut h).map_err(err)?;
        let typ=h[0]&0x7f;let last=h[0]&0x80!=0;let n=u32::from_be_bytes([0,h[1],h[2],h[3]])as usize;
        total=total.checked_add(n+4).filter(|v|*v<=TAG_MAX).ok_or("FLAC metadata limit exceeded")?;
        if typ==127||(i==0&&(typ!=0||n!=34))||(i>0&&typ==0){return Err("Invalid FLAC metadata sequence".into())}
        let mut p=vec![0;n];f.read_exact(&mut p).map_err(err)?;
        blocks.push((typ,p));
        if last{return Ok(Blocks{blocks,tail_at:f.stream_position().map_err(err)?})}
    }
    Err("FLAC metadata block limit".into())
}
fn encode_blocks(blocks:&[(u8,Vec<u8>)])->Result<Vec<u8>,String>{
    let mut prefix=b"fLaC".to_vec();let count=blocks.len();
    for(i,(typ,p))in blocks.iter().enumerate(){
        if p.len()>=1<<24{return Err("FLAC metadata block exceeds format limit".into())}
        prefix.push(*typ|if i+1==count{0x80}else{0});prefix.extend(&(p.len()as u32).to_be_bytes()[1..]);prefix.extend(p);
        if prefix.len()>TAG_MAX{return Err("Resulting FLAC metadata exceeds limit".into())}
    }
    Ok(prefix)
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Comments{vendor:Vec<u8>,entries:Vec<Vec<u8>>}
fn take_u32(b:&[u8],at:&mut usize)->Result<usize,String>{
    let end=at.checked_add(4).ok_or("Vorbis comment offset overflow")?;
    let raw=b.get(*at..end).ok_or("Truncated Vorbis comment length")?;
    *at=end;Ok(u32::from_le_bytes(raw.try_into().unwrap())as usize)
}
fn take_bytes(b:&[u8],at:&mut usize,n:usize)->Result<Vec<u8>,String>{
    let end=at.checked_add(n).ok_or("Vorbis comment length overflow")?;
    let raw=b.get(*at..end).ok_or("Truncated Vorbis comment payload")?;
    *at=end;Ok(raw.to_vec())
}
fn entry_parts(entry:&[u8])->Result<(&[u8],&str),String>{
    let i=entry.iter().position(|b|*b==b'=').filter(|v|*v>0).ok_or("Malformed Vorbis field")?;
    let key=&entry[..i];
    if key.iter().any(|b|!(0x20..=0x7d).contains(b)){return Err("Invalid Vorbis field name".into())}
    let val=std::str::from_utf8(&entry[i+1..]).map_err(|_|"Invalid UTF-8 Vorbis value; no edit")?;
    Ok((key,val))
}
fn decode_comments(b:&[u8])->Result<Comments,String>{
    if b.len()>COMMENT_MAX{return Err("Vorbis comment block exceeds 8 MiB".into())}
    let mut at=0;let n=take_u32(b,&mut at)?;
    if n>65_536{return Err("Vorbis vendor string too large".into())}
    let vendor=take_bytes(b,&mut at,n)?;
    std::str::from_utf8(&vendor).map_err(|_|"Invalid Vorbis vendor UTF-8")?;
    let n=take_u32(b,&mut at)?;
    if n>ENTRY_MAX||n>(b.len().saturating_sub(at))/4{return Err("Invalid Vorbis comment count".into())}
    let mut entries=Vec::with_capacity(n);
    for _ in 0..n{
        let len=take_u32(b,&mut at)?;
        let entry=take_bytes(b,&mut at,len)?;
        entry_parts(&entry)?;
        entries.push(entry);
    }
    if at!=b.len(){return Err("Unrecognized trailing bytes in Vorbis comment block; no edit".into())}
    Ok(Comments{vendor,entries})
}
fn encode_comments(c:&Comments)->Result<Vec<u8>,String>{
    let mut out=vec![];out.extend((c.vendor.len() as u32).to_le_bytes());out.extend(&c.vendor);
    out.extend((c.entries.len()as u32).to_le_bytes());
    for e in &c.entries{
        out.extend((e.len()as u32).to_le_bytes());out.extend(e);
        if out.len()>COMMENT_MAX{return Err("Resulting Vorbis comment block exceeds limit".into())}
    }
    Ok(out)
}
fn field_matches(key:&[u8],canonical:&str)->bool{
    key.eq_ignore_ascii_case(canonical.as_bytes())||(canonical=="ALBUMARTIST"&&key.eq_ignore_ascii_case(b"ALBUM ARTIST"))||(canonical=="DATE"&&key.eq_ignore_ascii_case(b"YEAR"))
}
fn matching(entries:&[Vec<u8>],field:&str)->Result<Vec<usize>,String>{
    entries.iter().enumerate().filter_map(|(i,e)|match entry_parts(e){
        Ok((key,_)) if field_matches(key,field)=>Some(Ok(i)),
        Ok(_)=>None,Err(e)=>Some(Err(e))
    }).collect()
}
pub(super) fn validate_patch(patch:&Value)->Result<BTreeMap<String,String>,String>{
    let object=patch.as_object().filter(|m|!m.is_empty()&&m.len()<=FIELDS.len()).ok_or("Choose one or more supported text fields")?;
    let mut result=BTreeMap::new();
    for(k,v)in object{
        if !FIELDS.iter().any(|(field,_)|*field==k){return Err(format!("Unsupported physical text field: {k}"))}
        let text=match k.as_str(){
            "Track Number"|"Year"=>{
                let n=v.as_u64().ok_or("Track Number and Year must be explicit positive integers")?;
                if (k=="Year"&&!(1000..=9999).contains(&n))||(k=="Track Number"&&!(1..=65535).contains(&n)){return Err(format!("Invalid {k}"))}
                n.to_string()
            },
            _=>{
                let t=v.as_str().ok_or("Text patch values must be strings")?;
                if t.trim().is_empty()||t.len()>VALUE_MAX||t.chars().any(char::is_control){return Err(format!("Empty, oversized or control-containing field: {k}"))}
                t.to_owned()
            }
        };
        result.insert(k.clone(),text);
    }
    Ok(result)
}
fn comment_index(blocks:&[(u8,Vec<u8>)])->Result<usize,String>{
    let mut indexes=blocks.iter().enumerate().filter(|(_,b)|b.0==4).map(|(i,_)|i);
    let n=indexes.next().ok_or("A single existing Vorbis comment block is required")?;
    if indexes.next().is_some(){return Err("Multiple Vorbis comment blocks; no edit".into())}Ok(n)
}
fn simple_integer(s:&str,max:u64)->bool{!s.is_empty()&&s.bytes().all(|c|c.is_ascii_digit())&&s.parse::<u64>().is_ok_and(|v|v>0&&v<=max)}
pub(super) struct TextPlan{
    pub(super) prefix:Vec<u8>,pub(super) tail_at:u64,pub(super) desired:BTreeMap<String,String>,
    pub(super) changes:Value,pub(super) changed:bool,
    expected_blocks:Vec<(u8,Vec<u8>)>,comment_at:usize,
    vendor:Vec<u8>,unrelated:Vec<Vec<u8>>,
}
fn unrelated_comments(c:&Comments,desired:&BTreeMap<String,String>)->Result<Vec<Vec<u8>>,String>{
    let fields=FIELDS.iter().filter(|(name,_)|desired.contains_key(*name)).map(|(_,f)|*f).collect::<Vec<_>>();
    c.entries.iter().filter_map(|e|match entry_parts(e){
        Ok((key,_)) if fields.iter().any(|field|field_matches(key,field))=>None,
        Ok(_)=>Some(Ok(e.clone())),Err(e)=>Some(Err(e))
    }).collect()
}
pub(super) fn plan(f:&mut File,patch:&Value)->Result<TextPlan,String>{
    let desired=validate_patch(patch)?;
    let mut original=read_blocks(f)?;
    let at=comment_index(&original.blocks)?;
    let mut comments=decode_comments(&original.blocks[at].1)?;
    let vendor=comments.vendor.clone();let unrelated=unrelated_comments(&comments,&desired)?;
    let mut changes=serde_json::Map::new();let mut changed=false;
    for (name,canonical) in FIELDS {
        let Some(value)=desired.get(*name)else{continue};
        let indexes=matching(&comments.entries,canonical)?;
        if indexes.len()>1{return Err(format!("{name} has multiple values or aliases; no destructive merge"))}
        let old=if let Some(i)=indexes.first(){
            let (key,old)=entry_parts(&comments.entries[*i])?;
            // Do not discard track totals stored in the same field, or a
            // complete date (month/day) by rewriting it as only a year.
            if *name=="Track Number"&&!simple_integer(old,65535){return Err("Track Number contains a total or unsupported value; no edit".into())}
            if *name=="Year"&&(old.len()!=4||!simple_integer(old,9999)||old.parse::<u64>().unwrap_or(0)<1000){return Err("DATE contains a complete date or non-year value; no edit".into())}
            let old=old.to_owned();
            if old!=*value{
                let mut new=key.to_vec();new.push(b'=');new.extend(value.as_bytes());
                comments.entries[*i]=new;changed=true
            }
            Some(old)
        }else{
            let mut new=canonical.as_bytes().to_vec();new.push(b'=');new.extend(value.as_bytes());
            comments.entries.push(new);changed=true;None
        };
        changes.insert((*name).into(),json!({"previous":old,"proposed":value}));
    }
    if comments.entries.len()>ENTRY_MAX{return Err("Resulting Vorbis comment count limit".into())}
    original.blocks[at].1=encode_comments(&comments)?;
    let prefix=encode_blocks(&original.blocks)?;
    Ok(TextPlan{prefix,tail_at:original.tail_at,desired,changes:Value::Object(changes),changed,expected_blocks:original.blocks,comment_at:at,vendor,unrelated})
}
pub(super) fn verify(f:&mut File,p:&TextPlan)->Result<u64,String>{
    let after=read_blocks(f)?;
    if after.blocks!=p.expected_blocks||comment_index(&after.blocks)?!=p.comment_at{return Err("FLAC staged block payload/order differs from exact plan; no edit".into())}
    let comments=decode_comments(&after.blocks[p.comment_at].1)?;
    if comments.vendor!=p.vendor||unrelated_comments(&comments,&p.desired)?!=p.unrelated{return Err("Vorbis vendor or unrelated entries changed; no edit".into())}
    for (name,canonical) in FIELDS{
        let Some(expected)=p.desired.get(*name)else{continue};
        let indexes=matching(&comments.entries,canonical)?;
        if indexes.len()!=1||entry_parts(&comments.entries[indexes[0]])?.1!=expected{return Err(format!("Vorbis read-back mismatch: {name}"))}
    }
    Ok(after.tail_at)
}
