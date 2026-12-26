// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit metadata-only MusicBrainz disc lookup. Never reads optical media,
//! opens a device, submits data, downloads audio/artwork or selects an edition.
use crate::{cd_rip::Disc,cd_rip_execute::Toc};
use serde::{Serialize,Deserialize};
use serde_json::Value;
use std::{process::Command,sync::atomic::{AtomicBool,Ordering}};
const MAX_BODY:usize=1024*1024;
const MAX_RELEASES:usize=100;
const MAX_CANDIDATES:usize=100;

fn frames(toc:&Toc)->Result<Vec<u32>,String>{
    // Existing guarded reader reports inclusive first/last LSN. Only an
    // ordinary contiguous audio CD with tracks 1..N is supported initially.
    // Mixed/multisession CDs require a separately verified audio leadout.
    toc.placeholder_disc()?;
    if toc.tracks.len()>99||toc.tracks.is_empty(){return Err("TOC non prise en charge".into())}
    let mut offsets=Vec::new();
    for (i,t) in toc.tracks.iter().enumerate(){
        if !t.audio||t.number as usize!=i+1||i>0&&toc.tracks[i-1].last_sector.checked_add(1)!=Some(t.first_sector){
            return Err("TOC mixte ou non contiguë : métadonnées manuelles".into())
        }
        offsets.push(u32::try_from(t.first_sector).map_err(|_|"Secteur invalide")?.checked_add(150).ok_or("Secteur invalide")?);
    }
    let leadout=u32::try_from(toc.tracks.last().unwrap().last_sector).map_err(|_|"Secteur invalide")?.checked_add(151).ok_or("Secteur invalide")?;
    // Maximum supported CD extent, not just the sum of track lengths.
    if leadout>500_150{return Err("TOC au-delà de la limite".into())}
    offsets.insert(0,leadout);
    Ok(offsets)
}
// SHA-1 is mandated by the MusicBrainz identifier format, NOT used for
// authentication, security or signatures. This dependency-free routine is
// bounded to the formatted TOC, validated against the published vector.
fn sha1(input:&[u8])->[u8;20]{
    let mut data=input.to_vec();let bits=(data.len() as u64)*8;
    data.push(0x80);while data.len()%64!=56{data.push(0)}data.extend_from_slice(&bits.to_be_bytes());
    let mut h=[0x67452301u32,0xefcdab89,0x98badcfe,0x10325476,0xc3d2e1f0];
    for block in data.chunks_exact(64){
        let mut w=[0u32;80];
        for (i,v) in block.chunks_exact(4).enumerate(){w[i]=u32::from_be_bytes(v.try_into().unwrap())}
        for i in 16..80{w[i]=(w[i-3]^w[i-8]^w[i-14]^w[i-16]).rotate_left(1)}
        let [mut a,mut b,mut c,mut d,mut e]=h;
        for (i,word) in w.iter().enumerate(){
            let (f,k)=match i{0..=19=>((b&c)|(!b&d),0x5a827999),20..=39=>(b^c^d,0x6ed9eba1),40..=59=>((b&c)|(b&d)|(c&d),0x8f1bbcdc),_=>(b^c^d,0xca62c1d6)};
            let v=a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            e=d;d=c;c=b.rotate_left(30);b=a;a=v;
        }
        for (x,v) in h.iter_mut().zip([a,b,c,d,e]){*x=x.wrapping_add(v)}
    }
    let mut out=[0u8;20];for (i,v) in h.iter().enumerate(){out[i*4..(i+1)*4].copy_from_slice(&v.to_be_bytes())}out
}
fn mb_base64(hash:&[u8;20])->String{
    const A:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._";
    let mut out=String::with_capacity(28);
    for chunk in hash.chunks(3){
        let n=(u32::from(chunk[0])<<16)|(u32::from(*chunk.get(1).unwrap_or(&0))<<8)|u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(A[((n>>18)&63) as usize] as char);out.push(A[((n>>12)&63) as usize] as char);
        out.push(if chunk.len()>1{A[((n>>6)&63) as usize] as char}else{'-'});
        out.push(if chunk.len()>2{A[(n&63) as usize] as char}else{'-'});
    }
    out
}
pub fn disc_id(toc:&Toc)->Result<String,String>{
    let f=frames(toc)?;
    let mut data=format!("01{:02X}",toc.tracks.len());
    for i in 0..100{data.push_str(&format!("{:08X}",f.get(i).copied().unwrap_or(0)))}
    Ok(mb_base64(&sha1(data.as_bytes())))
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct ReleasePreview{
    pub disc_id:String,pub release_mbid:String,pub medium_position:u32,pub media_count:u32,
    pub country:String,pub date:String,pub barcode:String,pub labels:Vec<String>,
    pub disc:Disc,
}
fn text(v:&Value,k:&str)->String{
    v.get(k).and_then(Value::as_str).unwrap_or("").chars().filter(|c|!c.is_control()).take(512).collect::<String>().trim().to_owned()
}
fn credit(v:&Value)->String{
    v.get("artist-credit").and_then(Value::as_array).map(|arr|{
        arr.iter().take(32).map(|a|{let name=if a.get("name").is_some(){text(a,"name")}else{text(&a["artist"],"name")};let join=a.get("joinphrase").and_then(Value::as_str).unwrap_or("").chars().filter(|c|!c.is_control()).take(32).collect::<String>();name+&join}).collect::<String>()
    }).unwrap_or_default().trim().chars().take(512).collect()
}
pub fn parse_exact_response(toc:&Toc,body:&[u8])->Result<Vec<ReleasePreview>,String>{
    let id=disc_id(toc)?;let expected=frames(toc)?;
    if body.len()>MAX_BODY{return Err("Réponse MusicBrainz trop volumineuse".into())}
    let value:Value=serde_json::from_slice(body).map_err(|_|"Réponse MusicBrainz invalide")?;
    if value["id"].as_str()!=Some(&id){return Err("Réponse pour un autre disque ou résultat non exact".into())}
    // If returned, top-level offset array must agree with the hashed TOC.
    if let Some(offsets)=value.get("offsets"){
        let got=offsets.as_array().ok_or("TOC MusicBrainz invalide")?.iter().map(|v|v.as_u64().and_then(|n|u32::try_from(n).ok())).collect::<Option<Vec<_>>>().ok_or("TOC MusicBrainz invalide")?;
        if got!=expected[1..]{return Err("TOC MusicBrainz différente".into())}
    }
    if value.get("offset-count").is_some()&&value["offset-count"].as_u64()!=Some(toc.tracks.len() as u64){return Err("Nombre de pistes MusicBrainz différent".into())}
    let releases=value["releases"].as_array().ok_or("Aucune édition MusicBrainz exacte")?;
    if releases.len()>MAX_RELEASES{return Err("Trop d’éditions MusicBrainz; saisie manuelle conservée".into())}
    let mut out=Vec::new();let mut seen=std::collections::HashSet::new();
    for release in releases{
        let Some(release_mbid)=release["id"].as_str().and_then(crate::recommendations::mbid)else{continue};
        let album=text(release,"title");let album_artist=credit(release);
        if album.is_empty()||album_artist.is_empty(){continue}
        let date=text(release,"date");let year=date.get(..4).and_then(|s|s.parse::<u16>().ok()).filter(|n|*n>0&&*n<=9999);
        let Some(media)=release["media"].as_array()else{continue};
        if media.len()>100{continue}
        for medium in media{
            let Some(position)=medium["position"].as_u64().and_then(|n|u32::try_from(n).ok()).filter(|v|*v>0)else{continue};
            if !medium["discs"].as_array().is_some_and(|a|a.iter().any(|d|d["id"].as_str()==Some(&id))){continue}
            if medium["track-count"].as_u64()!=Some(toc.tracks.len() as u64){continue}
            let Some(tracks)=medium["tracks"].as_array().filter(|a|a.len()==toc.tracks.len())else{continue};
            let mut disc=toc.placeholder_disc()?;disc.album=album.clone();disc.album_artist=album_artist.clone();disc.year=year;
            let valid=tracks.iter().zip(disc.tracks.iter_mut()).all(|(entry,t)|{
                // Do not reorder or guess nonstandard track numbers.
                if entry["position"].as_u64()!=Some(t.number as u64)||entry["number"].as_str().and_then(|s|s.parse::<u8>().ok())!=Some(t.number){return false}
                let title=text(entry,"title");let title=if title.is_empty(){text(&entry["recording"],"title")}else{title};
                let artist=credit(entry);let artist=if artist.is_empty(){credit(&entry["recording"])}else{artist};
                if title.is_empty()||artist.is_empty(){return false}
                t.title=title;t.artist=artist;true
            });
            if !valid||!seen.insert((release_mbid.clone(),position)){continue}
            let labels=release["label-info"].as_array().map(|rows|rows.iter().take(8).map(|v|format!("{} {}",text(&v["label"],"name"),text(v,"catalog-number")).trim().to_owned()).filter(|s|!s.is_empty()).collect()).unwrap_or_default();
            out.push(ReleasePreview{disc_id:id.clone(),release_mbid:release_mbid.clone(),medium_position:position,media_count:media.len() as u32,country:text(release,"country"),date:date.clone(),barcode:text(release,"barcode"),labels,disc});
            if out.len()>MAX_CANDIDATES{return Err("Trop d’éditions compatibles; saisie manuelle conservée".into())}
        }
    }
    Ok(out)
}
fn cancelled(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Relaxed){Err("Recherche CD annulée".into())}else{Ok(())}}
fn lookup_with<F>(toc:&Toc,confirmed:&str,cancel:&AtomicBool,request:F)->Result<Vec<ReleasePreview>,String>
where F:FnOnce(&str,&AtomicBool)->Result<Vec<u8>,String>{
    cancelled(cancel)?;
    let id=disc_id(toc)?;
    if id!=confirmed{return Err("Disc ID modifié depuis la confirmation".into())}
    let body=request(&id,cancel)?;cancelled(cancel)?;
    parse_exact_response(toc,&body)
}
/// User-initiated exact disc lookup; only the displayed 28-character disc ID
/// is sent, no raw TOC, filesystem/device identity, history, credentials or fuzzy lookup.
pub fn lookup(toc:&Toc,confirmed:&str,cancel:&AtomicBool)->Result<Vec<ReleasePreview>,String>{
    lookup_with(toc,confirmed,cancel,|id,cancel|{
        crate::musicbrainz::reserve_request()?;
        cancelled(cancel)?;
        let url=format!("https://musicbrainz.org/ws/2/discid/{id}?inc=recordings+artist-credits+discids+labels&cdstubs=no&fmt=json");
        let out=Command::new("/usr/bin/curl").args(["--disable","--proto","=https","--noproxy","*","--connect-timeout","5","--max-time","12","--max-filesize","1048576","--silent","--show-error","--user-agent","Wapititune/0.2.0-alpha.1 (https://github.com/radio0but)","--header","Accept: application/json","--write-out","\n%{http_code}\n",&url]).output().map_err(|_|"Client HTTPS curl indisponible")?;
        cancelled(cancel)?;
        if !out.status.success()||out.stdout.len()>MAX_BODY+16{return Err("MusicBrainz indisponible ou réponse trop volumineuse".into())}
        let response=std::str::from_utf8(&out.stdout).map_err(|_|"Réponse non UTF-8")?;
        let (body,status)=response.strip_suffix('\n').unwrap_or(response).rsplit_once('\n').ok_or("Réponse HTTP invalide")?;
        match status{
            "200"=>Ok(body.as_bytes().to_vec()),
            "404"=>Err("Aucune édition exacte trouvée; saisie manuelle disponible".into()),
            "429"|"503"=>{crate::musicbrainz::backoff();Err("MusicBrainz limite les requêtes; réessayez plus tard ou saisissez manuellement".into())}
            _=>Err(format!("MusicBrainz indisponible (HTTP {status})"))
        }
    })
}
/// Explicit selection (no implicit first result) returns a *preview* Disc;
/// no file writes, no extraction. Manual genre is retained, and a missing
/// date does not overwrite a manually entered date. Durations are physical TOC.
pub fn selected_metadata(toc:&Toc,release:&ReleasePreview,current:&Disc)->Result<Disc,String>{
    if disc_id(toc)?!=release.disc_id{return Err("Le CD a changé; refaites la recherche".into())}
    let physical=toc.placeholder_disc()?;
    let matches=|d:&Disc|d.tracks.len()==physical.tracks.len()&&d.tracks.iter().zip(&physical.tracks).all(|(a,b)|a.number==b.number&&a.duration_seconds==b.duration_seconds);
    if !matches(&release.disc)||!matches(current){return Err("Géométrie des pistes différente".into())}
    let mut disc=release.disc.clone();disc.genre=current.genre.clone();if disc.year.is_none(){disc.year=current.year}
    Ok(disc)
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::cd_rip_execute::TocTrack;
    use serde_json::json;
    fn fixture(offsets:&[i32],leadout:i32)->Toc{
        Toc{source_id:"private synthetic device identifier".into(),tracks:offsets.iter().enumerate().map(|(i,start)|TocTrack{number:(i+1) as u8,first_sector:*start,last_sector:offsets.get(i+1).copied().unwrap_or(leadout)-1,audio:true}).collect()}
    }
    #[test]
    fn official_disc_id_vectors_and_refusal(){
        // Public metadata vectors in MusicBrainz official documentation.
        let toc=fixture(&[0,15213,32164,46442,63264,80339],95312);
        assert_eq!(disc_id(&toc).unwrap(),"49HHV7Eb8UKF3aQiNmu1GR8vKTY-");
        let frames=[150,22767,41887,58317,72102,91375,104652,115380,132165,143932,159870,174597];
        let toc2=fixture(&frames.map(|n|n-150),267257-150);
        assert_eq!(disc_id(&toc2).unwrap(),"I5l9cCSFccLKFEKS.7wqSZAorPU-");
        let mut mixed=toc.clone();mixed.tracks[2].audio=false;assert!(disc_id(&mixed).is_err());
        let mut gap=toc.clone();gap.tracks[0].last_sector-=1;assert!(disc_id(&gap).is_err());
        let mut bad=toc.clone();bad.tracks[0].number=2;assert!(disc_id(&bad).is_err());
        let mut changed=toc.clone();changed.tracks.last_mut().unwrap().last_sector+=1;assert_ne!(disc_id(&toc).unwrap(),disc_id(&changed).unwrap());
    }
    fn release(id:&str,rid:&str,album:&str,date:&str,tracks:Value,medium_pos:u32)->Value{
        json!({"id":rid,"title":album,"artist-credit":[{"name":"Album Artist"}],"date":date,"country":"CA","barcode":"123456",
            "label-info":[{"label":{"name":"Fictional Label"},"catalog-number":"TEST"}],
            "media":[{"position":medium_pos,"track-count":2,"discs":[{"id":id}],"tracks":tracks}]})
    }
    #[test]
    fn mock_multiple_releases_explicit_selection_preserves_physical_tracks(){
        let toc=fixture(&[0,75],225);let id=disc_id(&toc).unwrap();let current=toc.placeholder_disc().unwrap();
        let mut manual=current.clone();manual.genre="Manual genre".into();manual.album="Hand entered".into();manual.year=Some(1985);
        let tracks=json!([{"position":1,"number":"1","title":"Synthetic A","artist-credit":[{"name":"Artist A","joinphrase":" & "},{"name":"Artist B"}],"length":90000},
            {"position":2,"number":"2","recording":{"title":"Synthetic B","artist-credit":[{"name":"Artist C"}]},"length":9999}]);
        let mut wrong=tracks.clone();wrong[0]["position"]=json!(2);
        let mut mixed=release(&id,"99999999-9999-9999-9999-999999999999","Wrong other disc","2001",tracks.clone(),1);
        mixed["media"][0]["discs"][0]["id"]=json!("different");
        let body=json!({"id":id,"offsets":[150,225],"offset-count":2,"sectors":225,
            "releases":[release(&id,"11111111-1111-1111-1111-111111111111","First","2000",tracks.clone(),1),
                release(&id,"22222222-2222-2222-2222-222222222222","Second","",tracks.clone(),2),
                release(&id,"33333333-3333-3333-3333-333333333333","Wrong order","2002",wrong,1),mixed]});
        let before=manual.clone();let cancel=AtomicBool::new(false);
        let result=lookup_with(&toc,&id,&cancel,|sent,_|{
            assert_eq!(sent,id);assert!(!sent.contains("private"));Ok(body.to_string().into_bytes())
        }).unwrap();
        assert_eq!(result.len(),2);assert_eq!(manual,before);assert_eq!(current,toc.placeholder_disc().unwrap());
        assert_eq!(result[0].disc.album,"First");assert_eq!(result[1].disc.album,"Second");
        let selected=selected_metadata(&toc,&result[1],&manual).unwrap();
        assert_eq!(selected.album,"Second");assert_eq!(selected.genre,"Manual genre");assert_eq!(selected.year,Some(1985));
        assert_eq!(selected.tracks[0].artist,"Artist A & Artist B");assert_eq!(selected.tracks[1].artist,"Artist C");
        assert_eq!(selected.tracks.iter().map(|t|(t.number,t.duration_seconds)).collect::<Vec<_>>(),current.tracks.iter().map(|t|(t.number,t.duration_seconds)).collect::<Vec<_>>());
        assert!(lookup_with(&toc,"other",&cancel,|_,_|panic!("Mismatched confirmation")).is_err());
        assert!(lookup_with(&toc,&id,&AtomicBool::new(true),|_,_|panic!("Cancelled before request")).is_err());
        let mut changed=toc.clone();changed.tracks.last_mut().unwrap().last_sector+=1;
        assert!(selected_metadata(&changed,&result[1],&manual).is_err());
        let mut mismatch=body.clone();mismatch["offsets"][0]=json!(151);assert!(parse_exact_response(&toc,mismatch.to_string().as_bytes()).is_err());
        let mut too_few=body.clone();too_few["releases"][0]["media"][0]["tracks"].as_array_mut().unwrap().pop();
        assert_eq!(parse_exact_response(&toc,too_few.to_string().as_bytes()).unwrap().len(),1);
        assert!(lookup_with(&toc,&id,&cancel,|_,_|Err("Offline".into())).is_err());assert_eq!(manual,before);
    }
}
