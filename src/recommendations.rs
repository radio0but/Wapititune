// SPDX-License-Identifier: AGPL-3.0-only
//! Private, explicit, Genius-inspired local playlists. No scrobbling,
//! fingerprinting, user accounts, external music, or catalogue upload.
use serde::{Serialize,Deserialize};
use serde_json::Value;
use std::{collections::{HashMap,HashSet},path::Path,process::Command,sync::atomic::{AtomicBool,Ordering},time::{SystemTime,UNIX_EPOCH}};

const PROVIDER:&str="ListenBrainz Labs";
const ALGORITHM:&str="session_based_days_7500_session_300_contribution_5_threshold_15_limit_50_skip_30_top_n_listeners_1000";
const MAX_BODY:usize=1024*1024;
const MAX_RESULTS:usize=100;
const MAX_PLAYLIST:usize=100;
const DEFAULT_LIMIT:usize=25;
static RATE_LIMIT_UNTIL:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
pub fn mbid(s:&str)->Option<String>{
    let b=s.as_bytes();
    if b.len()!=36||b.iter().enumerate().any(|(i,c)|if matches!(i,8|13|18|23){*c!=b'-'}else{!c.is_ascii_hexdigit()})
        ||s=="00000000-0000-0000-0000-000000000000"{return None}
    Some(s.to_ascii_lowercase())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Similar{pub recording_mbid:String,pub score:u64}
#[derive(Clone,Debug)]
pub(crate) struct Track{
    pub id:String,pub title:String,pub artist:String,pub album:String,pub genre:String,
    pub year:String,pub duration_ms:u64,pub recording_mbid:Option<String>,pub uri:String,
}
impl Track{
    fn available(&self)->bool{
        crate::catalog::decode_local_file_uri(&self.uri).is_ok_and(|p|p.is_file())
    }
    fn display(&self,reason:&str,score:u64)->Recommended{
        Recommended{id:self.id.clone(),title:self.title.clone(),artist:self.artist.clone(),
            album:self.album.clone(),reason:reason.to_owned(),score}
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Recommended{pub id:String,pub title:String,pub artist:String,pub album:String,pub reason:String,pub score:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Report{
    pub seed_id:String,pub seed_title:String,pub seed_artist:String,pub seed_album:String,pub seed_mbid:Option<String>,
    pub source:String,pub note:String,pub cached_at:Option<u64>,pub unmatched:usize,pub ambiguous:usize,
    pub tagged_tracks:usize,pub limit:usize,pub items:Vec<Recommended>
}
fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
fn cancelled(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Relaxed){Err("Recommandations annulées".into())}else{Ok(())}}
pub fn parse_response(seed:&str,body:&[u8])->Result<Vec<Similar>,String>{
    let seed=mbid(seed).ok_or("Invalid recording MBID")?;
    if body.len()>MAX_BODY{return Err("ListenBrainz response too large".into())}
    let rows:Value=serde_json::from_slice(body).map_err(|_|"Invalid ListenBrainz JSON")?;
    let rows=rows.as_array().ok_or("Unexpected ListenBrainz response")?;
    if rows.len()>MAX_RESULTS*2{return Err("Too many ListenBrainz results".into())}
    let mut seen=HashMap::<String,u64>::new();
    for row in rows{
        let reference=row.get("reference_mbid").and_then(Value::as_str).and_then(mbid).ok_or("Missing reference MBID")?;
        if reference!=seed{return Err("Result refers to a different seed".into())}
        let id=row.get("recording_mbid").and_then(Value::as_str).and_then(mbid).ok_or("Invalid recording MBID in result")?;
        let score=row.get("score").and_then(Value::as_u64).ok_or("Invalid similarity score")?;
        if id!=seed&&score>0{seen.entry(id).and_modify(|old|*old=(*old).max(score)).or_insert(score);}
    }
    let mut results:Vec<_>=seen.into_iter().map(|(recording_mbid,score)|Similar{recording_mbid,score}).collect();
    results.sort_by(|a,b|b.score.cmp(&a.score).then_with(||a.recording_mbid.cmp(&b.recording_mbid)));
    results.truncate(MAX_RESULTS);
    Ok(results)
}
#[derive(Debug)]
enum FetchError{Limited(u64),Failed(String)}
fn interpret_http(seed:&str,status:u16,retry:&str,body:&[u8])->Result<Vec<Similar>,FetchError>{
    match status{
        200=>parse_response(seed,body).map_err(FetchError::Failed),
        429=>Err(FetchError::Limited(retry.trim().parse::<u64>().unwrap_or(60).clamp(30,3600))),
        n=>Err(FetchError::Failed(format!("ListenBrainz indisponible (HTTP {n})")))
    }
}
fn fetch(seed:&str,cancel:&AtomicBool)->Result<Vec<Similar>,FetchError>{
    let seed=mbid(seed).ok_or_else(||FetchError::Failed("Identifiant MBID invalide".into()))?;
    cancelled(cancel).map_err(FetchError::Failed)?;
    let url=format!("https://labs.api.listenbrainz.org/similar-recordings/json?algorithm={ALGORITHM}&recording_mbids={seed}");
    // Fixed HTTPS origin and a canonical UUID are the only transmitted query
    // arguments. Disable user's curlrc/netrc, redirects, proxy and credentials.
    // HTTP client is optional; never install anything or run a shell.
    let out=Command::new("/usr/bin/curl")
        .args(["--disable","--proto","=https","--noproxy","*","--connect-timeout","5","--max-time","12",
            "--max-filesize","1048576","--silent","--show-error","--user-agent",
            "RockDock/0.2.0-alpha.1 (https://github.com/radio0but)",
            "--header","Accept: application/json","--write-out","\n%{http_code}\n%header{retry-after}\n%header{x-ratelimit-reset-in}\n",&url])
        .output().map_err(|_|FetchError::Failed("Client HTTPS curl indisponible".into()))?;
    cancelled(cancel).map_err(FetchError::Failed)?;
    if !out.status.success()||out.stdout.len()>MAX_BODY+128{return Err(FetchError::Failed("Requête ListenBrainz interrompue/indisponible".into()))}
    // curl appends HTTP code, Retry-After and rate-reset as final lines.
    let text=std::str::from_utf8(&out.stdout).map_err(|_|FetchError::Failed("Réponse ListenBrainz non UTF-8".into()))?;
    let mut pieces=text.strip_suffix('\n').unwrap_or(text).rsplitn(4,'\n');
    let reset=pieces.next().unwrap_or("");
    let retry=pieces.next().unwrap_or("");
    let status=pieces.next().and_then(|x|x.parse().ok()).ok_or_else(||FetchError::Failed("Réponse HTTP invalide".into()))?;
    let body=pieces.next().ok_or_else(||FetchError::Failed("Réponse HTTP incomplète".into()))?;
    let wait=retry.trim().parse::<u64>().ok().into_iter().chain(reset.trim().parse::<u64>().ok()).max()
        .map(|n|n.to_string()).unwrap_or_default();
    let result=interpret_http(&seed,status,&wait,body.as_bytes());
    if let Err(FetchError::Limited(delay))=&result{RATE_LIMIT_UNTIL.fetch_max(now().saturating_add(*delay),Ordering::Relaxed);}
    result
}
fn normalize(s:&str)->String{s.trim().to_lowercase()}
fn same(a:&str,b:&str)->bool{!a.trim().is_empty()&&normalize(a)==normalize(b)}
fn local_score(seed:&Track,t:&Track)->(u64,String){
    let mut reasons=Vec::new();let mut score=0;
    if same(&seed.genre,&t.genre){score+=40;reasons.push("même genre")}
    if same(&seed.artist,&t.artist){score+=25;reasons.push("même artiste")}
    if same(&seed.album,&t.album)&&same(&seed.artist,&t.artist){score+=10;reasons.push("même album")}
    if score>0&&seed.year.parse::<i32>().ok().zip(t.year.parse::<i32>().ok()).is_some_and(|(a,b)|a>0&&b>0&&a.abs_diff(b)<=10){
        score+=5;reasons.push("époque proche")
    }
    (score,reasons.join(" · "))
}
fn tie_key(seed:&str,id:&str)->u64{
    seed.bytes().chain(std::iter::once(0)).chain(id.bytes()).fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(b)).wrapping_mul(0x100000001b3))
}
fn rank_local(seed:&Track,tracks:&[Track],limit:usize,cancel:&AtomicBool)->Result<Vec<Recommended>,String>{
    let mut scored:Vec<_>=tracks.iter().filter(|t|t.id!=seed.id
        && !(seed.recording_mbid.is_some()&&seed.recording_mbid==t.recording_mbid)
        && !(seed.duration_ms>=30_000&&t.duration_ms>0&&t.duration_ms<30_000))
        .map(|t|{let (s,r)=local_score(seed,t);(s,r,t,tie_key(&seed.id,&t.id))}).filter(|(s,_,_,_)|*s>0).collect();
    // Deterministic, seed-dependent tie ordering avoids the alphabetic
    // same-artist wall when thousands of tracks share a genre and era.
    scored.sort_by(|(a,_,x,k),(b,_,y,l)|b.cmp(a).then_with(||k.cmp(l)).then_with(||x.id.cmp(&y.id)));
    let mut ids=HashSet::new();let mut mbids=HashSet::new();let mut titles=HashSet::new();
    let mut artist_counts:HashMap<String,usize>=HashMap::new();let mut result=Vec::new();
    // Diversity is a local selection rule, NOT a claim that two versions
    // with the same artist/title are the same recording.
    titles.insert((normalize(&seed.artist),normalize(&seed.title)));
    for per_artist in [1,2,4,usize::MAX]{
        for (score,reason,t,_) in &scored{
            cancelled(cancel)?;
            if result.len()+1>=limit{return Ok(result)}
            if ids.contains(&t.id){continue}
            let artist=normalize(&t.artist);
            if artist_counts.get(&artist).copied().unwrap_or(0)>=per_artist{continue}
            let key=(artist.clone(),normalize(&t.title));
            if titles.contains(&key)||t.recording_mbid.as_ref().is_some_and(|id|mbids.contains(id)){continue}
            ids.insert(t.id.clone());
            if !t.available(){continue}
            if let Some(id)=&t.recording_mbid{mbids.insert(id.clone());}
            titles.insert(key);
            *artist_counts.entry(artist).or_default()+=1;
            result.push(t.display(reason,*score));
        }
    }
    Ok(result)
}
fn rank_similar(seed:&Track,tracks:&[Track],related:&[Similar],limit:usize,cancel:&AtomicBool)->Result<(Vec<Recommended>,usize,usize),String>{
    let mut by_mbid:HashMap<&str,Vec<&Track>>=HashMap::new();
    for t in tracks{if t.id!=seed.id{if let Some(id)=&t.recording_mbid{by_mbid.entry(id).or_default().push(t);}}}
    let mut result=Vec::new();let(mut unmatched,mut ambiguous)=(0,0);
    for s in related{
        cancelled(cancel)?;
        if Some(&s.recording_mbid)==seed.recording_mbid.as_ref(){continue}
        let Some(candidates)=by_mbid.get(s.recording_mbid.as_str())else{unmatched+=1;continue};
        // Refuse ambiguous versions instead of guessing by title or album.
        let available:Vec<_>=candidates.iter().filter(|t|t.available()).collect();
        if available.len()>1{ambiguous+=1;continue}
        if available.is_empty(){unmatched+=1;continue}
        if result.len()+1<limit{result.push(available[0].display(PROVIDER,s.score))}
    }
    Ok((result,unmatched,ambiguous))
}
pub fn preview(path:&Path,seed_id:&str,online:bool,cancel:&AtomicBool)->Result<Report,String>{
    preview_limit(path,seed_id,online,DEFAULT_LIMIT,cancel)
}
pub fn preview_limit(path:&Path,seed_id:&str,online:bool,limit:usize,cancel:&AtomicBool)->Result<Report,String>{
    preview_with_limit(path,seed_id,online,limit,cancel,fetch)
}
#[cfg(test)]
fn preview_with<F>(path:&Path,seed_id:&str,online:bool,cancel:&AtomicBool,request:F)->Result<Report,String>
where F:FnOnce(&str,&AtomicBool)->Result<Vec<Similar>,FetchError>{
    preview_with_limit(path,seed_id,online,DEFAULT_LIMIT,cancel,request)
}
fn preview_with_limit<F>(path:&Path,seed_id:&str,online:bool,limit:usize,cancel:&AtomicBool,request:F)->Result<Report,String>
where F:FnOnce(&str,&AtomicBool)->Result<Vec<Similar>,FetchError>{
    if !matches!(limit,25|50|75|100){return Err("Taille de liste invalide".into())}
    cancelled(cancel)?;
    let tracks=crate::catalog::recommendation_tracks(path)?;
    let seed=tracks.iter().find(|t|t.id==seed_id).ok_or("Morceau sélectionné absent du catalogue")?;
    if !seed.available(){return Err("Le morceau sélectionné doit être disponible localement".into())}
    let mut report=Report{seed_id:seed.id.clone(),seed_title:seed.title.clone(),seed_artist:seed.artist.clone(),seed_album:seed.album.clone(),
        seed_mbid:seed.recording_mbid.clone(),source:"local".into(),note:String::new(),cached_at:None,unmatched:0,ambiguous:0,
        tagged_tracks:tracks.iter().filter(|t|t.recording_mbid.is_some()).count(),limit,items:vec![seed.display("Morceau de départ",0)]};
    let mut ranking=None;
    if let Some(mbid)=&seed.recording_mbid{
        if let Ok(Some((date,values)))=crate::catalog::recommendation_cache(path,mbid){ranking=Some(values);report.cached_at=Some(date);report.source="cache".into()}
        if online{
            let when=now();
            if RATE_LIMIT_UNTIL.load(Ordering::Relaxed)>when||crate::catalog::recommendation_cooldown(path).unwrap_or(u64::MAX)>when{
                report.note="Limite de requêtes : réessayez plus tard, sans relance automatique.".into();
            }else{
                match request(mbid,cancel){
                    Ok(values)=>{
                        cancelled(cancel)?;
                        if crate::catalog::store_recommendation_cache(path,mbid,when,&values).is_err(){report.note="Résultats reçus; cache local non enregistré.".into();}
                        ranking=Some(values);report.cached_at=Some(when);report.source="listenbrainz".into();
                    }
                    Err(FetchError::Limited(delay))=>{
                        let _=crate::catalog::store_recommendation_cooldown(path,when.saturating_add(delay));
                        report.note="ListenBrainz limite les requêtes; RockDock ne relance pas automatiquement.".into();
                    }
                    Err(FetchError::Failed(e))=>{cancelled(cancel)?;report.note=e;}
                }
            }
        }
    }else{
        report.note="Aucun identifiant d’enregistrement MusicBrainz dans ce morceau. Aucun appel réseau.".into();
    }
    if let Some(related)=ranking{
        let (matched,missing,multiple)=rank_similar(seed,&tracks,&related,limit,cancel)?;
        report.unmatched=missing;report.ambiguous=multiple;
        if !matched.is_empty(){report.items.extend(matched);return Ok(report)}
        report.note=format!("{} Aucun résultat ListenBrainz identifié sans ambiguïté dans la bibliothèque locale.",report.note).trim().to_owned();
    }
    report.source="local".into();
    report.items.extend(rank_local(seed,&tracks,limit,cancel)?);
    if report.note.is_empty(){report.note="Suggestions fondées uniquement sur les métadonnées locales; pas de classement collectif.".into()}
    Ok(report)
}
/// Materialize the reviewed, ordered local playlist without modifying media.
pub fn create_playlist(path:&Path,report:&Report,name:&str)->Result<usize,String>{
    if report.items.len()<2||report.items.len()>MAX_PLAYLIST||report.items.len()>report.limit{return Err("Aucune suggestion locale disponible".into())}
    let ids=report.items.iter().map(|t|t.id.clone()).collect::<Vec<_>>();
    if ids[0]!=report.seed_id||ids.iter().collect::<HashSet<_>>().len()!=ids.len(){return Err("Aperçu invalide".into())}
    for id in &ids{crate::catalog::media_uri(path,id)?;}
    crate::catalog::create_recommendation_local_playlist(path,name,&ids,&report.seed_id,&report.source,report.limit)
}

#[cfg(test)]
mod tests{
    use super::*;
    const SEED:&str="11111111-1111-1111-1111-111111111111";
    const B:&str="22222222-2222-2222-2222-222222222222";
    #[test]fn exact_protocol_and_rank(){
        let body=serde_json::json!([
            {"reference_mbid":SEED,"recording_mbid":B,"score":3},
            {"reference_mbid":SEED,"recording_mbid":B,"score":9},
            {"reference_mbid":SEED,"recording_mbid":SEED,"score":100}
        ]).to_string();
        assert_eq!(parse_response(SEED,body.as_bytes()).unwrap(),vec![Similar{recording_mbid:B.into(),score:9}]);
        assert!(parse_response(B,body.as_bytes()).is_err());
        assert!(parse_response(SEED,b"{}").is_err());
        assert!(mbid("a&tracking=1").is_none());
        assert!(matches!(interpret_http(SEED,429,"3",b""),Err(FetchError::Limited(30))));
        assert!(matches!(interpret_http(SEED,503,"",b"bad"),Err(FetchError::Failed(_))));
        assert!(matches!(interpret_http(SEED,200,"",b"{"),Err(FetchError::Failed(_))));
    }
    #[test]fn private_local_and_cached_recommendations(){
        const C:&str="33333333-3333-3333-3333-333333333333";
        const D:&str="44444444-4444-4444-4444-444444444444";
        let dir=std::env::temp_dir().join(format!("rockdock-similar-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
        let _cleanup=Cleanup(dir.clone());
        let mut tracks=serde_json::Map::new();
        for (i,title,artist,genre,id,exists) in [
            (1,"Seed","Artist A","Rock",Some(SEED),true),
            (2,"Confirmed","Artist B","Rock",Some(B),true),
            (3,"Version 1","Artist C","Rock",Some(C),true),
            (4,"Version 2","Artist C","Rock",Some(C),true),
            (5,"Absent","Artist D","Rock",Some(D),false),
            (6,"Unrelated","Artist E","Jazz",None,true),
            (7,"Untagged","Artist A","Rock",None,true)
        ]{
            let file=dir.join(format!("{i}.flac"));
            if exists{std::fs::write(&file,include_bytes!("../tests/fixtures/synthetic-silence.flac")).unwrap()}
            let mut raw=serde_json::json!({"Track ID":i,"Persistent ID":format!("{i:016X}"),"Name":title,"Artist":artist,"Album":"Demo",
                "Genre":genre,"Year":1990,"Location":format!("file://{}",file.display())});
            if let Some(id)=id{raw["MusicBrainz Recording ID"]=serde_json::json!(id)}
            tracks.insert(i.to_string(),raw);
        }
        let db=dir.join("library.sqlite");
        crate::catalog::build_catalog(&serde_json::json!({"Library Persistent ID":"0123456789ABCDEF","Tracks":tracks,"Playlists":[]}),&db).unwrap();
        let cancel=AtomicBool::new(false);
        let before=std::fs::read(&db).unwrap();
        let local=preview_with(&db,"1",false,&cancel,|_,_|panic!("offline must never request")).unwrap();
        assert_eq!(local.source,"local");
        assert_eq!(local.items[0].id,"1");assert!(local.items.iter().any(|t|t.id=="7"));
        assert!(!local.items.iter().any(|t|t.id=="5"||t.id=="6"));
        assert_eq!(before,std::fs::read(&db).unwrap());
        let untagged=preview_with(&db,"7",true,&cancel,|_,_|panic!("unidentified seed must never request")).unwrap();
        assert_eq!(untagged.source,"local");
        assert_eq!(before,std::fs::read(&db).unwrap());
        let fresh=preview_with(&db,"1",true,&cancel,|id,_|{
            assert_eq!(id,SEED);Ok(vec![Similar{recording_mbid:C.into(),score:20},
                Similar{recording_mbid:B.into(),score:10},Similar{recording_mbid:D.into(),score:5}])
        }).unwrap();
        assert_eq!(fresh.source,"listenbrainz");assert_eq!(fresh.ambiguous,1);assert_eq!(fresh.unmatched,1);
        assert_eq!(fresh.items.iter().map(|t|t.id.as_str()).collect::<Vec<_>>(),vec!["1","2"]);
        let cached=preview_with(&db,"1",false,&cancel,|_,_|panic!("cached path must never request")).unwrap();
        assert_eq!(cached.source,"cache");assert_eq!(cached.items[1].id,"2");
        let throttled=preview_with(&db,"1",true,&cancel,|_,_|Err(FetchError::Limited(60))).unwrap();
        assert_eq!(throttled.source,"cache");assert!(throttled.note.contains("limite"));
        assert!(preview_with(&db,"1",true,&cancel,|_,_|panic!("rate limit must suppress repeat")).is_ok());
        let ordinal=create_playlist(&db,&cached,"Génie fictif").unwrap();
        assert!(ordinal>0);
        let rows=crate::catalog::playlists(&db).unwrap();
        let entry=rows.as_array().unwrap().iter().find(|p|p["name"]=="Génie fictif").unwrap();
        assert_eq!(entry["recommendation"]["seed_id"],"1");
        let mut refreshed=local.clone();refreshed.limit=50;
        crate::catalog::refresh_recommendation_playlist(&db,ordinal,1,&refreshed).unwrap();
        assert!(crate::catalog::refresh_recommendation_playlist(&db,ordinal,1,&refreshed).is_err());
        crate::catalog::edit_local_playlist(&db,ordinal,crate::catalog::PlaylistEdit::Undo).unwrap();
        let exported=crate::catalog::export_library(&db).unwrap();
        let list=exported["Playlists"].as_array().unwrap().iter().find(|p|p["Name"]=="Génie fictif").unwrap();
        assert_eq!(list["Playlist Items"][0]["Track ID"].as_u64(),Some(1));
        assert_eq!(list["Playlist Items"][1]["Track ID"].as_u64(),Some(2));
        assert_eq!(std::fs::read(dir.join("1.flac")).unwrap(),include_bytes!("../tests/fixtures/synthetic-silence.flac"));
        // A missing local file blocks materialization rather than dropping a row.
        std::fs::remove_file(dir.join("2.flac")).unwrap();
        assert!(create_playlist(&db,&cached,"Do not create").is_err());
    }

}
