// SPDX-License-Identifier: AGPL-3.0-only
//! Disposable, non-authoritative index for an in-progress local scan.
//! No media is copied or decoded. Only the main import may publish a master.
use crate::{catalog::{self,Db},folder::SourceFingerprint};
use serde_json::{Value,json};
use std::{fs,io::Read,os::unix::fs::{MetadataExt,DirBuilderExt},path::{Path,PathBuf},sync::{Arc,atomic::{AtomicBool,Ordering},mpsc},thread,time::{Duration,Instant}};
const BATCH:usize=256;
const INTERVAL:Duration=Duration::from_millis(350);
pub struct PreviewIndex{dir:PathBuf,path:PathBuf,identity:(u64,u64)}
impl PreviewIndex{
    fn create()->Result<Self,String>{
        let mut bytes=[0u8;16];
        fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut bytes)).map_err(|e|e.to_string())?;
        let token=bytes.iter().map(|v|format!("{v:02x}")).collect::<String>();
        let dir=std::env::temp_dir().join(format!("wapititune-import-{token}"));
        fs::DirBuilder::new().mode(0o700).create(&dir).map_err(|e|e.to_string())?;
        let m=fs::symlink_metadata(&dir).map_err(|e|e.to_string())?;
        let index=Self{path:dir.join("preview.sqlite"),dir,identity:(m.dev(),m.ino())};
        // The existing catalog reader and artwork/URI validation can operate
        // on this private index. No import ever uses this as its destination.
        catalog::build_catalog(&json!({"Library Persistent ID":token,"Tracks":{},"Playlists":[],"RockDock Import Preview":true}),&index.path)?;
        let db=Db::open(&index.path,2)?;
        db.exec("PRAGMA journal_mode=WAL")?;
        db.exec("PRAGMA synchronous=NORMAL")?;
        db.exec("CREATE TABLE preview_members(id INTEGER PRIMARY KEY,artist TEXT NOT NULL,album TEXT NOT NULL,album_artist TEXT NOT NULL)")?;
        db.exec("CREATE INDEX preview_artist_members ON preview_members(artist,id)")?;
        db.exec("CREATE INDEX preview_album_members ON preview_members(album,album_artist,id)")?;
        db.exec("CREATE TABLE preview_facets(kind TEXT NOT NULL,key TEXT NOT NULL,secondary TEXT NOT NULL,representative INTEGER NOT NULL,count INTEGER NOT NULL,PRIMARY KEY(kind,key,secondary))")?;
        db.exec("CREATE INDEX preview_facet_order ON preview_facets(kind,representative)")?;
        Ok(index)
    }
    pub fn path(&self)->&Path{&self.path}
    /// Stable discovery order, bounded pages. Group counts are materialized
    /// by the writer (no repeated whole-track aggregation on the UI thread).
    pub fn page(&self,kind:&str,key:&str,secondary:&str,offset:usize)->Result<Value,String>{
        let db=Db::open(&self.path,1)?;
        db.exec("PRAGMA busy_timeout=200")?;
        db.exec("BEGIN")?;
        let offs=offset.min(250_000).to_string();
        let result=match kind{
            "artists"|"albums"=>{
                let n=db.prepare("SELECT COUNT(*) FROM preview_facets WHERE kind=?")?.run(&[kind],1)?;
                let rows=db.prepare("SELECT key,secondary,representative,count FROM preview_facets WHERE kind=? ORDER BY representative LIMIT 100 OFFSET ?")?.run(&[kind,&offs],4)?;
                json!({"count":num(&n),"rows":rows.into_iter().map(|r|json!({"group":true,"key":r[0],"secondary":r[1],"title":if r[0].is_empty(){"Inconnu"}else{&r[0]},"artist":r[1],"id":r[2],"count":r[3]})).collect::<Vec<_>>()})
            }
            "tracks"|"artist-tracks"|"album-tracks"=>{
                let (condition,args)=match kind{
                    "tracks"=>("1",vec![]),
                    "artist-tracks"=>("m.artist=?",vec![key]),
                    "album-tracks"=>("m.album=? AND m.album_artist=?",vec![key,secondary]),
                    _=>unreachable!(),
                };
                let count=if kind=="tracks"{db.prepare("SELECT value FROM metadata WHERE key='track_count'")?.run(&[],1)?}
                    else{db.prepare(&format!("SELECT COUNT(*) FROM preview_members m WHERE {condition}"))?.run(&args,1)?};
                let mut bind=args;bind.push(&offs);
                let rows=db.prepare(&format!("SELECT t.track_id,t.persistent_id,t.title,t.artist,t.album FROM preview_members m JOIN tracks t ON t.track_id=CAST(m.id AS TEXT) WHERE {condition} ORDER BY m.id LIMIT 100 OFFSET ?"))?.run(&bind,5)?;
                json!({"count":num(&count),"rows":rows.into_iter().map(|r|json!({"group":false,"id":r[0],"persistent_id":r[1],"title":r[2],"artist":r[3],"album":r[4]})).collect::<Vec<_>>()})
            }
            _=>return Err("Invalid preview category".into())
        };
        db.exec("COMMIT")?;
        Ok(result)
    }
    /// User-initiated playback only; source must still match the recognized
    /// regular file. No path is accepted from an arbitrary UI string.
    pub fn media_uri(&self,id:&str)->Result<String,String>{
        let db=Db::open(&self.path,1)?;
        db.exec("PRAGMA busy_timeout=200")?;
        let rows=db.prepare("SELECT raw FROM tracks WHERE track_id=?")?.run(&[id],1)?;
        let raw:Value=serde_json::from_str(rows.first().and_then(|r|r.first()).ok_or("Track not found")?).map_err(|e|e.to_string())?;
        let expected:SourceFingerprint=serde_json::from_value(raw["RockDock Source Fingerprint"].clone()).map_err(|_|"Missing recognized identity")?;
        let uri=raw["Location"].as_str().ok_or("Missing local source")?;
        let path=catalog::decode_local_file_uri(uri)?;
        let m=fs::symlink_metadata(&path).map_err(|e|e.to_string())?;
        if !m.is_file()||m.file_type().is_symlink()||expected!=SourceFingerprint::from_metadata(&m){
            return Err("Le fichier a changé depuis sa reconnaissance.".into())
        }
        catalog::media_uri(&self.path,id)
    }
}
fn num(rows:&[Vec<String>])->usize{rows.first().and_then(|r|r.first()).and_then(|v|v.parse().ok()).unwrap_or(0)}
impl Drop for PreviewIndex{
    fn drop(&mut self){
        if fs::symlink_metadata(&self.dir).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==self.identity){
            let _=fs::remove_dir_all(&self.dir);
        }
    }
}
fn write_batch(db:&Db,rows:&mut Vec<Value>,total:&mut usize)->Result<(),String>{
    if rows.is_empty(){return Ok(())}
    db.exec("BEGIN IMMEDIATE")?;
    let result=(||{
        let mut track=db.prepare("INSERT INTO tracks VALUES(?,?,?,?,?,?,?,?,?,?)")?;
        let mut member=db.prepare("INSERT INTO preview_members VALUES(?,?,?,?)")?;
        let mut facet=db.prepare("INSERT INTO preview_facets VALUES(?,?,?,?,1) ON CONFLICT(kind,key,secondary) DO UPDATE SET count=count+1")?;
        for row in rows.iter(){
            let get=|k:&str|row[k].as_str().unwrap_or("");
            let id=row["Track ID"].as_u64().ok_or("Missing preview track ID")?;
            if id!=*total as u64+1{return Err("Preview order is not contiguous".into())}
            let id=id.to_string();let pid=get("Persistent ID");let title=get("Name");let artist=get("Artist");let album=get("Album");
            let album_artist=get("Album Artist");let aa=if album_artist.is_empty(){artist}else{album_artist};
            let raw=row.to_string();
            // No search index is consumed by the bounded preview UI.
            track.run(&[&id,pid,title,artist,album,title,artist,album,&raw,""],0)?;
            member.run(&[&id,artist,album,aa],0)?;
            facet.run(&["artists",artist,"",&id],0)?;
            facet.run(&["albums",album,aa,&id],0)?;
            *total+=1;
        }
        db.prepare("UPDATE metadata SET value=? WHERE key='track_count'")?.run(&[&total.to_string()],0)?;
        Ok::<_,String>(())
    })();
    if let Err(e)=result{let _=db.exec("ROLLBACK");return Err(e)}
    db.exec("COMMIT")?;
    rows.clear();
    Ok(())
}
/// One bounded writer. The first completed track is published immediately;
/// subsequent records become visible every 350ms or 256 rows, whichever
/// comes first, even if the scanner stalls after sending a partial batch.
pub struct PreviewSession{
    tx:Option<mpsc::SyncSender<Value>>,
    writer:Option<thread::JoinHandle<Result<(),String>>>,
    aborted:Arc<AtomicBool>,
}
impl PreviewSession{
    pub fn start(cancel:Arc<AtomicBool>,mut on_commit:impl FnMut(Arc<PreviewIndex>,usize)+Send+'static)->Result<Self,String>{
        let index=Arc::new(PreviewIndex::create()?);
        let (tx,rx)=mpsc::sync_channel::<Value>(BATCH);
        let aborted=Arc::new(AtomicBool::new(false));let stop=aborted.clone();
        let writer=thread::spawn(move||{
            let db=Db::open(index.path(),2)?;
            db.exec("PRAGMA busy_timeout=1000")?;db.exec("PRAGMA synchronous=NORMAL")?;
            let mut rows=Vec::with_capacity(BATCH);let mut total=0;let mut deadline=Instant::now()+INTERVAL;
            loop{
                if cancel.load(Ordering::Relaxed)||stop.load(Ordering::Relaxed){return Err("Import preview cancelled".into())}
                let disconnected=match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())){
                    Ok(row)=>{rows.push(row);false},
                    Err(mpsc::RecvTimeoutError::Timeout)=>false,
                    Err(mpsc::RecvTimeoutError::Disconnected)=>true,
                };
                if cancel.load(Ordering::Relaxed)||stop.load(Ordering::Relaxed){return Err("Import preview cancelled".into())}
                if total==0||rows.len()>=BATCH||Instant::now()>=deadline||disconnected{
                    if !rows.is_empty(){write_batch(&db,&mut rows,&mut total)?;on_commit(index.clone(),total);}
                    deadline=Instant::now()+INTERVAL;
                }
                if disconnected{return Ok(())}
            }
        });
        Ok(Self{tx:Some(tx),writer:Some(writer),aborted})
    }
    /// The terminal None from scan_observed joins the writer before ITL publication.
    pub fn observe(&mut self,row:Option<&Value>)->Result<(),String>{
        if let Some(row)=row{
            self.tx.as_ref().ok_or("Preview closed")?.send(row.clone()).map_err(|_|"Preview writer stopped".into())
        }else{
            self.tx.take();
            self.writer.take().ok_or("Preview writer missing")?.join().map_err(|_|"Preview writer panicked")?
        }
    }
}
impl Drop for PreviewSession{
    fn drop(&mut self){
        self.aborted.store(true,Ordering::Relaxed);
        self.tx.take();
        if let Some(writer)=self.writer.take(){let _=writer.join();}
    }
}
