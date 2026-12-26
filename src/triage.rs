// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit, bounded, read-only catalog diagnostics. Duplicate metadata is
//! evidence, never proof that recordings or bytes are interchangeable.
use serde_json::{Value,json};
use std::{collections::{BTreeMap,HashMap},path::Path,sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,serde::Serialize)]
pub struct TrackEvidence{pub id:String,pub pid:String,pub title:String,pub artist:String,pub album:String,pub location:String,pub duration_ms:Option<u64>,pub size:Option<u64>}
#[derive(Clone,Copy,Debug)]
pub enum Mode{Duplicates,Locations}
impl Mode{pub fn parse(s:&str)->Result<Self,String>{match s{"duplicates"=>Ok(Self::Duplicates),"locations"=>Ok(Self::Locations),_=>Err("Invalid diagnostic mode".into())}}}
#[derive(Clone,Debug,serde::Serialize)]
struct Group{kind:&'static str,members:Vec<usize>}
#[derive(Clone,Debug,serde::Serialize)]
struct Entry{group:Option<usize>,track:usize,reason:&'static str}
#[derive(Clone,Debug)]
pub struct Report{tracks:Vec<TrackEvidence>,search:Vec<String>,groups:Vec<Group>,categories:BTreeMap<&'static str,Vec<Entry>>,summary:Value}
fn check(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Relaxed){Err("Diagnostic annulé; catalogue inchangé".into())}else{Ok(())}}
fn normalized(s:&str)->String{s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()}
fn valid_pid(s:&str)->bool{s.len()==16&&s.bytes().all(|c|c.is_ascii_hexdigit())&&!s.bytes().all(|c|c==b'0')}
impl Report{
    pub fn summary(&self)->&Value{&self.summary}
    pub fn page(&self,category:&str,offset:usize,limit:usize)->Result<Value,String>{self.page_filtered(category,offset,limit,"")}
    /// Fully local filter over the bounded in-memory evidence index; no
    /// filesystem queries. Preserve group IDs and count the filtered rows.
    pub fn page_filtered(&self,category:&str,offset:usize,limit:usize,query:&str)->Result<Value,String>{
        if !(1..=200).contains(&limit)||query.len()>2048{return Err("Diagnostic page/query limit".into())}
        let entries=self.categories.get(category).ok_or("Unknown diagnostic category")?;
        let phrase=query.trim().to_lowercase();
        let (count,rows)=if phrase.is_empty(){(entries.len(),entries.iter().skip(offset).take(limit).map(|e|self.row(e)).collect::<Vec<_>>())}else{
            let mut count=0usize;let mut rows=Vec::new();for entry in entries{let text=&self.search[entry.track];if text.contains(&phrase){
                if count>=offset&&rows.len()<limit{rows.push(self.row(entry))}count+=1;
            }}(count,rows)
        };
        Ok(json!({"category":category,"offset":offset,"count":count,"total_count":entries.len(),"rows":rows}))
    }
    fn row(&self,e:&Entry)->Value{
        let t=&self.tracks[e.track];json!({"id":t.id,"pid":t.pid,"title":t.title,"artist":t.artist,"album":t.album,"location":t.location,"duration_ms":t.duration_ms,"size":t.size,"reason":e.reason,
            "group":e.group.map(|g|g+1),"group_count":e.group.map(|g|self.groups[g].members.len())})
    }
    fn add_group(&mut self,kind:&'static str,members:Vec<usize>){
        if members.len()<2{return}let group=self.groups.len();
        self.categories.entry(kind).or_default().extend(members.iter().map(|track|Entry{group:Some(group),track:*track,reason:kind}));
        self.groups.push(Group{kind,members});
    }
    pub fn write_new(&self,destination:&Path,cancel:&AtomicBool)->Result<(),String>{
        use std::{fs,io::{BufWriter,Write},os::unix::fs::{OpenOptionsExt,MetadataExt}};
        check(cancel)?;let parent=destination.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let mut staged=None;
        for n in 0..100{let path=parent.join(format!(".rockdock-triage-{}-{n}.tmp",std::process::id()));match fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path){Ok(file)=>{staged=Some((path,file));break},Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}}
        let(path,file)=staged.ok_or("Could not stage private diagnostic report")?;let m=file.metadata().map_err(|e|e.to_string())?;let id=(m.dev(),m.ino());
        let owned=||fs::symlink_metadata(&path).ok().is_some_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==id);
        let result=(||->Result<(),String>{
            let mut w=BufWriter::new(file);w.write_all(b"{\"summary\":").map_err(|e|e.to_string())?;serde_json::to_writer(&mut w,&self.summary).map_err(|e|e.to_string())?;w.write_all(b",\"categories\":{").map_err(|e|e.to_string())?;
            for (i,(kind,entries)) in self.categories.iter().enumerate(){
                check(cancel)?;if i>0{w.write_all(b",").map_err(|e|e.to_string())?}serde_json::to_writer(&mut w,kind).map_err(|e|e.to_string())?;w.write_all(b":[").map_err(|e|e.to_string())?;
                for (j,e) in entries.iter().enumerate(){if j%128==0{check(cancel)?}if j>0{w.write_all(b",").map_err(|e|e.to_string())?}serde_json::to_writer(&mut w,&self.row(e)).map_err(|e|e.to_string())?;}
                w.write_all(b"]").map_err(|e|e.to_string())?;
            }
            w.write_all(b"}}\n").map_err(|e|e.to_string())?;w.flush().map_err(|e|e.to_string())?;w.get_ref().sync_all().map_err(|e|e.to_string())?;drop(w);check(cancel)?;
            if !owned(){return Err("Diagnostic staging replaced".into())}fs::hard_link(&path,destination).map_err(|e|format!("Choose a new report path: {e}"))?;Ok(())
        })();if owned(){let _=fs::remove_file(&path);}result
    }
}
pub fn review(path:&Path,mode:Mode,cancel:&AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Report,String>{
    check(cancel)?;let tracks=crate::catalog::triage_snapshot(path)?;let total=tracks.len();check(cancel)?;
    let mut search=Vec::with_capacity(total);
    for (i,track) in tracks.iter().enumerate(){if i%128==0{check(cancel)?}let value=[track.title.as_str(),track.artist.as_str(),track.album.as_str(),track.pid.as_str(),track.id.as_str(),track.location.as_str()].join("\u{1f}").to_lowercase();search.push(value)}
    let mut report=Report{tracks,search,groups:vec![],categories:BTreeMap::new(),summary:Value::Null};
    match mode{
        Mode::Duplicates=>{
            for category in ["same_pid","same_path","possible"]{report.categories.insert(category,vec![]);}
            let mut pids=BTreeMap::<String,Vec<usize>>::new();let mut paths=BTreeMap::<String,Vec<usize>>::new();let mut possible=BTreeMap::<(String,String),Vec<(u64,usize)>>::new();
            for (i,t) in report.tracks.iter().enumerate(){
                if i%128==0{check(cancel)?;progress(i,total)}
                if valid_pid(&t.pid){pids.entry(t.pid.to_ascii_uppercase()).or_default().push(i)}
                if let Some(path)=crate::media_map::reference_key(&t.location){paths.entry(path).or_default().push(i)}
                let title=normalized(&t.title);let artist=normalized(&t.artist);
                if !title.is_empty()&&!artist.is_empty(){if let Some(ms)=t.duration_ms{possible.entry((title,artist)).or_default().push((ms,i));}}
            }
            for (_,v) in pids{check(cancel)?;report.add_group("same_pid",v)}
            for (_,v) in paths{check(cancel)?;report.add_group("same_path",v)}
            // Anchored groups: every duration in a group is within 2 seconds
            // of its earliest member. No transitive chain of unlike versions.
            for (_,mut v) in possible{check(cancel)?;v.sort_unstable();let mut start=0;while start<v.len(){let mut end=start+1;while end<v.len()&&v[end].0-v[start].0<=2000{end+=1}
                report.add_group("possible",v[start..end].iter().map(|(_,i)|*i).collect());start=end;}}
            let mut counts=serde_json::Map::new();for (k,rows) in &report.categories{let groups=report.groups.iter().filter(|g|g.kind==*k).count();counts.insert((*k).into(),json!({"groups":groups,"rows":rows.len()}));}
            report.summary=json!({"mode":"duplicates","checked_tracks":total,"categories":counts,"metadata_only":true,"read_media":false,"device_access":false,"duration_tolerance_ms":2000,"automatic_removal":false});
        }
        Mode::Locations=>{
            report.categories.insert("locations",vec![]);let mut counts=BTreeMap::<&'static str,usize>::new();let mut cache=HashMap::<(&str,Option<u64>),&'static str>::new();
            for (i,t) in report.tracks.iter().enumerate(){if i%64==0{check(cancel)?;progress(i,total)}
                let status=*cache.entry((&t.location,t.size)).or_insert_with(||crate::media_map::reference_status(&t.location,t.size));
                *counts.entry(status).or_default()+=1;
                if status!="exists"{report.categories.get_mut("locations").unwrap().push(Entry{group:None,track:i,reason:status});}
            }
            report.summary=json!({"mode":"locations","checked_tracks":total,"reference_checks":cache.len(),"counts":counts,"issue_rows":report.categories["locations"].len(),"stat_only":true,"read_media":false,"device_access":false,"automatic_removal":false});
        }
    }
    check(cancel)?;progress(total,total);Ok(report)
}
