// SPDX-License-Identifier: AGPL-3.0-only
//! Optional one-track identity lookup. No automatic assignment or bulk lookup.
use serde::{Deserialize,Serialize};
use serde_json::Value;
use std::{path::Path,process::Command,sync::atomic::{AtomicBool,AtomicU64,Ordering},time::{SystemTime,UNIX_EPOCH}};
const MAX_BODY:usize=1024*1024;
static NEXT_REQUEST:AtomicU64=AtomicU64::new(0);
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Candidate{
    pub mbid:String,pub title:String,pub artist:String,
    pub duration_ms:Option<u64>,pub disambiguation:String,pub releases:Vec<String>,
    #[serde(default)] pub release_choices:Vec<ReleaseChoice>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReleaseChoice{
    pub release_id:String,pub title:String,pub date:String,pub country:String,pub artist:String,pub format:String,pub track_title:String,pub track_artist:String,pub track_number:Option<u64>,pub track_count:Option<u64>,pub disc_number:Option<u64>,pub disc_count:Option<u64>,pub barcode:String,pub disambiguation:String,
}
fn credits(v:&Value)->String{v.get("artist-credit").and_then(Value::as_array).map(|a|a.iter().take(16).map(|v|{let name=if v.get("name").is_some(){field(v,"name")}else{field(v.get("artist").unwrap_or(&Value::Null),"name")};name+&field(v,"joinphrase")}).collect::<String>().chars().take(512).collect()).unwrap_or_default()}
fn index(v:&Value,k:&str)->Option<u64>{v.get(k).and_then(Value::as_u64).filter(|n|*n>0&&*n<=9999)}
fn release_choices(r:&Value)->Vec<ReleaseChoice>{
    let mut out=Vec::new();let mut seen=std::collections::HashSet::new();
    let Some(releases)=r.get("releases").and_then(Value::as_array)else{return out};
    for v in releases.iter().take(12){
        let Some(id)=v.get("id").and_then(Value::as_str).and_then(crate::recommendations::mbid)else{continue};
        let title=field(v,"title");if title.is_empty(){continue}
        let mut base=ReleaseChoice{release_id:id,title,date:field(v,"date"),country:field(v,"country"),artist:credits(v),format:String::new(),track_title:String::new(),track_artist:String::new(),track_number:None,track_count:None,disc_number:None,disc_count:index(v,"media-count"),barcode:field(v,"barcode"),disambiguation:field(v,"disambiguation")};
        // The search endpoint may include media with just one matching track.
        // Never infer a position or number of discs from a partial listing.
        let media=v.get("media").and_then(Value::as_array);
        if let Some(m)=media.filter(|m|m.len()==1).and_then(|m|m.first()){
            base.format=field(m,"format");
            if let Some(tr)=m.get("track").or_else(||m.get("tracks")).and_then(Value::as_array).filter(|a|a.len()==1).and_then(|a|a.first()){
                base.track_title=field(tr,"title");base.track_artist=credits(tr);base.track_number=index(tr,"position").or_else(||field(tr,"number").parse::<u64>().ok().filter(|n|*n>0&&*n<=9999));base.track_count=index(m,"track-count");base.disc_number=index(m,"position");
            }
        }
        if seen.insert(base.release_id.clone()){out.push(base)}
    }out
}
fn field(v:&Value,k:&str)->String{
    v.get(k).and_then(Value::as_str).unwrap_or("").chars().take(512).collect()
}
fn phrase(value:&str)->Result<String,String>{
    if value.chars().count()>256||value.chars().any(char::is_control){return Err("Métadonnée trop longue ou invalide".into())}
    Ok(format!("\"{}\"",value.replace('\\',"\\\\").replace('"',"\\\"")))
}
fn query(title:&str,artist:&str,album:&str)->Result<String,String>{
    if title.trim().is_empty()||artist.trim().is_empty(){return Err("Titre et artiste nécessaires pour une recherche MusicBrainz".into())}
    let mut q=format!("recording:{} AND artist:{}",phrase(title)?,phrase(artist)?);
    if !album.trim().is_empty(){q.push_str(" AND release:");q.push_str(&phrase(album)?);}
    Ok(q)
}
pub fn parse(body:&[u8])->Result<Vec<Candidate>,String>{
    if body.len()>MAX_BODY{return Err("Réponse MusicBrainz trop volumineuse".into())}
    let value:Value=serde_json::from_slice(body).map_err(|_|"Réponse MusicBrainz invalide")?;
    let rows=value.get("recordings").and_then(Value::as_array).ok_or("Résultats MusicBrainz absents")?;
    if rows.len()>20{return Err("Trop de résultats MusicBrainz".into())}
    let mut seen=std::collections::HashSet::new();
    let mut out=Vec::new();
    for r in rows{
        let Some(mbid)=r.get("id").and_then(Value::as_str).and_then(crate::recommendations::mbid)else{continue};
        if !seen.insert(mbid.clone()){continue}
        let artist=r.get("artist-credit").and_then(Value::as_array).map(|a|a.iter().map(|v|{
            let name=if v.get("name").is_some(){field(v,"name")}else{field(v.get("artist").unwrap_or(&Value::Null),"name")};
            name+&field(v,"joinphrase")
        }).collect::<String>()).unwrap_or_default();
        let releases=r.get("releases").and_then(Value::as_array).map(|a|a.iter().take(6).map(|v|{
            let mut title=field(v,"title");let date=field(v,"date");if !date.is_empty(){title.push_str(" · ");title.push_str(&date)}title
        }).collect()).unwrap_or_default();
        let title=field(r,"title");if title.is_empty()||artist.is_empty(){continue}
        out.push(Candidate{mbid,title,artist,duration_ms:r.get("length").and_then(Value::as_u64),
            disambiguation:field(r,"disambiguation"),releases,release_choices:release_choices(r)});
    }
    Ok(out)
}
fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
pub(crate) fn reserve_request()->Result<(),String>{
    let t=now();
    loop{
        let next=NEXT_REQUEST.load(Ordering::Relaxed);
        if next>t{return Err("Veuillez attendre avant une nouvelle recherche MusicBrainz.".into())}
        if NEXT_REQUEST.compare_exchange(next,t.saturating_add(2),Ordering::Relaxed,Ordering::Relaxed).is_ok(){return Ok(())}
    }
}
pub(crate) fn backoff(){NEXT_REQUEST.fetch_max(now().saturating_add(60),Ordering::Relaxed);}
/// Called only after user sees and confirms the exact three metadata fields.
pub fn search(path:&Path,id:&str,cancel:&AtomicBool)->Result<Vec<Candidate>,String>{
    if cancel.load(Ordering::Relaxed){return Err("Recherche annulée".into())}
    let raw=crate::catalog::track_metadata(path,id)?;
    // Whitelist only these three fields. Length, other tags, local paths and
    // listening history are deliberately absent from the network request.
    search_fields(&field(&raw,"Name"),&field(&raw,"Artist"),&field(&raw,"Album"),cancel)
}
/// Explicit reviewed edit-dialog lookup: exactly title, artist and optional album.
pub fn search_fields(title:&str,artist:&str,album:&str,cancel:&AtomicBool)->Result<Vec<Candidate>,String>{
    if cancel.load(Ordering::Relaxed){return Err("Recherche annulée".into())}
    let q=query(title,artist,album)?;
    reserve_request()?;
    let out=Command::new("/usr/bin/curl").args(["--disable","--proto","=https","--noproxy","*","--connect-timeout","5","--max-time","12",
        "--max-filesize","1048576","--silent","--show-error","--user-agent","RockDock/0.2.0-alpha.2 (https://github.com/radio0but)",
        "--get","--data-urlencode",&format!("query={q}"),"--data-urlencode","fmt=json","--data-urlencode","limit=12",
        "--write-out","\n%{http_code}\n","https://musicbrainz.org/ws/2/recording/"]).output()
        .map_err(|_|"Client HTTPS curl indisponible")?;
    if cancel.load(Ordering::Relaxed){return Err("Recherche annulée".into())}
    if !out.status.success()||out.stdout.len()>MAX_BODY+16{return Err("MusicBrainz indisponible ou réponse interrompue".into())}
    let s=std::str::from_utf8(&out.stdout).map_err(|_|"Réponse non UTF-8")?;
    let (body,status)=s.strip_suffix('\n').unwrap_or(s).rsplit_once('\n').ok_or("Réponse HTTP invalide")?;
    match status{
        "200"=>parse(body.as_bytes()),
        "429"|"503"=>{backoff();Err("MusicBrainz est temporairement indisponible ou limite les requêtes; réessayez plus tard.".into())}
        _=>Err(format!("MusicBrainz indisponible (HTTP {status})")),
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn query_and_candidates_never_assign(){
        assert!(query("a\"b","artist","album").unwrap().contains("a\\\"b"));
        assert!(query("","artist","").is_err());
        assert!(query("song\nsecret","artist","").is_err());
        let json=serde_json::json!({"recordings":[
            {"id":"11111111-1111-1111-1111-111111111111","title":"Demo","artist-credit":[{"name":"Artist"}],"length":3000,"releases":[{"title":"First","date":"1990"}]},
            {"id":"22222222-2222-2222-2222-222222222222","title":"Demo","artist-credit":[{"name":"Artist"}],"disambiguation":"live","length":6000}
        ]});
        let candidates=parse(json.to_string().as_bytes()).unwrap();
        assert_eq!(candidates.len(),2);assert_ne!(candidates[0].mbid,candidates[1].mbid);
        assert_eq!(candidates[0].releases,vec!["First · 1990"]);
        assert_eq!(candidates[1].disambiguation,"live");
        assert!(parse(b"{}").is_err());
        let releases=serde_json::json!({"recordings":[{"id":"11111111-1111-1111-1111-111111111111","title":"Fictional","artist-credit":[{"name":"Artist"}],"releases":[{"id":"22222222-2222-2222-2222-222222222222","title":"Edition","date":"1978","country":"CA","media-count":1,"media":[{"position":1,"format":"CD","track-count":8,"track":[{"position":2,"title":"Fictional"}]}]},{"id":"33333333-3333-3333-3333-333333333333","title":"Edition","date":"2001","country":"US"},{"id":"invalid","title":"Rejected"}]}]});
        let values=parse(releases.to_string().as_bytes()).unwrap();let ids=&values[0].release_choices;assert_eq!(ids.len(),2);assert_ne!(ids[0].release_id,ids[1].release_id);assert_eq!(ids[0].track_number,Some(2));assert_eq!(ids[0].track_count,Some(8));assert_eq!(ids[1].track_number,None);assert_eq!(ids[1].country,"US");

    }
}
