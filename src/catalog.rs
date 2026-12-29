// SPDX-License-Identifier: AGPL-3.0-only
//! Local SQLite catalog. A small RAII wrapper over installed SQLite keeps the
//! offline milestone dependency-light; replace with rusqlite after review.
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs::{self, OpenOptions},
    os::unix::{ffi::OsStrExt, fs::{OpenOptionsExt,MetadataExt}},
    path::Path,
    ptr::{self, NonNull},
};

#[link(name = "sqlite3")]
unsafe extern "C" {
    fn sqlite3_open_v2(
        path: *const c_char,
        db: *mut *mut c_void,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_errmsg(db: *mut c_void) -> *const c_char;
    fn sqlite3_prepare_v2(
        db: *mut c_void,
        sql: *const c_char,
        n: c_int,
        stmt: *mut *mut c_void,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_finalize(stmt: *mut c_void) -> c_int;
    fn sqlite3_step(stmt: *mut c_void) -> c_int;
    fn sqlite3_reset(stmt: *mut c_void) -> c_int;
    fn sqlite3_clear_bindings(stmt: *mut c_void) -> c_int;
    fn sqlite3_bind_text(
        stmt: *mut c_void,
        i: c_int,
        value: *const c_char,
        n: c_int,
        destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    ) -> c_int;
    fn sqlite3_column_text(stmt: *mut c_void, column: c_int) -> *const u8;
    fn sqlite3_column_bytes(stmt: *mut c_void, column: c_int) -> c_int;
    fn sqlite3_create_function_v2(db:*mut c_void,name:*const c_char,n:c_int,flags:c_int,data:*mut c_void,
        function:Option<unsafe extern "C" fn(*mut c_void,c_int,*mut *mut c_void)>,
        step:Option<unsafe extern "C" fn(*mut c_void,c_int,*mut *mut c_void)>,
        finalizer:Option<unsafe extern "C" fn(*mut c_void)>,destroy:Option<unsafe extern "C" fn(*mut c_void)>)->c_int;
    fn sqlite3_value_text(value:*mut c_void)->*const u8;
    fn sqlite3_value_bytes(value:*mut c_void)->c_int;
    fn sqlite3_result_int(context:*mut c_void,value:c_int);
    fn sqlite3_result_error(context:*mut c_void,message:*const c_char,len:c_int);
    fn sqlite3_limit(db: *mut c_void, id: c_int, new_val: c_int) -> c_int;
    fn sqlite3_progress_handler(
        db: *mut c_void,
        n: c_int,
        callback: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
        data: *mut c_void,
    );
}
const ROW: c_int = 100;
const DONE: c_int = 101;
pub(crate) struct Db(NonNull<c_void>);
impl Drop for Db {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.0.as_ptr());
        }
    }
}
impl Db {
    pub(crate) fn open(path: &Path, flags: c_int) -> Result<Self, String> {
        let file = CString::new(path.as_os_str().as_bytes()).map_err(|_| "Invalid path")?;
        let mut p = ptr::null_mut();
        let rc = unsafe { sqlite3_open_v2(file.as_ptr(), &mut p, flags, ptr::null()) };
        let db = Self(NonNull::new(p).ok_or("SQLite allocation failed")?);
        if rc != 0 {
            return Err(db.error());
        }
        Ok(db)
    }
    fn error(&self) -> String {
        unsafe { CStr::from_ptr(sqlite3_errmsg(self.0.as_ptr())) }
            .to_string_lossy()
            .into_owned()
    }
    pub(crate) fn prepare(&self, sql: &str) -> Result<Stmt<'_>, String> {
        let sql = CString::new(sql).map_err(|_| "Invalid SQL")?;
        let mut p = ptr::null_mut();
        let rc = unsafe {
            sqlite3_prepare_v2(self.0.as_ptr(), sql.as_ptr(), -1, &mut p, ptr::null_mut())
        };
        if rc != 0 {
            return Err(self.error());
        }
        Ok(Stmt {
            p: NonNull::new(p).ok_or("Empty SQL")?,
            db: self,
        })
    }
    pub(crate) fn exec(&self, sql: &str) -> Result<(), String> {
        self.prepare(sql)?.run(&[], 0).map(|_| ())
    }
}
/// Conservative resource limits for externally supplied SQLite snapshots.
pub(crate) struct ReadBudget<'a> {
    db: &'a Db,
    _deadline: Box<std::time::Instant>,
}
unsafe extern "C" fn read_deadline(data: *mut c_void) -> c_int {
    if data.is_null() {
        return 1;
    }
    let deadline = unsafe { &*(data as *const std::time::Instant) };
    (std::time::Instant::now() >= *deadline) as c_int
}
impl Drop for ReadBudget<'_> {
    fn drop(&mut self) {
        unsafe { sqlite3_progress_handler(self.db.0.as_ptr(), 0, None, ptr::null_mut()) }
    }
}
impl Db {
    pub(crate) fn restrict_snapshot(&self) -> ReadBudget<'_> {
        // SQLITE_LIMIT_LENGTH, SQL_LENGTH, COLUMN, EXPR_DEPTH, ATTACHED.
        let mut deadline = Box::new(std::time::Instant::now() + std::time::Duration::from_secs(15));
        unsafe {
            for (id, max) in [
                (0, 2 * 1024 * 1024),
                (1, 128 * 1024),
                (2, 512),
                (3, 100),
                (7, 0),
            ] {
                sqlite3_limit(self.0.as_ptr(), id, max);
            }
            sqlite3_progress_handler(
                self.0.as_ptr(),
                10000,
                Some(read_deadline),
                (&mut *deadline as *mut std::time::Instant).cast(),
            );
        }
        ReadBudget {
            db: self,
            _deadline: deadline,
        }
    }
}
pub(crate) struct Stmt<'a> {
    p: NonNull<c_void>,
    db: &'a Db,
}
impl Drop for Stmt<'_> {
    fn drop(&mut self) {
        unsafe {
            sqlite3_finalize(self.p.as_ptr());
        }
    }
}
impl Stmt<'_> {
    pub(crate) fn run(
        &mut self,
        args: &[&str],
        columns: usize,
    ) -> Result<Vec<Vec<String>>, String> {
        let p = self.p.as_ptr();
        // SQLITE_STATIC bindings borrow args only until reset/clear, which
        // occurs on every return path below before these references expire.
        let result = (|| {
            for (i, arg) in args.iter().enumerate() {
                let n = c_int::try_from(arg.len()).map_err(|_| "Column too large")?;
                let rc =
                    unsafe { sqlite3_bind_text(p, (i + 1) as c_int, arg.as_ptr().cast(), n, None) };
                if rc != 0 {
                    return Err(self.db.error());
                }
            }
            let mut rows = Vec::new();
            loop {
                match unsafe { sqlite3_step(p) } {
                    DONE => return Ok(rows),
                    ROW => {
                        let mut row = Vec::with_capacity(columns);
                        for i in 0..columns {
                            let v = unsafe { sqlite3_column_text(p, i as c_int) };
                            let n = unsafe { sqlite3_column_bytes(p, i as c_int) };
                            let bytes = if v.is_null() {
                                &[][..]
                            } else {
                                unsafe { std::slice::from_raw_parts(v, n as usize) }
                            };
                            row.push(
                                String::from_utf8(bytes.to_vec())
                                    .map_err(|_| "Invalid UTF-8 from SQLite")?,
                            );
                        }
                        rows.push(row);
                    }
                    _ => return Err(self.db.error()),
                }
            }
        })();
        unsafe {
            sqlite3_reset(p);
            sqlite3_clear_bindings(p);
        }
        result
    }
}
fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}
fn sort_text(v: &Value, key: &str, fallback: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(fallback)
        .to_lowercase()
}

const SEARCH_FIELDS:&[&str]=&["Name","Artist","Album","Album Artist","Composer","Genre","Grouping","Sort Name","Sort Artist","Sort Album","Sort Album Artist","Sort Composer"];
fn searchable_text(raw:&Value)->String{
    SEARCH_FIELDS.iter().filter_map(|k|raw.get(*k).and_then(Value::as_str)).map(str::to_lowercase).collect::<Vec<_>>().join("\u{1f}")
}
fn has_search_text(db:&Db)->Result<bool,String>{
    Ok(db.prepare("PRAGMA table_info(tracks)")?.run(&[],6)?.iter().any(|r|r[1]=="search_text"))
}

fn ensure_search_indexes(db:&Db)->Result<(),String>{
    db.exec(r#"CREATE INDEX IF NOT EXISTS tracks_reference_order ON tracks((CASE WHEN substr(sort_artist,1,1) GLOB '[0-9]' THEN 1 ELSE 0 END),sort_artist,sort_album,CAST(COALESCE(json_extract(raw,'$."Disc Number"'),'') AS INTEGER),CAST(COALESCE(json_extract(raw,'$."Track Number"'),'') AS INTEGER),sort_title,track_id)"#)?;
    db.exec("CREATE INDEX IF NOT EXISTS tracks_title_order ON tracks(sort_title,track_id)")?;
    // Album identity is a pair (title, album artist, falling back to artist).
    // This expression index avoids reparsing all raw JSON twice per facet page.
    // Fresh derived caches and explicit optimize_catalog_search only; legacy
    // read-only catalogs retain their original schema and use the same query.
    db.exec(r#"CREATE INDEX IF NOT EXISTS tracks_album_group ON tracks(album,COALESCE(NULLIF(json_extract(raw,'$."Album Artist"'),''),artist),track_id)"#)
}
/// Explicit metadata-only upgrade for older RockDock catalogs. The source
/// media, imported XML/ITL, identifiers and playlist records are untouched.
/// Transactional DDL/backfill rolls back on cancellation or any error.
pub fn optimize_catalog_search(path:&Path,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    let check=||if cancel.load(Ordering::Relaxed){Err::<(),String>("Search optimization cancelled; catalog unchanged".into())}else{Ok(())};
    check()?;
    let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    let had=has_search_text(&db)?;
    let total=count_sql(&db,"SELECT COUNT(*) FROM tracks",&[])?;
    let mut updated=0usize;
    if !had{
        db.exec("ALTER TABLE tracks ADD COLUMN search_text TEXT NOT NULL DEFAULT ''")?;
        let mut last=String::new();let mut update=db.prepare("UPDATE tracks SET search_text=? WHERE track_id=?")?;
        loop{
            check()?;
            let rows=db.prepare("SELECT track_id,raw FROM tracks WHERE track_id>? ORDER BY track_id LIMIT 500")?.run(&[&last],2)?;
            if rows.is_empty(){break}
            for row in rows{
                check()?;
                let raw:Value=serde_json::from_str(&row[1]).map_err(|e|e.to_string())?;
                update.run(&[&searchable_text(&raw),&row[0]],0)?;
                last=row[0].clone();updated+=1;
            }
            progress(updated,total);
        }
        if updated!=total{return Err("Metadata index count mismatch; catalog unchanged".into())}
    }
    check()?;ensure_search_indexes(&db)?;check()?;
    db.exec("COMMIT")?;
    Ok(json!({"metadata_records":total,"new_search_records":updated,"media_files_touched":0,"already_indexed":had}))
}
// Legacy catalogs stay strictly read-only. SQLite borrows each argument for
// the callback lifetime; copy/lowercase only bounded UTF-8 metadata, never
// retain pointers or permit invocation from schema objects.
unsafe extern "C" fn legacy_search_matches(context:*mut c_void,n:c_int,values:*mut *mut c_void){
    let result=std::panic::catch_unwind(||->Result<bool,()>{
        if n!=2||values.is_null(){return Err(())}
        let value=|i:usize|->Result<&str,()>{
            let v=unsafe{*values.add(i)};
            if v.is_null(){return Err(())}
            let p=unsafe{sqlite3_value_text(v)};
            let len=unsafe{sqlite3_value_bytes(v)};
            if p.is_null(){return Ok("")}
            if !(0..=2*1024*1024).contains(&len){return Err(())}
            std::str::from_utf8(unsafe{std::slice::from_raw_parts(p,len as usize)}).map_err(|_|())
        };
        let hay=value(0)?.to_lowercase();let needle=value(1)?;
        Ok(needle.split('\u{1f}').all(|term|hay.contains(term)))
    });
    match result{
        Ok(Ok(matches))=>unsafe{sqlite3_result_int(context,matches as c_int)},
        _=>unsafe{sqlite3_result_error(context,c"Invalid legacy search metadata".as_ptr(),-1)}
    }
}
fn search_where(db:&Db,query:&str,args:&mut Vec<String>)->Result<Option<String>,String>{
    let normalized=query.to_lowercase();
    if normalized.len()>2048||normalized.chars().any(|c|c.is_control()&&!c.is_whitespace()){return Err("Search is too long or has invalid characters".into())}
    // Quotes keep a phrase together. An unfinished quote works while typing;
    // unquoted words may span metadata fields. No wildcard interpretation.
    let mut tokens=Vec::<String>::new();let mut token=String::new();let mut quoted=false;
    for c in normalized.chars(){
        if c=='"'{quoted=!quoted;continue}
        if c.is_whitespace()&&!quoted{if !token.is_empty(){tokens.push(std::mem::take(&mut token));}}
        else{token.push(c)}
    }
    if !token.is_empty(){tokens.push(token)}
    if tokens.is_empty(){return Ok(None)}
    if tokens.len()>24{return Err("Search has too many terms".into())}
    if has_search_text(db)?{
        let mut terms=Vec::new();
        for term in tokens{terms.push("instr(t.search_text,?)>0");args.push(term);}
        return Ok(Some(format!("({})",terms.join(" AND "))))
    }
    // SQLITE_UTF8 | SQLITE_DETERMINISTIC | SQLITE_DIRECTONLY.
    let rc=unsafe{sqlite3_create_function_v2(db.0.as_ptr(),c"rockdock_legacy_matches".as_ptr(),2,1|0x800|0x80000,ptr::null_mut(),Some(legacy_search_matches),None,None,None)};
    if rc!=0{return Err(db.error())}
    let fields=SEARCH_FIELDS.iter().map(|key|format!(r#"COALESCE(json_extract(t.raw,'$."{key}"'),'')"#)).collect::<Vec<_>>().join("||char(31)||");
    args.push(tokens.join("\u{1f}"));
    Ok(Some(format!("rockdock_legacy_matches({fields},?)=1")))
}
fn number(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_u64)
        .map(|i| i.to_string())
        .unwrap_or_default()
}

/// Builds a new catalog from an already validated import. Refuses existing
/// files and removes only the newly created file if construction fails.
/// Never touches the source library.
/// New empty local library with independent, random stable identities.
pub fn create_empty_library(dest:&Path,name:&str)->Result<(),String>{
    use std::io::Read;
    let name=name.trim();
    if name.is_empty()||name.chars().count()>128||name.chars().any(char::is_control){return Err("Invalid library name".into())}
    let mut random=[0u8;16];std::fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut random)).map_err(|e|e.to_string())?;
    let pid=|bytes:&[u8]|bytes.iter().map(|b|format!("{b:02X}")).collect::<String>();
    build_catalog(&json!({"Library Persistent ID":pid(&random[..8]),"RockDock Library Name":name,"Major Version":1,"Minor Version":1,"Application Version":"RockDock","Tracks":{},
        "Playlists":[{"Name":"Musique","Playlist Persistent ID":pid(&random[8..]),"Master":true,"Playlist Items":[]}]}),dest)
}
pub fn build_catalog(library: &Value, dest: &Path) -> Result<(), String> {
    build_catalog_cancellable(library, dest, &std::sync::atomic::AtomicBool::new(false))
}
pub fn build_catalog_cancellable(
    library: &Value,
    dest: &Path,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<(), String> {
    let check = || {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            Err("Import annulé; aucun catalogue créé".to_owned())
        } else {
            Ok(())
        }
    };
    check()?;
    // Read-only metadata. Numeric Track IDs are scoped to this import;
    // persistent IDs are preserved for future cross-import matching.
    let tracks = library
        .get("Tracks")
        .and_then(Value::as_object)
        .ok_or("Missing tracks")?;
    let playlists = library
        .get("Playlists")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let parent = dest.parent().unwrap_or(Path::new("."));
    let name = dest
        .file_name()
        .ok_or("Invalid destination")?
        .to_string_lossy();
    // Build in a temporary sibling, then publish exclusively with a hard link
    // (same directory) so an existing destination can NEVER be overwritten.
    let mut tmp = None;
    for n in 0..100 {
        let candidate = parent.join(format!(".{name}.rockdock-{}-{n}.tmp", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&candidate)
        {
            Ok(f) => {
                let m=f.metadata().map_err(|e|e.to_string())?;
                tmp = Some((candidate,(m.dev(),m.ino())));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let (tmp,stage_identity) = tmp.ok_or("Unable to allocate temporary catalog")?;
    let owned=||location_catalog_identity(&tmp).ok()==Some(stage_identity);
    let result = (|| {
        if !owned(){return Err("Temporary catalog path replaced".into())}
        let db = Db::open(&tmp, 2|0x01000000)?;
        db.exec("PRAGMA journal_mode=DELETE")?;
        db.exec("BEGIN IMMEDIATE")?;
        db.exec("CREATE TABLE metadata(key TEXT PRIMARY KEY,value TEXT NOT NULL)")?;
        db.exec("CREATE TABLE tracks(track_id TEXT PRIMARY KEY,persistent_id TEXT,title TEXT,artist TEXT,album TEXT,sort_title TEXT,sort_artist TEXT,sort_album TEXT,raw TEXT NOT NULL,search_text TEXT NOT NULL)")?;
        db.exec("CREATE TABLE playlists(ordinal INTEGER PRIMARY KEY,persistent_id TEXT,parent_id TEXT,name TEXT,raw TEXT NOT NULL)")?;
        db.exec("CREATE TABLE playlist_items(playlist_ordinal INTEGER,position INTEGER,track_id TEXT,raw TEXT NOT NULL,PRIMARY KEY(playlist_ordinal,position))")?;
        {
            let mut ins = db.prepare("INSERT INTO tracks VALUES(?,?,?,?,?,?,?,?,?,?)")?;
            for v in tracks.values() {
                check()?;
                let tid = number(v, "Track ID");
                let pid = text(v, "Persistent ID");
                let title = text(v, "Name");
                let artist = text(v, "Artist");
                let album = text(v, "Album");
                let (st, sa, sal) = (
                    sort_text(v, "Sort Name", &title),
                    sort_text(v, "Sort Artist", &artist),
                    sort_text(v, "Sort Album", &album),
                );
                let raw = v.to_string();
                ins.run(
                    &[&tid, &pid, &title, &artist, &album, &st, &sa, &sal, &raw,&searchable_text(v)],
                    0,
                )?;
            }
            let mut lp = db.prepare("INSERT INTO playlists VALUES(?,?,?,?,?)")?;
            let mut li = db.prepare("INSERT INTO playlist_items VALUES(?,?,?,?)")?;
            for (i, v) in playlists.iter().enumerate() {
                check()?;
                let index = i.to_string();
                let pid = text(v, "Playlist Persistent ID");
                let parent = text(v, "Parent Persistent ID");
                let name = text(v, "Name");
                let raw = v.to_string();
                lp.run(&[&index, &pid, &parent, &name, &raw], 0)?;
                if let Some(items) = v.get("Playlist Items").and_then(Value::as_array) {
                    for (j, item) in items.iter().enumerate() {
                        check()?;
                        li.run(
                            &[
                                &index,
                                &j.to_string(),
                                &number(item, "Track ID"),
                                &item.to_string(),
                            ],
                            0,
                        )?;
                    }
                }
            }
            let mut meta = db.prepare("INSERT INTO metadata VALUES(?,?)")?;
            meta.run(&["schema_version", "1"], 0)?;
            meta.run(&["track_count", &tracks.len().to_string()], 0)?;
            meta.run(&["playlist_count", &playlists.len().to_string()], 0)?;
            meta.run(
                &[
                    "library_persistent_id",
                    &text(library, "Library Persistent ID"),
                ],
                0,
            )?;
            let raw_meta = library
                .as_object()
                .ok_or("Invalid library")?
                .iter()
                .filter(|(key, _)| *key != "Tracks" && *key != "Playlists")
                .map(|(key, v)| (key.clone(), v.clone()))
                .collect::<serde_json::Map<_, _>>();
            meta.run(
                &["library_metadata", &Value::Object(raw_meta).to_string()],
                0,
            )?;
        }
        db.exec("CREATE INDEX tracks_artist_order ON tracks(sort_artist,sort_album,sort_title,track_id)")?;
        ensure_search_indexes(&db)?;
        db.exec("CREATE INDEX tracks_pid ON tracks(persistent_id)")?;
        db.exec("COMMIT")?;
        drop(db);
        // fsync the finished local database before visible publication.
        let stage=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(&tmp).map_err(|e|e.to_string())?;
        let m=stage.metadata().map_err(|e|e.to_string())?;
        if !m.is_file()||(m.dev(),m.ino())!=stage_identity||!owned(){return Err("Temporary catalog replaced before publication".into())}
        stage.sync_all().map_err(|e|e.to_string())?;
        check()?;
        if !owned(){return Err("Temporary catalog path replaced before publication".into())}
        fs::hard_link(&tmp, dest)
            .map_err(|e| format!("Cannot publish new catalog; destination must not exist: {e}"))?;
        Ok(())
    })();
    if owned(){let _=fs::remove_file(&tmp);}
    result
}

/// Page API for the eventual virtualized list. Opens an existing catalog
/// strictly read-only; first render does not reparse XML or scan media files.
pub fn page(path:&Path,limit:usize,offset:usize,query:&str)->Result<Value,String>{
    sorted_tracks(path,None,None,false,&ColumnFilters::default(),"default",false,limit,offset,query)
}

/// Local removal is a catalog-only visibility overlay. Baseline data and
/// original occurrence positions remain intact, including deleted tracks.
fn removal_table(db:&Db)->Result<bool,String>{
    Ok(!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='removed_tracks'")?.run(&[],1)?.is_empty())
}
fn active_clause(db:&Db,id:&str)->Result<String,String>{
    Ok(if removal_table(db)?{format!("NOT EXISTS (SELECT 1 FROM removed_tracks h WHERE h.track_id={id})")}else{"1".into()})
}
fn removed_ids(db:&Db)->Result<std::collections::HashSet<String>,String>{
    if !removal_table(db)?{return Ok(Default::default())}
    Ok(db.prepare("SELECT track_id FROM removed_tracks")?.run(&[],1)?.into_iter().map(|r|r[0].clone()).collect())
}
fn filter_removed_items(items:&mut Vec<Value>,removed:&std::collections::HashSet<String>){
    items.retain(|v|!removed.contains(&number(v,"Track ID")));
}
fn visible_playlist_raw(mut raw:Value,removed:&std::collections::HashSet<String>)->Value{
    if let Some(items)=raw.get_mut("Playlist Items").and_then(Value::as_array_mut){filter_removed_items(items,removed)}raw
}
fn visible_imported_ids(db:&Db,raw:&Value)->Result<Vec<String>,String>{
    let removed=removed_ids(db)?;let mut ids=imported_track_ids(raw)?;ids.retain(|id|!removed.contains(id));Ok(ids)
}
fn ensure_track_active(db:&Db,id:&str)->Result<(),String>{
    if !track_exists(db,id)?{return Err("Track missing or removed from library".into())}Ok(())
}
fn removal_review(db:&Db,identity:(u64,u64),ids:&[String],cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    removal_check(cancel)?;verify_catalog(db)?;
    if ids.is_empty()||ids.len()>1000{return Err("Select 1–1000 library tracks".into())}
    let unique=ids.iter().cloned().collect::<std::collections::BTreeSet<_>>();
    if unique.is_empty()||unique.len()>1000||unique.iter().any(|id|id.parse::<u64>().is_err()) {return Err("Select 1–1000 distinct library tracks".into())}
    let encoded=serde_json::to_string(&unique).map_err(|e|e.to_string())?;
    let rows=db.prepare(&format!("SELECT track_id,persistent_id,title,artist,raw FROM tracks t WHERE track_id IN (SELECT value FROM json_each(?)) AND {} ORDER BY track_id",active_clause(db,"t.track_id")?))?.run(&[&encoded],5)?;
    if rows.len()!=unique.len(){return Err("Selection changed or some tracks are already removed".into())}
    let checked=rows.iter().map(|r|json!([r[0],r[1],raw_sha(&json!(r[4]))])).collect::<Vec<_>>();
    let mut affected=0usize;let mut occurrences=0usize;let mut affected_ids=Vec::new();let mut scanned=0usize;
    for r in db.prepare("SELECT ordinal FROM playlists ORDER BY ordinal")?.run(&[],1)?{
        removal_check(cancel)?;let p=imported_effective(db,r[0].parse().map_err(|_|"Invalid playlist ordinal")?)?;
        if p.deleted{continue}let members=imported_track_ids(&p.raw)?;scanned=scanned.checked_add(members.len()).ok_or("Review limit")?;if scanned>2_000_000{return Err("Removal preview exceeds 2 million playlist occurrences".into())}let count=members.iter().filter(|id|unique.contains(*id)).count();
        if count>0{affected+=1;occurrences=occurrences.checked_add(count).ok_or("Occurrence count overflow")?;affected_ids.push(json!([r[0],p.revision,raw_sha(&p.raw)]));}
    }
    for (id,p) in active_local(db)?{
        removal_check(cancel)?;let members=local_members(db,&p)?;scanned=scanned.checked_add(members.len()).ok_or("Review limit")?;if scanned>2_000_000{return Err("Removal preview exceeds 2 million playlist occurrences".into())}let count=members.iter().filter(|id|unique.contains(*id)).count();
        if count>0{affected+=1;occurrences=occurrences.checked_add(count).ok_or("Occurrence count overflow")?;affected_ids.push(json!([LOCAL_PLAYLIST_OFFSET+id,p.revision,raw_sha(&json!(members))]));}
    }
    let mut report=json!({"count":unique.len(),"affected_lists":affected,"affected_occurrences":occurrences,"local_only":true,"tracks":rows.iter().take(20).map(|r|json!({"id":r[0],"title":r[2],"artist":r[3]})).collect::<Vec<_>>()});
    report["token"]=json!(raw_sha(&json!({"identity":identity,"library":library_id(db)?,"tracks":checked,"affected":affected_ids,"report":report})));Ok(report)
}
fn removal_check(cancel:&std::sync::atomic::AtomicBool)->Result<(),String>{
    if cancel.load(std::sync::atomic::Ordering::Relaxed){Err("Retrait annulé; catalogue intact".into())}else{Ok(())}
}
pub fn preview_track_removal(path:&Path,ids:&[String])->Result<Value,String>{preview_track_removal_cancellable(path,ids,&std::sync::atomic::AtomicBool::new(false))}
pub fn preview_track_removal_cancellable(path:&Path,ids:&[String],cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    removal_check(cancel)?;let identity=location_catalog_identity(path)?;let db=Db::open(path,1|0x01000000)?;db.exec("BEGIN")?;let report=removal_review(&db,identity,ids,cancel)?;
    if location_catalog_identity(path)?!=identity{return Err("Catalog replaced; review again".into())}db.exec("COMMIT")?;Ok(report)
}
pub fn remove_library_tracks(path:&Path,ids:&[String],token:&str)->Result<usize,String>{remove_library_tracks_cancellable(path,ids,token,&std::sync::atomic::AtomicBool::new(false))}
pub fn remove_library_tracks_cancellable(path:&Path,ids:&[String],token:&str,cancel:&std::sync::atomic::AtomicBool)->Result<usize,String>{
    removal_check(cancel)?;let identity=location_catalog_identity(path)?;let db=Db::open(path,2|0x01000000)?;db.exec("BEGIN IMMEDIATE")?;let report=removal_review(&db,identity,ids,cancel)?;
    if report["token"].as_str()!=Some(token)||location_catalog_identity(path)?!=identity{return Err("Removal preview is stale; review again".into())}
    db.exec("CREATE TABLE IF NOT EXISTS track_removal_batches(id INTEGER PRIMARY KEY AUTOINCREMENT,undone INTEGER NOT NULL DEFAULT 0)")?;
    db.exec("CREATE TABLE IF NOT EXISTS removed_tracks(track_id TEXT PRIMARY KEY,batch INTEGER NOT NULL)")?;
    // Older desktop releases must not silently show withdrawn titles.
    db.exec("UPDATE metadata SET value='2' WHERE key='schema_version'")?;
    db.exec("INSERT INTO track_removal_batches DEFAULT VALUES")?;
    let batch=db.prepare("SELECT last_insert_rowid()")?.run(&[],1)?[0][0].clone();
    let unique=ids.iter().collect::<std::collections::BTreeSet<_>>();let mut stmt=db.prepare("INSERT INTO removed_tracks VALUES(?,?)")?;
    for id in &unique{removal_check(cancel)?;stmt.run(&[id,&batch],0)?;}drop(stmt);removal_check(cancel)?;
    if location_catalog_identity(path)?!=identity{return Err("Catalog replaced; removal cancelled".into())}db.exec("COMMIT")?;Ok(unique.len())
}
pub fn last_track_removal(path:&Path)->Result<Option<(u64,usize)>,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    if !removal_table(&db)?{return Ok(None)}
    let rows=db.prepare("SELECT batch,COUNT(*) FROM removed_tracks GROUP BY batch ORDER BY batch DESC LIMIT 1")?.run(&[],2)?;
    rows.first().map(|r|Ok((r[0].parse().map_err(|_|"Invalid removal batch")?,r[1].parse().map_err(|_|"Invalid removal count")?))).transpose()
}
pub fn undo_track_removal(path:&Path,batch:u64)->Result<usize,String>{undo_track_removal_cancellable(path,batch,&std::sync::atomic::AtomicBool::new(false))}
pub fn undo_track_removal_cancellable(path:&Path,batch:u64,cancel:&std::sync::atomic::AtomicBool)->Result<usize,String>{
    removal_check(cancel)?;let identity=location_catalog_identity(path)?;let db=Db::open(path,2|0x01000000)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    if !removal_table(&db)?{return Err("No removal to undo".into())}
    let rows=db.prepare("SELECT batch,COUNT(*) FROM removed_tracks GROUP BY batch ORDER BY batch DESC LIMIT 1")?.run(&[],2)?;
    let row=rows.first().ok_or("No removal to undo")?;if row[0]!=batch.to_string(){return Err("Removal batch changed; reload".into())}let count=row[1].parse().map_err(|_|"Invalid removal count")?;
    let missing=db.prepare("SELECT COUNT(*) FROM removed_tracks h LEFT JOIN tracks t ON t.track_id=h.track_id WHERE h.batch=? AND t.track_id IS NULL")?.run(&[&batch.to_string()],1)?;
    if missing.first().and_then(|r|r.first()).map(String::as_str)!=Some("0"){return Err("Removal history is incomplete; undo refused".into())}
    db.prepare("DELETE FROM removed_tracks WHERE batch=?")?.run(&[&batch.to_string()],0)?;
    db.prepare("UPDATE track_removal_batches SET undone=1 WHERE id=?")?.run(&[&batch.to_string()],0)?;
    removal_check(cancel)?;if location_catalog_identity(path)?!=identity{return Err("Catalog replaced; undo cancelled".into())}db.exec("COMMIT")?;Ok(count)
}

/// Compact active metadata snapshot for explicit diagnostics. Bounded fields
/// and aggregate size, no file content, no device or raw plist materialization.
pub(crate) fn triage_snapshot(path:&Path)->Result<Vec<crate::triage::TrackEvidence>,String>{
    let identity=location_catalog_identity(path)?;let db=Db::open(path,1|0x01000000)?;db.exec("BEGIN")?;verify_catalog(&db)?;
    let active=active_clause(&db,"t.track_id")?;
    let budget=db.prepare(&format!(r#"SELECT COUNT(*),COALESCE(SUM(length(CAST(COALESCE(t.title,'') AS BLOB))+length(CAST(COALESCE(t.artist,'') AS BLOB))+length(CAST(COALESCE(t.album,'') AS BLOB))+length(CAST(COALESCE(json_extract(t.raw,'$.Location'),'') AS BLOB))+length(CAST(COALESCE(t.persistent_id,'') AS BLOB))),0),COALESCE(MAX(MAX(length(CAST(COALESCE(t.title,'') AS BLOB)),length(CAST(COALESCE(t.artist,'') AS BLOB)),length(CAST(COALESCE(t.album,'') AS BLOB)),length(CAST(COALESCE(json_extract(t.raw,'$.Location'),'') AS BLOB)),length(CAST(COALESCE(t.persistent_id,'') AS BLOB)))),0) FROM tracks t WHERE {active}"#))?.run(&[],3)?;
    let count=budget[0][0].parse::<usize>().map_err(|_|"Invalid diagnostic count")?;let bytes=budget[0][1].parse::<usize>().map_err(|_|"Invalid diagnostic metadata budget")?;let field_bytes=budget[0][2].parse::<usize>().map_err(|_|"Invalid diagnostic field size")?;
    if field_bytes>16384{return Err("Diagnostic field exceeds 16 KiB; review a smaller copied library".into())}
    if count>200000||bytes>64*1024*1024{return Err("Diagnostic exceeds 200,000 tracks / 64 MiB of metadata".into())}
    let rows=db.prepare(&format!(r#"SELECT t.track_id,t.persistent_id,t.title,t.artist,t.album,COALESCE(json_extract(t.raw,'$.Location'),''),COALESCE(json_extract(t.raw,'$."Total Time"'),''),COALESCE(json_extract(t.raw,'$.Size'),''),COALESCE(json_extract(t.raw,'$."RockDock Metadata Duration Verified"'),1) FROM tracks t WHERE {active} ORDER BY t.track_id LIMIT 200001"#))?.run(&[],9)?;
    if rows.len()!=count{return Err("Diagnostic snapshot changed".into())}
    let tracks=rows.into_iter().map(|r|{
        let duration=r[6].parse::<u64>().ok().filter(|v|*v>0&&*v<=2678400000&&r[8]!="0");
        let size=r[7].parse::<u64>().ok().filter(|v|*v>0);
        crate::triage::TrackEvidence{id:r[0].clone(),pid:r[1].clone(),title:r[2].clone(),artist:r[3].clone(),album:r[4].clone(),location:r[5].clone(),duration_ms:duration,size}
    }).collect();
    if location_catalog_identity(path)?!=identity{return Err("Catalog replaced; retry diagnostics".into())}db.exec("COMMIT")?;Ok(tracks)
}

/// Local playlists, including independently imported device snapshots.
pub fn playlists(path: &Path) -> Result<Value, String> {
    let db = Db::open(path, 1)?;db.exec("BEGIN")?;verify_catalog(&db)?;
    let rows=db.prepare("SELECT p.ordinal,p.persistent_id,p.parent_id,p.name,COUNT(i.position),p.raw FROM playlists p LEFT JOIN playlist_items i ON i.playlist_ordinal=p.ordinal GROUP BY p.ordinal ORDER BY p.ordinal")?.run(&[],6)?;
    let local_xml_imports=if xml_import_table(&db)?{db.prepare("SELECT ordinal FROM xml_playlist_imports")?.run(&[],1)?.into_iter().map(|r|r[0].clone()).collect::<std::collections::HashSet<_>>()}else{std::collections::HashSet::new()};
    let mut all=Vec::new();
    let removed=removed_ids(&db)?;
    for r in rows {
        let ord=r[0].parse::<usize>().map_err(|_|"Invalid imported ordinal")?;
        let baseline:Value=serde_json::from_str(&r[5]).map_err(|e|e.to_string())?;
        let editable=imported_editable(&db,&baseline)?;
        let (raw,mut count,edited)=if let Some(p)=imported_overlay(&db,ord,None)?{
            if p.deleted{continue}
            let count=imported_items(&p.raw)?.len().to_string();
            (p.raw,count,true)
        }else{(baseline,r[4].clone(),false)};
        if !removed.is_empty(){count=imported_track_ids(&raw)?.iter().filter(|id|!removed.contains(*id)).count().to_string();}
        let system=imported_is_system(&raw);
        all.push(json!({"ordinal":r[0],"persistent_id":r[1],"parent_id":text(&raw,"Parent Persistent ID"),"name":text(&raw,"Name"),"count":count,
            "local":local_xml_imports.contains(&r[0]),"editable":editable,"edited":edited,"visible":raw["Visible"]!=false&&!system,"system":system,
            "folder":raw["Folder"]==true,"smart":imported_is_smart(&raw),"smart_kind":imported_smart_kind(&raw)}));
    }
    let lib = library_id(&db)?;
    let recommendation_meta=if recommendation_table(&db,"recommendation_playlists")?{
        db.prepare("SELECT local_id,seed_id,source,max_size FROM recommendation_playlists")?.run(&[],4)?
            .into_iter().map(|r|(r[0].clone(),json!({"seed_id":r[1],"source":r[2],"limit":r[3].parse::<usize>().unwrap_or(25)})))
            .collect::<std::collections::HashMap<_,_>>()
    }else{Default::default()};
    for (id, p) in active_local(&db)? {
        all.push(json!({"ordinal":(LOCAL_PLAYLIST_OFFSET+id).to_string(),"persistent_id":local_pid(&lib,id),"parent_id":p.parent_id,
            "name":p.name,"count":if p.smart_rules.is_some(){"auto".into()}else{p.items.iter().filter(|id|!removed.contains(*id)).count().to_string()},"local":true,"editable":true,"folder":p.folder,"smart":p.smart_rules.is_some(),"smart_kind":p.smart_rules.as_ref().map(|_|"local_calculated"),"rules":p.smart_rules,"recommendation":recommendation_meta.get(&id.to_string())}));
    }
    db.exec("COMMIT")?;Ok(Value::Array(all))
}
/// Bounded playlist page, retaining original order, repeated tracks and
/// unresolved references. A missing track is not silently filtered out.
pub fn playlist_page(path:&Path,ordinal:usize,limit:usize,offset:usize,query:&str)->Result<Value,String>{
    sorted_tracks(path,Some(ordinal),None,false,&ColumnFilters::default(),"default",false,limit,offset,query)
}

/// Reconstruct a portable plist export from an explicitly selected local
/// RockDock catalog. This read-only path is only used for export, not launch.
pub fn export_library(path: &Path) -> Result<Value, String> {
    let db = Db::open(path, 1)?;db.exec("BEGIN")?;
    let mut meta = db.prepare("SELECT value FROM metadata WHERE key=?")?;
    verify_catalog(&db)?;
    let data = meta.run(&["library_metadata"], 1)?;
    let raw = data
        .first()
        .and_then(|r| r.first())
        .ok_or("Missing library metadata")?;
    let mut root: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let removed=removed_ids(&db)?;
    let mut tracks = serde_json::Map::new();
    for r in db
        .prepare("SELECT track_id,raw FROM tracks ORDER BY track_id")?
        .run(&[], 2)?
    {
        if removed.contains(&r[0]){continue}
        let record = serde_json::from_str(&r[1]).map_err(|e| e.to_string())?;
        tracks.insert(r[0].clone(), record);
    }
    let mut lists=Vec::new();
    for r in db.prepare("SELECT ordinal,raw FROM playlists ORDER BY ordinal")?.run(&[],2)?{
        let ord=r[0].parse::<usize>().map_err(|_|"Invalid imported ordinal")?;
        if let Some(p)=imported_overlay(&db,ord,None)?{
            if !p.deleted{lists.push(visible_playlist_raw(p.raw,&removed))}
        }else{lists.push(visible_playlist_raw(serde_json::from_str::<Value>(&r[1]).map_err(|e|e.to_string())?,&removed))}
    }
    let lib = library_id(&db)?;
    for (id, p) in active_local(&db)? {
        let items = local_members(&db,&p)?
            .iter()
            .map(|id| {
                id.parse::<u64>()
                    .map(|n| json!({"Track ID":n}))
                    .map_err(|_| "Invalid track ID in local overlay")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut record=json!({"Name":p.name,"Playlist Persistent ID":local_pid(&lib,id)});
        if !p.parent_id.is_empty(){record["Parent Persistent ID"]=json!(p.parent_id)}
        if p.folder{record["Folder"]=json!(true)}else{record["Playlist Items"]=json!(items)}
        if let Some(rules)=p.smart_rules{record["RockDock Smart Rules"]=json!(rules)}
        lists.push(record);
    }
    let root_map = root.as_object_mut().ok_or("Invalid library metadata")?;
    root_map.insert("Tracks".into(), Value::Object(tracks));
    root_map.insert("Playlists".into(), Value::Array(lists));
    db.exec("COMMIT")?;Ok(root)
}

/// Stable local preference key isolated by canonical catalog path and playlist
/// identity. No file/media content is opened or written.
pub fn playlist_view_key(path:&Path,ordinal:usize)->Result<String,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let lib=library_id(&db)?;
    let pid=if ordinal>=LOCAL_PLAYLIST_OFFSET{
        let id=ordinal-LOCAL_PLAYLIST_OFFSET;local_read(&db,id,None)?;local_pid(&lib,id)
    }else{text(&imported_baseline(&db,ordinal)?.raw,"Playlist Persistent ID")};
    Ok(raw_sha(&json!({"catalog":path.to_string_lossy(),"library":lib,"playlist":pid,"ordinal":ordinal})))
}
/// Unfiltered playlist totals, including repeated occurrences and missing
/// entries. Cover candidates represent distinct album/artist groups in
/// original playlist order; actual images are resolved lazily by the UI.
pub fn playlist_summary(path:&Path,ordinal:usize)->Result<Value,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let (items,revision)=if ordinal>=LOCAL_PLAYLIST_OFFSET{
        let p=local_read(&db,ordinal-LOCAL_PLAYLIST_OFFSET,None)?;
        if p.deleted||p.folder{return Err("Deleted playlist or folder".into())}
        (local_members(&db,&p)?,p.revision)
    }else{
        let p=imported_effective(&db,ordinal)?;
        if p.deleted||p.raw["Folder"]==true{return Err("Deleted playlist or folder".into())}
        (visible_imported_ids(&db,&p.raw)?,p.revision)
    };
    if items.len()>200000{return Err("Playlist summary limit exceeded (200,000 occurrences)".into())}
    let json_items=serde_json::to_string(&items).map_err(|e|e.to_string())?;
    let valid_duration=r#"typeof(json_extract(t.raw,'$."Total Time"'))='integer' AND json_extract(t.raw,'$."Total Time"')>=0 AND json_extract(t.raw,'$."Total Time"')<=2678400000 AND COALESCE(json_extract(t.raw,'$."RockDock Metadata Duration Verified"'),1)!=0"#;
    let sql=format!("SELECT COUNT(t.track_id),COALESCE(SUM(CASE WHEN {valid_duration} THEN json_extract(t.raw,'$.\"Total Time\"') ELSE 0 END),0),COALESCE(SUM(CASE WHEN {valid_duration} THEN 1 ELSE 0 END),0) FROM json_each(?) j LEFT JOIN tracks t ON t.track_id=j.value");
    let rows=db.prepare(&sql)?.run(&[&json_items],3)?;
    let r=rows.first().ok_or("Playlist summary unavailable")?;
    let resolved=r[0].parse::<usize>().map_err(|_|"Invalid resolved count")?;
    let ms=r[1].parse::<u64>().map_err(|_|"Invalid total duration")?;
    let timed=r[2].parse::<usize>().map_err(|_|"Invalid timed count")?;
    let covers=db.prepare(&format!("WITH ordered AS (SELECT t.track_id,{ALBUM_ARTIST_SQL} AS artist,t.album,CAST(j.key AS INTEGER) AS position FROM json_each(?) j JOIN tracks t ON t.track_id=j.value), grp AS (SELECT MIN(position) first_position FROM ordered GROUP BY artist,album,CASE WHEN artist='' AND album='' THEN track_id ELSE '' END ORDER BY first_position LIMIT 4) SELECT o.track_id FROM grp JOIN ordered o ON o.position=grp.first_position ORDER BY grp.first_position"))?.run(&[&json_items],1)?.into_iter().map(|r|r[0].clone()).collect::<Vec<_>>();
    db.exec("COMMIT")?;
    Ok(json!({"member_count":items.len(),"resolved_count":resolved,"missing_count":items.len()-resolved,"known_duration_ms":ms,"unknown_duration_count":items.len()-timed,"cover_ids":covers,"revision":revision}))
}

/// Standalone XML playlist transfer. Preserve the exact effective playlist
/// record and referenced track identities; fail before writing if a track is
/// unresolved. No media read or copied. A local smart list exports a snapshot,
/// not native Apple rule bytes.
pub fn export_playlist(path:&Path,ordinal:usize)->Result<Value,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let record=if ordinal>=LOCAL_PLAYLIST_OFFSET{
        let id=ordinal-LOCAL_PLAYLIST_OFFSET;let p=local_read(&db,id,None)?;
        if p.deleted||p.folder{return Err("Deleted playlist or folder cannot be exported".into())}
        let items=local_members(&db,&p)?.iter().map(|id|id.parse::<u64>().map(|n|json!({"Track ID":n})).map_err(|_|"Invalid playlist track ID")).collect::<Result<Vec<_>,_>>()?;
        let mut raw=json!({"Name":p.name,"Playlist Persistent ID":local_pid(&library_id(&db)?,id),"Playlist ID":ordinal,"All Items":true,"Playlist Items":items});
        if !p.parent_id.is_empty(){raw["Parent Persistent ID"]=json!(p.parent_id)}
        if let Some(rules)=p.smart_rules{raw["RockDock Smart Rules"]=json!(rules)}
        raw
    }else{
        let p=imported_effective(&db,ordinal)?;
        if p.deleted||p.raw["Folder"]==true||imported_is_system(&p.raw){return Err("Not an exportable ordinary playlist".into())}
        visible_playlist_raw(p.raw,&removed_ids(&db)?)
    };
    // Unique track records are fetched in one indexed query. Duplicate
    // occurrences stay in the unmodified playlist record. Use a set for
    // explicit unresolved-identity accounting, not title/path heuristics.
    let ids=imported_track_ids(&record)?.into_iter().collect::<std::collections::BTreeSet<_>>();
    let args=serde_json::to_string(&ids).map_err(|e|e.to_string())?;
    let mut tracks=serde_json::Map::new();
    for row in db.prepare("SELECT track_id,raw FROM tracks WHERE track_id IN (SELECT value FROM json_each(?))")?.run(&[&args],2)?{
        let raw=serde_json::from_str(&row[1]).map_err(|e|e.to_string())?;
        tracks.insert(row[0].clone(),raw);
    }
    let missing=ids.len().checked_sub(tracks.len()).ok_or("Invalid exported track count")?;
    if missing>0{return Err(format!("Playlist export blocked: {missing} unresolved distinct track reference(s); source intact"))}
    let root_rows=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'")?.run(&[],1)?;
    let mut root:Value=serde_json::from_str(root_rows.first().and_then(|r|r.first()).ok_or("Missing library metadata")?).map_err(|e|e.to_string())?;
    let object=root.as_object_mut().ok_or("Invalid library metadata")?;
    object.entry("Major Version").or_insert(json!(1));object.entry("Minor Version").or_insert(json!(1));
    object.insert("Tracks".into(),Value::Object(tracks));object.insert("Playlists".into(),json!([record]));
    db.exec("COMMIT")?;Ok(root)
}

/// Transfer an ordinary standalone XML playlist into an existing catalog.
/// Only a matching library namespace, unique persistent IDs and strict
/// metadata agreement qualify; never guess from title, numeric ID or path.
fn xml_identity(s:&str)->Option<String>{
    (s.len()==16&&s.bytes().all(|b|b.is_ascii_hexdigit())&&s!="0000000000000000").then(||s.to_ascii_uppercase())
}
fn xml_import_table(db:&Db)->Result<bool,String>{
    Ok(!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='xml_playlist_imports'")?.run(&[],1)?.is_empty())
}
fn xml_import_review(db:&Db,source:&Value)->Result<Value,String>{
    verify_catalog(db)?;
    let list=source["Playlists"].as_array().filter(|v|v.len()==1).and_then(|v|v.first()).ok_or("Select a standalone XML containing exactly one playlist")?;
    if imported_protected(list){return Err("Only ordinary visible playlists qualify; smart/system/folder rules cannot be translated".into())}
    let name=valid_name(&text(list,"Name"))?;
    let source_library=xml_identity(&text(source,"Library Persistent ID")).ok_or("Source library persistent ID absent or invalid")?;
    let host_library=library_id(db)?;
    let source_pid=xml_identity(&text(list,"Playlist Persistent ID")).ok_or("Source playlist persistent ID absent or invalid")?;
    let tracks=source["Tracks"].as_object().ok_or("Missing source tracks")?;
    let members=imported_items(list)?;
    if members.is_empty()||members.len()>200000{return Err("Select a playlist with 1–200,000 occurrences".into())}
    let source_by_id=tracks.values().map(|t|(number(t,"Track ID"),t)).collect::<std::collections::HashMap<_,_>>();
    let mut source_pids=std::collections::HashMap::<String,usize>::new();
    for t in tracks.values(){if let Some(pid)=xml_identity(&text(t,"Persistent ID")){*source_pids.entry(pid).or_default()+=1}}
    let needed=members.iter().filter_map(|m|source_by_id.get(&number(m,"Track ID")).and_then(|t|xml_identity(&text(t,"Persistent ID")))).collect::<std::collections::BTreeSet<_>>();
    let encoded=serde_json::to_string(&needed).map_err(|e|e.to_string())?;
    let mut candidates=std::collections::HashMap::<String,Vec<(String,Value)>>::new();let removed=removed_ids(db)?;
    for r in db.prepare("SELECT track_id,persistent_id,raw FROM tracks WHERE upper(persistent_id) IN (SELECT value FROM json_each(?))")?.run(&[&encoded],3)?{
        candidates.entry(r[1].to_ascii_uppercase()).or_default().push((r[0].clone(),serde_json::from_str(&r[2]).map_err(|e|e.to_string())?));
    }
    let root_rows=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'")?.run(&[],1)?;
    let host_raw:Value=serde_json::from_str(root_rows.first().and_then(|r|r.first()).ok_or("Missing host metadata")?).map_err(|e|e.to_string())?;
    let namespace_ok=xml_identity(&host_library).as_deref()==Some(source_library.as_str())&&host_raw["RockDock ITL Metadata Fidelity Verified"]!=false;
    let mut rows=Vec::new();let mut mapping=Vec::new();let mut unresolved=0usize;
    for (position,member) in members.iter().enumerate(){
        let id=number(member,"Track ID");
        let mut row=json!({"position":position,"source_track_id":id});
        let result=(||->Result<(String,String),&'static str>{
            let track=source_by_id.get(&id).ok_or("source_track_absent")?;
            row["title"]=track["Name"].clone();row["artist"]=track["Artist"].clone();row["album"]=track["Album"].clone();
            let pid=xml_identity(&text(track,"Persistent ID")).ok_or("source_pid_absent")?;
            row["track_pid"]=json!(pid);
            if source_pids.get(&pid)!=Some(&1){return Err("ambiguous_source_pid")}
            if !namespace_ok{return Err("unverified_library_namespace")}
            let matched=candidates.get(&pid).ok_or("host_pid_absent")?;
            let [(host_id,host)]=matched.as_slice()else{return Err("ambiguous_host_pid")};
            if removed.contains(host_id){return Err("host_track_removed") }
            row["host_track_id"]=json!(host_id);row["host_title"]=host["Name"].clone();row["host_artist"]=host["Artist"].clone();
            let duration=track["Total Time"].as_u64().zip(host["Total Time"].as_u64()).is_some_and(|(a,b)|a>0&&a.abs_diff(b)<=2);
            let title=!text(track,"Name").is_empty()&&text(track,"Name")==text(host,"Name");
            let artist=text(track,"Artist")==text(host,"Artist");
            let album=text(track,"Album")==text(host,"Album");
            let numbered=["Disc Number","Track Number"].iter().all(|k| track.get(*k).is_none()||host.get(*k).is_none()||track[*k]==host[*k]);
            if !title||!artist||!album||!duration||!numbered||host["RockDock Metadata Duration Verified"]==false{return Err("metadata_mismatch")}
            Ok((host_id.clone(),raw_sha(host)))
        })();
        match result{
            Ok((host_id,sha))=>{row["status"]=json!("exact_pid_and_metadata");mapping.push(json!([host_id,sha]));}
            Err(reason)=>{row["status"]=json!(reason);unresolved+=1;}
        }
        rows.push(row);
    }
    // Semantic replay key ignores export timestamp and volatile track stats,
    // but preserves source playlist record and ordered persistent identity.
    let replay=raw_sha(&json!({"library":source_library,"playlist":list,"members":members.iter().map(|m|source_by_id.get(&number(m,"Track ID")).map(|t|text(t,"Persistent ID"))).collect::<Vec<_>>() }));
    let mut replay_ordinal=None;
    if xml_import_table(db)?{
        let found=db.prepare("SELECT ordinal FROM xml_playlist_imports WHERE replay_key=?")?.run(&[&replay],1)?;
        if let Some(r)=found.first(){replay_ordinal=Some(r[0].parse::<usize>().map_err(|_|"Invalid prior import")?)}
    }
    let mut duplicate_names=0;
    for r in db.prepare("SELECT ordinal FROM playlists")?.run(&[],1)?{
        let ord=r[0].parse::<usize>().map_err(|_|"Invalid playlist ordinal")?;
        let p=imported_effective(db,ord)?;
        if !p.deleted&&!imported_protected(&p.raw)&&text(&p.raw,"Name").to_lowercase()==name.to_lowercase()&&Some(ord)!=replay_ordinal{duplicate_names+=1}
    }
    for (_,p) in active_local(db)?{if !p.folder&&p.name.to_lowercase()==name.to_lowercase(){duplicate_names+=1}}
    let mut report=json!({"format":"rockdock-standalone-xml-preview-v1","source_library_pid":source_library,"host_library_pid":host_library,"source_playlist_pid":source_pid,"name":name,"namespace_verified":namespace_ok,"member_count":members.len(),"unresolved":unresolved,"matching":members.len()-unresolved,"duplicate_names":duplicate_names,"replay_ordinal":replay_ordinal,"replay_key":replay,"eligible":unresolved==0&&namespace_ok,"rows":rows,"mapping":mapping,"local_only":true});
    report["review_token"]=json!(raw_sha(&report));Ok(report)
}
fn read_standalone_playlist(source:&Path)->Result<Value,String>{
    use std::os::unix::fs::MetadataExt;
    let before=fs::symlink_metadata(source).map_err(|e|e.to_string())?;
    if !before.is_file()||before.file_type().is_symlink()||before.len()>256*1024*1024{return Err("Choose a regular local XML file up to 256 MiB".into())}
    let result=crate::import_xml(source)?;
    let after=fs::symlink_metadata(source).map_err(|e|e.to_string())?;
    let stamp=|m:&fs::Metadata|(m.dev(),m.ino(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec());
    if stamp(&before)!=stamp(&after){return Err("Source XML changed during review; choose a stable copy".into())}
    Ok(result)
}
pub fn preview_playlist_import(path:&Path,source:&Path)->Result<Value,String>{
    let source=read_standalone_playlist(source)?;
    let db=Db::open(path,1)?;db.exec("BEGIN")?;let result=xml_import_review(&db,&source)?;db.exec("COMMIT")?;Ok(result)
}
/// Re-evaluate inside the write transaction. New local copy is recorded as
/// an immutable imported baseline so existing reversible occurrence edits
/// retain all original per-occurrence fields. Original source remains
/// recorded in provenance; track records and original playlists unchanged.
pub fn apply_playlist_import(path:&Path,source:&Path,token:&str,allow_same_name:bool)->Result<usize,String>{
    let source=read_standalone_playlist(source)?;
    let db=Db::open(path,2)?;db.exec("BEGIN IMMEDIATE")?;
    let review=xml_import_review(&db,&source)?;
    if review["eligible"]!=true{return Err("Unresolved or conflicting source identity; import blocked".into())}
    if let Some(ord)=review["replay_ordinal"].as_u64(){
        let ord=usize::try_from(ord).map_err(|_|"Invalid prior import")?;
        if imported_effective(&db,ord)?.deleted{return Err("This import was removed; undo removal instead of duplicating".into())}
        db.exec("COMMIT")?;return Ok(ord)
    }
    if review["review_token"].as_str()!=Some(token){return Err("Preview changed; review again".into())}
    if review["duplicate_names"].as_u64().unwrap_or(0)>0&&!allow_same_name{return Err("A playlist of this name exists; explicitly permit a separate copy".into())}
    let ord=db.prepare("SELECT COALESCE(MAX(ordinal),-1)+1 FROM playlists")?.run(&[],1)?.first().and_then(|r|r.first()).and_then(|s|s.parse::<usize>().ok()).filter(|o|*o<LOCAL_PLAYLIST_OFFSET).ok_or("Playlist ordinal limit exceeded")?;
    let lib=library_id(&db)?;let replay=review["replay_key"].as_str().ok_or("Missing replay key")?;
    let pid=raw_sha(&json!({"namespace":"rockdock-xml-copy","library":lib,"replay":replay}))[..16].to_ascii_uppercase();
    if !db.prepare("SELECT ordinal FROM playlists WHERE upper(persistent_id)=?")?.run(&[&pid],1)?.is_empty(){return Err("Generated local persistent ID collision".into())}
    if local_table(&db)?{
        for r in db.prepare("SELECT DISTINCT id FROM local_playlist_versions")?.run(&[],1)?{
            if local_pid(&lib,r[0].parse().map_err(|_|"Invalid historic local playlist ID")?)==pid{return Err("Generated local persistent ID collision".into())}
        }
    }
    let original=&source["Playlists"][0];let mut record=original.clone();
    let obj=record.as_object_mut().ok_or("Invalid playlist record")?;
    obj.remove("Parent Persistent ID");obj.remove("Playlist ID");obj.insert("Playlist Persistent ID".into(),json!(pid));
    let items=obj.get_mut("Playlist Items").and_then(Value::as_array_mut).ok_or("Invalid playlist items")?;
    let mapping=review["mapping"].as_array().ok_or("Missing reviewed mapping")?;
    if items.len()!=mapping.len(){return Err("Incomplete mapping".into())}
    for (item,map) in items.iter_mut().zip(mapping){
        let id=map[0].as_str().ok_or("Invalid mapped track")?.parse::<u64>().map_err(|_|"Invalid mapped track ID")?;
        item["Track ID"]=json!(id);
    }
    let new_items=items.clone();
    db.prepare("INSERT INTO playlists VALUES(?,?,?,?,?)")?.run(&[&ord.to_string(),&pid,"",&text(&record,"Name"),&record.to_string()],0)?;
    let mut stmt=db.prepare("INSERT INTO playlist_items VALUES(?,?,?,?)")?;
    for (pos,item) in new_items.iter().enumerate(){stmt.run(&[&ord.to_string(),&pos.to_string(),&number(item,"Track ID"),&item.to_string()],0)?;}
    db.exec("CREATE TABLE IF NOT EXISTS xml_playlist_imports(replay_key TEXT PRIMARY KEY,ordinal INTEGER NOT NULL UNIQUE,source_json TEXT NOT NULL)")?;
    db.prepare("INSERT INTO xml_playlist_imports VALUES(?,?,?)")?.run(&[replay,&ord.to_string(),&source.to_string()],0)?;
    db.exec("COMMIT")?;Ok(ord)
}

fn display_row(row: &[String], ordered: bool) -> Value {
    let raw: Value = serde_json::from_str(&row[5]).unwrap_or_default();
    let mut value = json!({"track_id":row[0],"persistent_id":row[1],"title":row[2],"artist":row[3],"album":row[4],
        "duration_ms":raw.get("Total Time"),"genre":raw.get("Genre"),"year":raw.get("Year"),
        "rating":raw.get("Rating"),"play_count":raw.get("Play Count"),"track_number":raw.get("Track Number"),
        "track":raw.get("Track Number"),"disc":raw.get("Disc Number"),"album_artist":raw.get("Album Artist"),"composer":raw.get("Composer"),
        "grouping":raw.get("Grouping"),"comments":raw.get("Comments"),"bpm":raw.get("BPM"),
        "date_added":raw.get("Date Added").and_then(|v|v.get("value").or(Some(v))),
        "last_played":raw.get("Play Date UTC").and_then(|v|v.get("value").or(Some(v))),
        "kind":raw.get("Kind"),"size":raw.get("Size"),"bit_rate":raw.get("Bit Rate"),"sample_rate":raw.get("Sample Rate")});
    let (category,evidence)=crate::media_categories::category(&raw);
    value["media_category"]=json!(category);value["media_category_evidence"]=json!(evidence);
    value["media_protected"]=json!(crate::media_categories::protected(&raw));
    value["show"]=json!(raw.get("Series").or_else(||raw.get("Show")));value["episode_id"]=json!(raw.get("Episode").or_else(||raw.get("Episode ID")));
    value["season"]=json!(raw.get("Season"));value["episode_number"]=json!(raw.get("Episode Order").or_else(||raw.get("Episode Number")));
    value["description"]=json!(raw.get("Description"));
    value["video_width"]=json!(raw.get("Video Width"));value["video_height"]=json!(raw.get("Video Height"));
    if ordered {
        value["position"] = json!(row[6]);
    }
    value
}

/// Resolve an explicitly selected track to a local regular file URI. No
/// media URLs, remote hosts, network requests or Windows-path guessing.
pub fn media_uri(path: &Path, track_id: &str) -> Result<String, String> {
    let db = Db::open(path, 1)?;verify_catalog(&db)?;
    let rows = db
        .prepare(&format!("SELECT raw FROM tracks t WHERE track_id=? AND {}",active_clause(&db,"t.track_id")?))?
        .run(&[track_id], 1)?;
    let raw = rows
        .first()
        .and_then(|r| r.first())
        .ok_or("Track not found")?;
    let meta: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    media_uri_from_record(&meta)
}
fn media_uri_from_record(meta:&Value)->Result<String,String>{
    let uri = meta
        .get("Location")
        .and_then(Value::as_str)
        .ok_or("No local media path")?;
    let local = decode_local_file_uri(uri)?;
    if !local.is_file() {
        return Err("Local media file unavailable".into());
    }
    // Qt/FFmpeg backends treat file://localhost differently on some
    // systems. Canonicalize the URI's local authority to empty, retaining
    // the encoded absolute Linux path.
    Ok(uri.replacen("file://localhost/", "file:///", 1))
}
/// Playback and external book viewing operate only on selected local regular
/// references. Protected indications are refused rather than circumvented.
fn access_media_record(path:&Path,track_id:&str)->Result<Value,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let rows=db.prepare(&format!("SELECT raw FROM tracks t WHERE track_id=? AND {}",active_clause(&db,"t.track_id")?))?.run(&[track_id],1)?;
    let raw:Value=serde_json::from_str(rows.first().and_then(|r|r.first()).ok_or("Track not found")?).map_err(|e|e.to_string())?;
    if crate::media_categories::protected(&raw){return Err("Protected media: playback and opening not supported".into())}
    Ok(raw)
}
pub fn playable_media_uri(path:&Path,track_id:&str)->Result<String,String>{
    let raw=access_media_record(path,track_id)?;
    if crate::media_categories::category(&raw).0=="books"{return Err("Use Open Book for a selected local document".into())}
    media_uri_from_record(&raw)
}
pub fn readable_book_uri(path:&Path,track_id:&str)->Result<String,String>{
    let raw=access_media_record(path,track_id)?;
    if crate::media_categories::category(&raw).0!="books"{return Err("Not a book reference".into())}
    let uri=media_uri_from_record(&raw)?;
    let local=decode_local_file_uri(&uri)?;
    let meta=fs::symlink_metadata(&local).map_err(|e|e.to_string())?;
    if !meta.file_type().is_file()||meta.file_type().is_symlink()||local.canonicalize().ok().as_deref()!=Some(&local){return Err("Local regular file path required; links are not followed".into())}
    if !local.extension().is_some_and(|e|e.eq_ignore_ascii_case("pdf")||e.eq_ignore_ascii_case("epub")){return Err("Only local PDF and EPUB documents can be opened".into())}
    crate::media_categories::validate_book_signature(&local)?;
    Ok(uri)
}
/// For the explicit "open containing folder" action, resolve exactly one
/// selected local regular reference. Do not launch an explorer here.
pub fn local_media_reveal_uris(path:&Path,track_id:&str)->Result<(String,String),String>{
    let uri=media_uri(path,track_id)?;
    let media=decode_local_file_uri(&uri)?;
    let meta=fs::symlink_metadata(&media).map_err(|e|e.to_string())?;
    if !meta.file_type().is_file()||meta.file_type().is_symlink()||media.canonicalize().ok().as_deref()!=Some(&media){return Err("Local regular file path required; links are not followed".into())}
    let parent=media.parent().ok_or("No local containing folder")?;
    Ok((crate::media_map::uri(&media),crate::media_map::uri(parent)))
}
pub fn local_media_directory_uri(path:&Path,track_id:&str)->Result<String,String>{
    local_media_reveal_uris(path,track_id).map(|(_,directory)|directory)
}
pub fn decode_local_file_uri(uri: &str) -> Result<std::path::PathBuf, String> {
    use std::os::unix::ffi::OsStringExt;
    let encoded = if let Some(s) = uri.strip_prefix("file://localhost") {
        s
    } else if let Some(s) = uri.strip_prefix("file://") {
        s
    } else {
        return Err("Only local file URIs are supported".into());
    };
    if !encoded.starts_with('/') || encoded.starts_with("//") || encoded.contains(['?', '#']) {
        return Err("Remote or invalid media path refused".into());
    }
    let mut decoded = Vec::new();
    let bytes = encoded.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).ok_or("Invalid percent encoding")?;
            let number = u8::from_str_radix(
                std::str::from_utf8(hex).map_err(|_| "Invalid percent encoding")?,
                16,
            )
            .map_err(|_| "Invalid percent encoding")?;
            if number == 0 {
                return Err("Invalid NUL in path".into());
            }
            decoded.push(number);
            i += 3;
        } else {
            if bytes[i] == 0 {
                return Err("Invalid NUL in path".into());
            }
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    if decoded.starts_with(b"//") {
        return Err("Remote path refused".into());
    }
    Ok(std::path::PathBuf::from(std::ffi::OsString::from_vec(
        decoded,
    )))
}

// Local playlist overlay: original imported playlists and tracks remain
// immutable. Each edit creates an append-only revision; deletion is soft.
pub const LOCAL_PLAYLIST_OFFSET: usize = 1_000_000_000;
#[derive(Debug, Clone)]
pub enum PlaylistEdit {
    Rename(String),
    Append(String),
    AppendMany(Vec<String>),
    Remove {
        position: usize,
        expected_track: String,
    },
    Move {
        from: usize,
        to: usize,
        expected_track: String,
    },
    RemoveMany{members:Vec<PlaylistOccurrence>,expected_revision:usize},
    MoveMany{members:Vec<PlaylistOccurrence>,direction:i8,expected_revision:usize},
    MoveInto(String),
    UpdateSmartRules(SmartRules),
    Delete,
    Undo,
}
#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]
pub struct PlaylistOccurrence {
    pub position:usize,
    pub expected_track:String,
}
fn validate_occurrences<T>(items:&[T],members:&[PlaylistOccurrence],id:impl Fn(&T)->String)->Result<std::collections::BTreeSet<usize>,String>{
    if members.is_empty()||members.len()>1000{return Err("Select 1–1000 playlist entries".into())}
    let mut positions=std::collections::BTreeSet::new();
    for member in members{
        if !positions.insert(member.position)||items.get(member.position).map(&id).as_deref()!=Some(member.expected_track.as_str()){
            return Err("Playlist occurrence changed or duplicated; reload before editing".into())
        }
    }
    Ok(positions)
}
fn remove_occurrences<T>(items:&mut Vec<T>,members:&[PlaylistOccurrence],id:impl Fn(&T)->String)->Result<(),String>{
    let positions=validate_occurrences(items,members,id)?;
    for p in positions.into_iter().rev(){items.remove(p);}
    Ok(())
}
fn move_occurrences<T>(items:&mut [T],members:&[PlaylistOccurrence],direction:i8,id:impl Fn(&T)->String)->Result<(),String>{
    let mut positions=validate_occurrences(items,members,id)?;
    let mut moved=false;
    match direction{
        -1=>for i in 1..items.len(){
            if positions.contains(&i)&&!positions.contains(&(i-1)){
                items.swap(i,i-1);positions.remove(&i);positions.insert(i-1);moved=true;
            }
        },
        1=>for i in (0..items.len().saturating_sub(1)).rev(){
            if positions.contains(&i)&&!positions.contains(&(i+1)){
                items.swap(i,i+1);positions.remove(&i);positions.insert(i+1);moved=true;
            }
        },
        _=>return Err("Invalid group move direction".into()),
    }
    if moved{Ok(())}else{Err("Selected entries cannot move further".into())}
}
/// Reorder only visible positions, preserving each hidden raw occurrence.
fn move_visible_occurrences<T:Clone>(items:&mut [T],members:&[PlaylistOccurrence],direction:i8,id:impl Fn(&T)->String,hidden:&std::collections::HashSet<String>)->Result<(),String>{
    if hidden.is_empty(){return move_occurrences(items,members,direction,id)}
    validate_occurrences(items,members,&id)?;
    let slots=items.iter().enumerate().filter_map(|(i,v)|(!hidden.contains(&id(v))).then_some(i)).collect::<Vec<_>>();
    let mut visible=slots.iter().map(|i|items[*i].clone()).collect::<Vec<_>>();
    let translated=members.iter().map(|m|Ok(PlaylistOccurrence{position:slots.binary_search(&m.position).map_err(|_|"Track removed; reload playlist")?,expected_track:m.expected_track.clone()})).collect::<Result<Vec<_>,String>>()?;
    move_occurrences(&mut visible,&translated,direction,id)?;
    for (i,v) in slots.into_iter().zip(visible){items[i]=v}Ok(())
}
/// Local RockDock rules, deliberately distinct from opaque Apple smart criteria.
#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SmartRules {
    pub match_all:bool,
    pub rules:Vec<SmartRule>,
}
#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SmartRule {
    pub field:String,
    pub operator:String,
    pub value:Value,
}
impl SmartRules {
    fn query(&self)->Result<(String,Vec<String>),String>{
        if self.rules.is_empty()||self.rules.len()>20{return Err("Use 1–20 smart playlist rules".into())}
        let mut terms=Vec::new();let mut args=Vec::new();
        for r in &self.rules{
            let (expr,numeric,max)=match r.field.as_str(){
                "title"=>("t.title".into(),false,0),
                "artist"=>("t.artist".into(),false,0),
                "album"=>("t.album".into(),false,0),
                "genre"=>(raw_col("Genre"),false,0),
                "composer"=>(raw_col("Composer"),false,0),
                "year"=>("json_extract(t.raw,'$.\"Year\"')".into(),true,9999),
                "rating"=>("COALESCE(json_extract(t.raw,'$.\"Rating\"'),0)".into(),true,100),
                "plays"=>("COALESCE(json_extract(t.raw,'$.\"Play Count\"'),0)".into(),true,u32::MAX as u64),
                _=>return Err("Unsupported smart rule field".into()),
            };
            if numeric{
                let n=r.value.as_u64().filter(|n|*n<=max&&(*n>0||r.field!="year")).ok_or("Invalid numeric rule value")?;
                let op=match r.operator.as_str(){"equals"=>"=","at_least"=>">=","at_most"=>"<=",_=>return Err("Unsupported number operator".into())};
                terms.push(format!("(typeof({expr}) IN ('integer','real') AND ({expr}) {op} CAST(? AS INTEGER))"));args.push(n.to_string());
            }else{
                let value=r.value.as_str().filter(|v|!v.trim().is_empty()&&v.len()<=256&&!v.chars().any(char::is_control)).ok_or("Invalid text rule value")?;
                let term=match r.operator.as_str(){"contains"=>format!("instr(lower({expr}),lower(?))>0"),"equals"=>format!("lower({expr})=lower(?)"),_=>return Err("Unsupported text operator".into())};
                terms.push(format!("({term})"));args.push(value.into());
            }
        }
        Ok((terms.join(if self.match_all{" AND "}else{" OR "}),args))
    }
}
fn smart_members(db:&Db,rules:&SmartRules)->Result<Vec<String>,String>{
    let (where_clause,args)=rules.query()?;
    let args=args.iter().map(String::as_str).collect::<Vec<_>>();
    let rows=db.prepare(&format!("SELECT t.track_id FROM tracks t WHERE ({where_clause}) AND {} ORDER BY t.sort_artist,t.sort_album,CAST(json_extract(t.raw,'$.\"Disc Number\"') AS INTEGER),CAST(json_extract(t.raw,'$.\"Track Number\"') AS INTEGER),t.sort_title,t.track_id LIMIT 200001",active_clause(db,"t.track_id")?))?.run(&args,1)?;
    if rows.len()>200000{return Err("Smart playlist exceeds 200,000 tracks; narrow rules".into())}
    Ok(rows.into_iter().map(|r|r[0].clone()).collect())
}
fn local_members(db:&Db,p:&LocalPlaylist)->Result<Vec<String>,String>{
    if let Some(r)=&p.smart_rules{smart_members(db,r)}else{let removed=removed_ids(db)?;Ok(p.items.iter().filter(|id|!removed.contains(*id)).cloned().collect())}
}
#[derive(Clone)]
struct LocalPlaylist {
    name: String,
    items: Vec<String>,
    revision: usize,
    deleted: bool,
    parent_id:String,
    folder:bool,
    smart_rules:Option<SmartRules>,
}
fn verify_catalog(db: &Db) -> Result<(), String> {
    let v = db
        .prepare("SELECT value FROM metadata WHERE key='schema_version'")?
        .run(&[], 1)?;
    match v.first().and_then(|r|r.first()).map(String::as_str){
        Some("1") if !removal_table(db)?=>Ok(()),
        Some("2") if removal_table(db)?&&!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='track_removal_batches'")?.run(&[],1)?.is_empty()=>Ok(()),
        Some("2")=>Err("Catalog removal overlay missing; refuse to open incomplete catalog".into()),
        _=>Err("Unsupported RockDock catalog".into())
    }
}
// Imported playlist revisions preserve exact plist records and per-occurrence
// metadata, not merely a flattened list of track IDs. Originals remain immutable.
#[derive(Clone)]
struct ImportedRevision {
    revision:usize,
    raw:Value,
    deleted:bool,
}
fn imported_table(db:&Db)->Result<bool,String>{
    Ok(!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='imported_playlist_versions'")?.run(&[],1)?.is_empty())
}
fn imported_baseline(db:&Db,ordinal:usize)->Result<ImportedRevision,String>{
    let rows=db.prepare("SELECT raw FROM playlists WHERE ordinal=?")?.run(&[&ordinal.to_string()],1)?;
    let row=rows.first().ok_or("Imported playlist not found")?;
    Ok(ImportedRevision{revision:0,raw:serde_json::from_str(&row[0]).map_err(|e|e.to_string())?,deleted:false})
}
fn imported_overlay(db:&Db,ordinal:usize,revision:Option<usize>)->Result<Option<ImportedRevision>,String>{
    if !imported_table(db)?{return Ok(None)}
    let ord=ordinal.to_string();
    let rows=if let Some(rev)=revision{
        db.prepare("SELECT revision,raw,deleted FROM imported_playlist_versions WHERE ordinal=? AND revision=?")?.run(&[&ord,&rev.to_string()],3)?
    }else{
        db.prepare("SELECT revision,raw,deleted FROM imported_playlist_versions WHERE ordinal=? ORDER BY revision DESC LIMIT 1")?.run(&[&ord],3)?
    };
    rows.first().map(|r|Ok(ImportedRevision{revision:r[0].parse().map_err(|_|"Invalid imported revision")?,raw:serde_json::from_str(&r[1]).map_err(|e|e.to_string())?,deleted:r[2]=="1"})).transpose()
}
fn imported_effective(db:&Db,ordinal:usize)->Result<ImportedRevision,String>{
    if let Some(rev)=imported_overlay(db,ordinal,None)?{Ok(rev)}else{imported_baseline(db,ordinal)}
}
fn imported_is_system(raw:&Value)->bool{
    raw["Master"]==true||raw["Distinguished Kind"].as_u64().is_some_and(|n|n>0)||raw["RockDock ITL System Candidate"]==true
}
/// Presentation only: imported native criteria are still opaque data. No
/// interpretation, rule translation, or membership mutation is attempted.
fn imported_smart_kind(raw:&Value)->Option<&'static str>{
    if raw.get("Genius Track ID").is_some(){Some("genius")}
    else if raw.get("Smart Info").is_some()||raw.get("Smart Criteria").is_some()||raw["Smart Playlist"]==true{Some("apple_opaque")}
    else if raw.get("RockDock Smart Rules").is_some(){Some("local_snapshot")}
    else{None}
}
fn imported_is_smart(raw:&Value)->bool{imported_smart_kind(raw).is_some()}
/// Count exported user smart/Genius lists for a presentation warning only.
pub fn smart_xml_export_count(lib:&Value)->usize{
    lib["Playlists"].as_array().map(|rows|rows.iter().filter(|p|
        !imported_is_system(p)&&p["Folder"]!=true&&imported_is_smart(p)).count()).unwrap_or(0)
}
fn imported_protected(raw:&Value)->bool{
    imported_is_system(raw)||imported_is_smart(raw)||raw["Folder"]==true||raw["Visible"]==false
}
fn imported_editable(db:&Db,raw:&Value)->Result<bool,String>{
    let pid=text(raw,"Playlist Persistent ID");
    if imported_protected(raw)||pid.is_empty(){return Ok(false)}
    let rows=db.prepare("SELECT COUNT(*) FROM playlists WHERE lower(persistent_id)=lower(?)")?.run(&[&pid],1)?;
    Ok(rows.first().and_then(|r|r.first()).map(String::as_str)==Some("1"))
}
fn imported_items(raw:&Value)->Result<Vec<Value>,String>{
    match raw.get("Playlist Items"){
        None=>Ok(Vec::new()),
        Some(items)=>items.as_array().cloned().ok_or("Invalid imported playlist members".into())
    }
}
fn imported_track_ids(raw:&Value)->Result<Vec<String>,String>{
    Ok(imported_items(raw)?.iter().map(|item|number(item,"Track ID")).collect())
}
/// Read just the imported playlist projection for a native ITL operation;
/// don't reconstruct every track in a large disposable catalogue.
pub fn imported_playlist_snapshot(path:&Path,ordinal:usize)->Result<Value,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    if ordinal>=LOCAL_PLAYLIST_OFFSET{return Err("Not an imported playlist".into())}
    Ok(imported_baseline(&db,ordinal)?.raw)
}
pub fn playlist_editable(path:&Path,ordinal:usize)->Result<bool,String>{
    let db=Db::open(path,1)?;
    verify_catalog(&db)?;
    if ordinal>=LOCAL_PLAYLIST_OFFSET{
        let p=local_read(&db,ordinal-LOCAL_PLAYLIST_OFFSET,None)?;return Ok(!p.deleted&&!p.folder&&p.smart_rules.is_none())
    }
    let baseline=imported_baseline(&db,ordinal)?;
    Ok(imported_editable(&db,&baseline.raw)?&&!imported_overlay(&db,ordinal,None)?.is_some_and(|p|p.deleted))
}
/// Edit a normal imported playlist in the local catalog, or a new local playlist.
/// Existing identifiers/parent/extra fields and source records remain identical.
pub fn edit_playlist(path:&Path,ordinal:usize,edit:PlaylistEdit)->Result<(),String>{
    if ordinal>=LOCAL_PLAYLIST_OFFSET{return edit_local_playlist(path,ordinal,edit)}
    let db=Db::open(path,2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    let baseline=imported_baseline(&db,ordinal)?;
    if !imported_editable(&db,&baseline.raw)?{return Err("Imported playlist is protected or its identity is ambiguous".into())}
    let mut effective=imported_effective(&db,ordinal)?;
    let next=effective.revision.checked_add(1).ok_or("Revision limit exceeded")?;
    if effective.deleted&&!matches!(edit,PlaylistEdit::Undo){return Err("Playlist deleted; undo first".into())}
    if matches!(edit,PlaylistEdit::Undo){
        if effective.revision==0{return Err("No imported playlist revision to undo".into())}
        let previous_parent=text(&baseline.raw,"Parent Persistent ID");
        let prior_parent=text(&effective.raw,"Parent Persistent ID");
        effective=if effective.revision==1{baseline}else{imported_overlay(&db,ordinal,Some(effective.revision-1))?.ok_or("Missing earlier revision")?};
        let restored_parent=text(&effective.raw,"Parent Persistent ID");
        if !effective.deleted&&restored_parent!=previous_parent&&(restored_parent!=prior_parent||!restored_parent.is_empty()){
            validate_parent(&db,&restored_parent,&text(&effective.raw,"Playlist Persistent ID"))?;
        }
    }else{
        let mut items=imported_items(&effective.raw)?;
        let hidden=removed_ids(&db)?;
        match edit{
            PlaylistEdit::Rename(name)=>{effective.raw["Name"]=json!(valid_name(&name)?);}
            PlaylistEdit::Append(id)=>{
                if !track_exists(&db,&id)?{return Err("Unknown track".into())}
                items.push(json!({"Track ID":id.parse::<u64>().map_err(|_|"Invalid track ID")?}));
            }
            PlaylistEdit::AppendMany(ids)=>{
                if ids.is_empty()||ids.len()>1000{return Err("Select 1–1000 tracks".into())}
                for id in ids{
                    if !track_exists(&db,&id)?{return Err("Unknown track".into())}
                    items.push(json!({"Track ID":id.parse::<u64>().map_err(|_|"Invalid track ID")?}));
                }
            }
            PlaylistEdit::Remove{position,expected_track}=>{
                if hidden.contains(&expected_track)||items.get(position).map(|v|number(v,"Track ID"))!=Some(expected_track){return Err("Playlist changed; reload before removing".into())}
                items.remove(position);
            }
            PlaylistEdit::Move{from,to,expected_track}=>{
                if hidden.contains(&expected_track)||items.iter().any(|v|hidden.contains(&number(v,"Track ID")))||items.get(from).map(|v|number(v,"Track ID"))!=Some(expected_track)||to>=items.len(){return Err("Playlist changed or invalid destination".into())}
                let item=items.remove(from);items.insert(to,item);
            }
            PlaylistEdit::RemoveMany{members,expected_revision}=>{
                if effective.revision!=expected_revision{return Err("Playlist revision changed; reload selection".into())}
                if members.iter().any(|m|hidden.contains(&m.expected_track)){return Err("Track removed; reload playlist".into())}
                remove_occurrences(&mut items,&members,|v|number(v,"Track ID"))?;
            },
            PlaylistEdit::MoveMany{members,direction,expected_revision}=>{
                if effective.revision!=expected_revision{return Err("Playlist revision changed; reload selection".into())}
                move_visible_occurrences(&mut items,&members,direction,|v|number(v,"Track ID"),&hidden)?;
            },
            PlaylistEdit::MoveInto(parent)=>{
                let checked=validate_parent(&db,&parent,&text(&effective.raw,"Playlist Persistent ID"))?;
                if checked.is_empty(){effective.raw.as_object_mut().ok_or("Invalid playlist raw")?.remove("Parent Persistent ID");}
                else{effective.raw["Parent Persistent ID"]=json!(checked);}
            },
            PlaylistEdit::UpdateSmartRules(_)=>return Err("Imported smart rule format is not editable".into()),
            PlaylistEdit::Delete=>effective.deleted=true,
            PlaylistEdit::Undo=>unreachable!(),
        }
        // Retain absence of Playlist Items on rename/delete of an empty playlist.
        if effective.raw.get("Playlist Items").is_some()||!items.is_empty(){effective.raw["Playlist Items"]=Value::Array(items);}
    }
    db.exec("CREATE TABLE IF NOT EXISTS imported_playlist_versions(ordinal INTEGER NOT NULL,revision INTEGER NOT NULL,raw TEXT NOT NULL,deleted INTEGER NOT NULL,PRIMARY KEY(ordinal,revision))")?;
    db.prepare("INSERT INTO imported_playlist_versions(ordinal,revision,raw,deleted) VALUES(?,?,?,?)")?.run(&[&ordinal.to_string(),&next.to_string(),&effective.raw.to_string(),if effective.deleted{"1"}else{"0"}],0)?;
    db.exec("COMMIT")?;
    Ok(())
}
fn local_table(db: &Db) -> Result<bool, String> {
    Ok(!db
        .prepare(
            "SELECT name FROM sqlite_master WHERE type='table' AND name='local_playlist_versions'",
        )?
        .run(&[], 1)?
        .is_empty())
}
fn local_columns(db:&Db)->Result<(bool,bool,bool),String>{
    let rows=db.prepare("PRAGMA table_info(local_playlist_versions)")?.run(&[],6)?;
    Ok((rows.iter().any(|r|r[1]=="parent_id"),rows.iter().any(|r|r[1]=="folder"),rows.iter().any(|r|r[1]=="smart_rules")))
}
fn ensure_local(db:&Db)->Result<(),String>{
    db.exec("CREATE TABLE IF NOT EXISTS local_playlist_versions(id INTEGER NOT NULL,revision INTEGER NOT NULL,name TEXT NOT NULL,deleted INTEGER NOT NULL,items TEXT NOT NULL,parent_id TEXT NOT NULL DEFAULT '',folder INTEGER NOT NULL DEFAULT 0,smart_rules TEXT NOT NULL DEFAULT '',PRIMARY KEY(id,revision))")?;
    let (parent,folder,smart)=local_columns(db)?;
    if !parent{db.exec("ALTER TABLE local_playlist_versions ADD COLUMN parent_id TEXT NOT NULL DEFAULT ''")?}
    if !folder{db.exec("ALTER TABLE local_playlist_versions ADD COLUMN folder INTEGER NOT NULL DEFAULT 0")?}
    if !smart{db.exec("ALTER TABLE local_playlist_versions ADD COLUMN smart_rules TEXT NOT NULL DEFAULT ''")?}
    Ok(())
}
fn local_extra_columns(db:&Db,prefix:&str)->Result<String,String>{
    let (parent,folder,smart)=local_columns(db)?;
    Ok(format!("{},{},{}",if parent{format!("{prefix}parent_id")}else{"''".into()},if folder{format!("{prefix}folder")}else{"0".into()},if smart{format!("{prefix}smart_rules")}else{"''".into()}))
}
fn valid_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty()||name.len()>512||name.chars().any(char::is_control) {
        return Err("Playlist name must have 1–512 bytes".into());
    }
    Ok(name.into())
}
fn track_exists(db: &Db, track: &str) -> Result<bool, String> {
    Ok(!db
        .prepare(&format!("SELECT track_id FROM tracks t WHERE track_id=? AND {}",active_clause(db,"t.track_id")?))?
        .run(&[track], 1)?
        .is_empty())
}
fn local_from_row(row:&[String])->Result<LocalPlaylist,String>{
    let p=LocalPlaylist{revision:row[0].parse().map_err(|_|"Invalid revision")?,name:row[1].clone(),deleted:row[2]=="1",
        items:serde_json::from_str(&row[3]).map_err(|e|e.to_string())?,parent_id:row[4].clone(),folder:row[5]=="1",smart_rules:if row[6].is_empty(){None}else{Some(serde_json::from_str(&row[6]).map_err(|e|e.to_string())?)}};
    if let Some(r)=&p.smart_rules{r.query()?;if p.folder||!p.items.is_empty(){return Err("Invalid smart playlist state".into())}}
    if p.folder&&!p.items.is_empty(){return Err("Folder contains invalid track members".into())}
    Ok(p)
}
fn local_read(db:&Db,id:usize,revision:Option<usize>)->Result<LocalPlaylist,String>{
    let id=id.to_string();let extra=local_extra_columns(db,"")?;
    let row=if let Some(rev)=revision{
        db.prepare(&format!("SELECT revision,name,deleted,items,{extra} FROM local_playlist_versions WHERE id=? AND revision=?"))?.run(&[&id,&rev.to_string()],7)?
    }else{
        db.prepare(&format!("SELECT revision,name,deleted,items,{extra} FROM local_playlist_versions WHERE id=? ORDER BY revision DESC LIMIT 1"))?.run(&[&id],7)?
    };
    local_from_row(row.first().ok_or("Local playlist not found")?)
}
fn local_write(db:&Db,id:usize,p:&LocalPlaylist)->Result<(),String>{
    let items=serde_json::to_string(&p.items).map_err(|e|e.to_string())?;
    let smart=p.smart_rules.as_ref().map(serde_json::to_string).transpose().map_err(|e|e.to_string())?.unwrap_or_default();
    db.prepare("INSERT INTO local_playlist_versions(id,revision,name,deleted,items,parent_id,folder,smart_rules) VALUES(?,?,?,?,?,?,?,?)")?
        .run(&[&id.to_string(),&p.revision.to_string(),&p.name,if p.deleted{"1"}else{"0"},&items,&p.parent_id,if p.folder{"1"}else{"0"},&smart],0)?;
    Ok(())
}
fn library_id(db: &Db) -> Result<String, String> {
    Ok(db
        .prepare("SELECT value FROM metadata WHERE key='library_persistent_id'")?
        .run(&[], 1)?
        .first()
        .and_then(|r| r.first())
        .cloned()
        .unwrap_or_default())
}
fn local_pid(library: &str, id: usize) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:X}",
        Sha256::digest(format!("rockdock-local-playlist:{library}:{id}"))
    )[..16]
        .into()
}
#[derive(Clone)]
struct HierarchyEntry{pid:String,parent:String,folder:bool,targetable:bool}
fn hierarchy(db:&Db)->Result<Vec<HierarchyEntry>,String>{
    let mut entries=Vec::new();
    for r in db.prepare("SELECT ordinal FROM playlists")?.run(&[],1)?{
        let n=r[0].parse::<usize>().map_err(|_|"Invalid imported ordinal")?;
        let p=imported_effective(db,n)?;if p.deleted{continue}
        let folder=p.raw["Folder"]==true;
        entries.push(HierarchyEntry{pid:text(&p.raw,"Playlist Persistent ID"),parent:text(&p.raw,"Parent Persistent ID"),folder,
            targetable:folder&&!imported_is_system(&p.raw)&&!imported_is_smart(&p.raw)&&p.raw["Visible"]!=false});
    }
    let lib=library_id(db)?;
    for (id,p) in active_local(db)?{
        entries.push(HierarchyEntry{pid:local_pid(&lib,id),parent:p.parent_id,folder:p.folder,targetable:p.folder});
    }
    Ok(entries)
}
fn validate_parent(db:&Db,parent:&str,own_pid:&str)->Result<String,String>{
    if parent.is_empty(){return Ok(String::new())}
    if parent.len()>512{return Err("Invalid folder identity".into())}
    let graph=hierarchy(db)?;let mut current=parent.to_owned();let mut canonical=String::new();let mut seen=std::collections::BTreeSet::new();
    for _ in 0..128{
        if current.is_empty(){return Ok(canonical)}
        let key=current.to_ascii_uppercase();
        if (!own_pid.is_empty()&&current.eq_ignore_ascii_case(own_pid))||!seen.insert(key){return Err("Folder cycle refused".into())}
        let mut matches=graph.iter().filter(|entry|entry.pid.eq_ignore_ascii_case(&current));
        let p=matches.next().ok_or("Parent folder missing")?;
        if matches.next().is_some()||!p.folder||!p.targetable{return Err("Parent folder protected, ambiguous or not a folder".into())}
        if canonical.is_empty(){canonical=p.pid.clone()}
        current=p.parent.clone();
    }
    Err("Playlist folder depth limit".into())
}
fn folder_is_empty(db:&Db,pid:&str)->Result<bool,String>{
    Ok(!hierarchy(db)?.iter().any(|entry|entry.parent.eq_ignore_ascii_case(pid)))
}
fn allocate_local_id(db:&Db)->Result<usize,String>{
    let mut id=db.prepare("SELECT COALESCE(MAX(id),0)+1 FROM local_playlist_versions")?.run(&[],1)?.first().and_then(|r|r.first()).and_then(|s|s.parse::<usize>().ok()).ok_or("Invalid local playlist ID")?;
    let lib=library_id(db)?;
    let mut reserved=std::collections::BTreeSet::new();
    for r in db.prepare("SELECT persistent_id FROM playlists")?.run(&[],1)?{reserved.insert(r[0].to_ascii_uppercase());}
    for r in db.prepare("SELECT DISTINCT id FROM local_playlist_versions")?.run(&[],1)?{
        reserved.insert(local_pid(&lib,r[0].parse().map_err(|_|"Invalid local playlist ID")?));
    }
    for _ in 0..1000{
        if LOCAL_PLAYLIST_OFFSET.checked_add(id).is_none_or(|n|n>i32::MAX as usize){return Err("Local playlist limit exceeded".into())}
        if !reserved.contains(&local_pid(&lib,id)){return Ok(id)}
        id=id.checked_add(1).ok_or("Local ID overflow")?;
    }
    Err("Could not allocate unique playlist persistent ID".into())
}
pub fn create_local_playlist(path:&Path,name:&str,items:&[String])->Result<usize,String>{
    create_local_entry(path,name,items,"",false,None)
}
pub fn create_local_playlist_in_folder(path:&Path,name:&str,parent:&str,items:&[String])->Result<usize,String>{
    create_local_entry(path,name,items,parent,false,None)
}
pub fn create_local_folder(path:&Path,name:&str,parent:&str)->Result<usize,String>{
    create_local_entry(path,name,&[],parent,true,None)
}
pub fn create_local_smart_playlist(path:&Path,name:&str,parent:&str,rules:SmartRules)->Result<usize,String>{
    rules.query()?;create_local_entry(path,name,&[],parent,false,Some(rules))
}
fn create_local_entry(path:&Path,name:&str,items:&[String],parent:&str,folder:bool,smart_rules:Option<SmartRules>)->Result<usize,String>{
    let name=valid_name(name)?;let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;ensure_local(&db)?;
    for id in items{if !track_exists(&db,id)?{return Err(format!("Unknown track ID: {id}"))}}
    let id=allocate_local_id(&db)?;
    let parent_id=validate_parent(&db,parent,&local_pid(&library_id(&db)?,id))?;
    local_write(&db,id,&LocalPlaylist{name,items:items.to_vec(),revision:1,deleted:false,parent_id,folder,smart_rules})?;
    db.exec("COMMIT")?;
    Ok(LOCAL_PLAYLIST_OFFSET+id)
}
pub fn edit_local_playlist(path: &Path, ordinal: usize, edit: PlaylistEdit) -> Result<(), String> {
    let id = ordinal
        .checked_sub(LOCAL_PLAYLIST_OFFSET)
        .filter(|id| *id > 0)
        .ok_or("Imported playlist is immutable; create a local copy first")?;
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    ensure_local(&db)?;
    let mut p = local_read(&db, id, None)?;
    let own_pid=local_pid(&library_id(&db)?,id);
    if p.folder&&!matches!(edit,PlaylistEdit::Rename(_)|PlaylistEdit::MoveInto(_)|PlaylistEdit::Delete|PlaylistEdit::Undo){
        return Err("Playlist folder cannot contain tracks directly".into())
    }
    if p.smart_rules.is_some()&&!matches!(edit,PlaylistEdit::Rename(_)|PlaylistEdit::MoveInto(_)|PlaylistEdit::Delete|PlaylistEdit::Undo|PlaylistEdit::UpdateSmartRules(_)){return Err("Smart playlist membership is calculated, not directly editable".into())}
    let next = p.revision.checked_add(1).ok_or("Revision limit exceeded")?;
    if p.deleted && !matches!(edit, PlaylistEdit::Undo) {
        return Err("Playlist is deleted; undo first".into());
    }
    let hidden=removed_ids(&db)?;
    match edit {
        PlaylistEdit::Rename(name) => p.name = valid_name(&name)?,
        PlaylistEdit::Append(id) => {
            if !track_exists(&db, &id)? {
                return Err("Unknown track".into());
            }
            p.items.push(id)
        }
        PlaylistEdit::AppendMany(ids) => {
            if ids.is_empty() || ids.len() > 1000 {
                return Err("Select 1–1000 tracks".into());
            }
            for id in &ids {
                if !track_exists(&db, id)? {
                    return Err("Unknown track".into());
                }
            }
            p.items.extend(ids)
        }
        PlaylistEdit::Remove {
            position,
            expected_track,
        } => {
            if hidden.contains(&expected_track)||p.items.get(position) != Some(&expected_track) {
                return Err("Playlist changed; reload before removing".into());
            }
            p.items.remove(position);
        }
        PlaylistEdit::Move {
            from,
            to,
            expected_track,
        } => {
            if hidden.contains(&expected_track)||p.items.iter().any(|id|hidden.contains(id))||p.items.get(from) != Some(&expected_track) || to >= p.items.len() {
                return Err("Playlist changed or invalid destination".into());
            }
            let item = p.items.remove(from);
            p.items.insert(to, item);
        }
        PlaylistEdit::RemoveMany{members,expected_revision}=>{
            if p.revision!=expected_revision{return Err("Playlist revision changed; reload selection".into())}
            if members.iter().any(|m|hidden.contains(&m.expected_track)){return Err("Track removed; reload playlist".into())}
            remove_occurrences(&mut p.items,&members,|v|v.clone())?;
        },
        PlaylistEdit::MoveMany{members,direction,expected_revision}=>{
            if p.revision!=expected_revision{return Err("Playlist revision changed; reload selection".into())}
            move_visible_occurrences(&mut p.items,&members,direction,|v|v.clone(),&hidden)?;
        },
        PlaylistEdit::UpdateSmartRules(rules)=>{if p.smart_rules.is_none(){return Err("Not a local smart playlist".into())}rules.query()?;p.smart_rules=Some(rules);},
        PlaylistEdit::MoveInto(parent)=>p.parent_id=validate_parent(&db,&parent,&own_pid)?,
        PlaylistEdit::Delete=>{
            if p.folder&&!folder_is_empty(&db,&own_pid)?{return Err("Move the folder's playlists and subfolders before removing it".into())}
            p.deleted=true;
        }
        PlaylistEdit::Undo=>{
            if p.revision<=1{
                if !p.folder{return Err("No earlier playlist revision".into())}
                if !folder_is_empty(&db,&own_pid)?{return Err("Move the folder's playlists and subfolders before undoing creation".into())}
                p.deleted=true;
            }else{
                let prior=local_read(&db,id,Some(p.revision-1))?;
                if prior.deleted&&p.folder&&!folder_is_empty(&db,&own_pid)?{return Err("Cannot undo into a deleted nonempty folder".into())}
                if !prior.deleted{validate_parent(&db,&prior.parent_id,&own_pid)?;}
                p=prior;
            }
        }
    }
    p.revision = next;
    local_write(&db, id, &p)?;
    db.exec("COMMIT")?;
    Ok(())
}
pub fn copy_playlist(path: &Path, ordinal: usize, name: &str) -> Result<usize, String> {
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    let items = if ordinal >= LOCAL_PLAYLIST_OFFSET {
        let p = local_read(&db, ordinal - LOCAL_PLAYLIST_OFFSET, None)?;
        if p.deleted||p.folder{return Err("Playlist deleted or is a folder".into())}
        local_members(&db,&p)?
    } else {
        let p=imported_effective(&db,ordinal)?;
        if p.deleted||p.raw["Folder"]==true{return Err("Playlist deleted or is a folder".into())}
        visible_imported_ids(&db,&p.raw)?
    };
    drop(db);
    create_local_playlist(path, name, &items)
}
fn active_local(db:&Db)->Result<Vec<(usize,LocalPlaylist)>,String>{
    if !local_table(db)?{return Ok(Vec::new())}
    let extra=local_extra_columns(db,"v.")?;
    db.prepare(&format!("SELECT v.id,v.revision,v.name,v.deleted,v.items,{extra} FROM local_playlist_versions v JOIN (SELECT id,MAX(revision) rev FROM local_playlist_versions GROUP BY id) x ON v.id=x.id AND v.revision=x.rev WHERE v.deleted=0 ORDER BY v.id"))?.run(&[],8)?
        .into_iter().map(|r|Ok((r[0].parse::<usize>().map_err(|_|"Invalid local ID")?,local_from_row(&r[1..])?))).collect()
}

/// Bounded media category browse. Albums are scoped by artist to avoid
/// conflating unrelated releases with the same title.
fn facet_columns(kind: &str) -> Result<(&'static str, &'static str), String> {
    match kind {
        "artists" => Ok(("artist", "''")),
        "albums" => Ok(("album",r#"COALESCE(NULLIF(json_extract(raw,'$."Album Artist"'),''),artist)"#)),
        "genres" => Ok(("COALESCE(json_extract(raw,'$.\"Genre\"'),'')", "''")),
        "composers" => Ok(("COALESCE(json_extract(raw,'$.\"Composer\"'),'')", "''")),
        _ => Err("Unsupported media category".into()),
    }
}
pub fn facets(
    path: &Path,
    kind: &str,
    limit: usize,
    offset: usize,
    query: &str,
) -> Result<Value, String> {
    facets_ordered(path,kind,limit,offset,query,&crate::settings::SectionView::default())
}
pub fn facets_ordered(path:&Path,kind:&str,limit:usize,offset:usize,query:&str,view:&crate::settings::SectionView)->Result<Value,String>{
    if !(1..=1000).contains(&limit) {
        return Err("Invalid page size".into());
    }
    let (music_only,kind)=kind.strip_prefix("music-").map(|k|(true,k)).unwrap_or((false,kind));
    let (field, secondary) = facet_columns(kind)?;
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    let mut args=Vec::new();let mut condition=format!("({}) AND {}",search_where(&db,query,&mut args)?.unwrap_or("1".into()),active_clause(&db,"t.track_id")?);
    if music_only{condition.push_str(&format!(" AND ({})='music'",crate::media_categories::sql_expression()));}
    let (ls, off) = (limit.to_string(), offset.to_string());
    let count=db.prepare(&format!("SELECT COUNT(*) FROM (SELECT {field},{secondary} FROM tracks t WHERE {condition} GROUP BY {field},{secondary})"))?.run(&sql_args(&args),1)?
        .first().and_then(|r|r.first()).and_then(|s|s.parse::<usize>().ok()).ok_or("Invalid category count")?;
    let year=if kind=="albums"{"MIN(NULLIF(CAST(json_extract(raw,'$.Year') AS INTEGER),0))"}else{"0"};
    let direction=if view.descending{"DESC"}else{"ASC"};
    let order = if kind=="albums"{
        view.validate("albums")?;
        let ordering=match view.sort.as_str(){"artist"=>format!("lower({secondary}) {direction},lower({field}) {direction}"),"year"=>format!("COALESCE({year},99999) {direction},lower({field})"),"count"=>format!("COUNT(*) {direction},lower({field})"),_=>format!("lower({field}) {direction},lower({secondary}) {direction}")};
        let prefix=match view.group.as_str(){"artist"=>format!("lower({secondary}),{secondary},"),"year"=>format!("COALESCE({year},99999),"),_=>String::new()};
        format!("{prefix}{ordering},{field},{secondary},MIN(track_id)")
    } else if kind == "artists" {
        format!(
            "CASE WHEN substr(lower({field}),1,1) GLOB '[0-9]' THEN 1 ELSE 0 END,lower({field}),lower({secondary})"
        )
    } else {
        format!("lower({field}),lower({secondary})")
    };
    args.push(ls);args.push(off);
    let rows=db.prepare(&format!("SELECT {field},{secondary},COUNT(*),MIN(track_id),COALESCE({year},0) FROM tracks t WHERE {condition} GROUP BY {field},{secondary} ORDER BY {order} LIMIT ? OFFSET ?"))?
        .run(&sql_args(&args),5)?;
    Ok(
        json!({"count":count,"offset":offset,"rows":rows.into_iter().map(|r|json!({"key":r[0],"secondary":r[1],
        "name":if r[0].is_empty(){"Inconnu"}else{&r[0]},"detail":r[1],"count":r[2],"representative":r[3],"year":r[4]})).collect::<Vec<_>>() }),
    )
}
pub fn facet_tracks(path:&Path,kind:&str,key:&str,secondary_key:&str,limit:usize,offset:usize,query:&str)->Result<Value,String>{
    sorted_tracks(path,None,Some((kind,key,secondary_key)),false,&ColumnFilters::default(),"default",false,limit,offset,query)
}
/// Date Added remains source timestamp; search uses the same metadata rules.
pub fn recent_page(path:&Path,limit:usize,offset:usize,query:&str)->Result<Value,String>{
    sorted_tracks(path,None,None,true,&ColumnFilters::default(),"default",false,limit,offset,query)
}

/// Fast read of catalog-level source/provenance metadata; no track scan.
pub fn library_metadata(path: &Path) -> Result<Value, String> {
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    library_metadata_from_db(&db)
}
fn library_metadata_from_db(db:&Db)->Result<Value,String>{
    let rows = db
        .prepare("SELECT value FROM metadata WHERE key='library_metadata'")?
        .run(&[], 1)?;
    serde_json::from_str(
        rows.first()
            .and_then(|r| r.first())
            .ok_or("Missing library metadata")?,
    )
    .map_err(|e| e.to_string())
}

/// Local metadata edits update the derived catalog, not any media file or
/// original Apple library. A history row records the exact prior raw value.
pub fn track_metadata(path: &Path, id: &str) -> Result<Value, String> {
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    ensure_track_active(&db,id)?;
    metadata_raw(&db, id)
}
fn metadata_raw(db: &Db, id: &str) -> Result<Value, String> {
    let rows = db
        .prepare("SELECT raw FROM tracks WHERE track_id=?")?
        .run(&[id], 1)?;
    serde_json::from_str(
        rows.first()
            .and_then(|r| r.first())
            .ok_or("Track not found")?,
    )
    .map_err(|e| e.to_string())
}
fn metadata_update(db: &Db, id: &str, raw: &Value) -> Result<(), String> {
    let title = text(raw, "Name");
    let artist = text(raw, "Artist");
    let album = text(raw, "Album");
    let st=sort_text(raw,"Sort Name",&title);let sa=sort_text(raw,"Sort Artist",&artist);let sal=sort_text(raw,"Sort Album",&album);let data=raw.to_string();
    if has_search_text(db)?{
        db.prepare("UPDATE tracks SET title=?,artist=?,album=?,sort_title=?,sort_artist=?,sort_album=?,raw=?,search_text=? WHERE track_id=?")?.run(&[&title,&artist,&album,&st,&sa,&sal,&data,&searchable_text(raw),id],0)?;
    }else{
        db.prepare("UPDATE tracks SET title=?,artist=?,album=?,sort_title=?,sort_artist=?,sort_album=?,raw=? WHERE track_id=?")?.run(&[&title,&artist,&album,&st,&sa,&sal,&data,id],0)?;
    }
    Ok(())
}
const META_TEXT: &[&str] = &[
    "Name",
    "Artist",
    "Album",
    "Album Artist",
    "Genre",
    "Composer",
    "Comments",
    "Grouping",
    "Lyrics",
    "Sort Name",
    "Sort Artist",
    "Sort Album",
    "Sort Album Artist",
    "Sort Composer",
];
const META_NUM: &[&str] = &[
    "Year",
    "Disc Number",
    "Disc Count",
    "Track Number",
    "Track Count",
    "Rating",
    "BPM",
    "Play Count",
    "Start Time",
    "Stop Time",
];
const META_BOOL: &[&str] = &["Compilation"];
/// Returns common editable fields and explicitly mixed fields for a bounded
/// multi-selection, without exposing one item's values as if they applied to all.
pub fn metadata_batch_summary(path:&Path,ids:&[String])->Result<Value,String>{
    if ids.is_empty()||ids.len()>1000{return Err("Select 1–1000 tracks".into())}
    let db=Db::open(path,1)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let ids:std::collections::BTreeSet<_>=ids.iter().collect();
    let fields=META_TEXT.iter().chain(META_NUM).chain(META_BOOL).copied().chain(std::iter::once("Volume Adjustment")).collect::<Vec<_>>();
    let mut common=serde_json::Map::new();let mut mixed=std::collections::BTreeSet::<String>::new();
    for (i,id) in ids.iter().enumerate(){
        ensure_track_active(&db,id)?;
        let raw=metadata_raw(&db,id)?;
        for key in &fields{
            let v=raw.get(*key).cloned().unwrap_or(Value::Null);
            if i==0{common.insert((*key).into(),v);}
            else if common.get(*key).is_some_and(|existing|existing!=&v){common.remove(*key);mixed.insert((*key).into());}
        }
    }
    db.exec("COMMIT")?;
    Ok(json!({"common":common,"mixed":mixed,"count":ids.len()}))
}
pub fn edit_track_metadata(path: &Path, ids: &[String], patch: &Value) -> Result<usize, String> {
    if ids.is_empty() || ids.len() > 1000 {
        return Err("Select 1–1000 tracks".into());
    }
    let fields = patch.as_object().ok_or("Invalid metadata patch")?;
    if fields.is_empty() {
        return Err("No metadata changes".into());
    }
    for (key, v) in fields {
        if META_TEXT.contains(&key.as_str()) {
            if !v.is_null()
                && !v
                    .as_str()
                    .is_some_and(|s| s.len() <= 16384 && !s.contains('\0'))
            {
                return Err(format!("Invalid text field: {key}"));
            }
        } else if META_NUM.contains(&key.as_str()) {
            let max = match key.as_str() {
                "Year" => 9999,
                "Rating" => 100,
                "BPM" => 999,
                "Play Count" => u32::MAX as u64,
                "Start Time" | "Stop Time" => 31_536_000_000,
                _ => 65535,
            };
            if !v.is_null() && !v.as_u64().is_some_and(|n| n <= max) {
                return Err(format!("Invalid numeric field: {key}"));
            }
        } else if META_BOOL.contains(&key.as_str()) {
            if !v.is_null() && !v.is_boolean() {
                return Err(format!("Invalid boolean field: {key}"));
            }
        } else if key == "MusicBrainz Recording ID" {
            if ids.len()!=1||(!v.is_null()&&!v.as_str().and_then(crate::recommendations::mbid).is_some()){
                return Err("A recording MBID requires one explicitly selected track and a valid UUID".into())
            }
        } else if key == "Volume Adjustment" {
            if !v.is_null() && !v.as_i64().is_some_and(|n| (-100..=100).contains(&n)) {
                return Err("Volume adjustment must be -100 to 100".into());
            }
        } else {
            return Err(format!("Metadata field is not editable: {key}"));
        }
    }
    let ids: std::collections::BTreeSet<_> = ids.iter().collect();
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    db.exec("CREATE TABLE IF NOT EXISTS track_metadata_history(revision INTEGER PRIMARY KEY,track_id TEXT NOT NULL,prior TEXT NOT NULL,after TEXT NOT NULL)")?;
    // SQLite ROWID may otherwise be reused after undo and a stale batch could
    // point to a different edit. A persistent monotonic clock prevents reuse.
    db.exec("CREATE TABLE IF NOT EXISTS track_metadata_clock(id INTEGER PRIMARY KEY CHECK(id=1),next INTEGER NOT NULL)")?;
    db.exec("INSERT OR IGNORE INTO track_metadata_clock(id,next) SELECT 1,COALESCE(MAX(revision),0)+1 FROM track_metadata_history")?;
    let clock=db.prepare("SELECT next FROM track_metadata_clock WHERE id=1")?.run(&[],1)?;
    let mut revision=clock.first().and_then(|r|r.first()).and_then(|v|v.parse::<i64>().ok()).filter(|n|*n>0).ok_or("Invalid metadata revision clock")?;
    let selected=serde_json::to_string(&ids).map_err(|e|e.to_string())?;
    let mut revisions=Vec::<String>::new();
    let mut count = 0;
    for id in ids {
        ensure_track_active(&db,id)?;
        let current = metadata_raw(&db, id)?;
        let mut updated = current.clone();
        let target = updated.as_object_mut().ok_or("Invalid track metadata")?;
        for (key, val) in fields {
            if val.is_null() {
                target.remove(key);
            } else {
                target.insert(key.clone(), val.clone());
            }
        }
        if fields.contains_key("Start Time") || fields.contains_key("Stop Time") {
            let start = updated["Start Time"].as_u64().unwrap_or(0);
            let stop = updated["Stop Time"].as_u64();
            let duration = updated["Total Time"].as_u64().filter(|n| *n > 0);
            if stop.is_some_and(|n| n <= start)
                || duration.is_some_and(|d| start >= d || stop.is_some_and(|n| n > d))
            {
                return Err("Start/stop range outside this track".into());
            }
        }
        if updated == current {
            continue;
        }
        db.prepare("INSERT INTO track_metadata_history(revision,track_id,prior,after) VALUES(?,?,?,?)")?
            .run(&[&revision.to_string(),id, &current.to_string(), &updated.to_string()], 0)?;
        revisions.push(revision.to_string());
        revision=revision.checked_add(1).ok_or("Metadata revision overflow")?;
        metadata_update(&db, id, &updated)?;
        count += 1;
    }
    if !revisions.is_empty(){
        db.prepare("UPDATE track_metadata_clock SET next=? WHERE id=1")?.run(&[&revision.to_string()],0)?;
        db.exec("CREATE TABLE IF NOT EXISTS track_metadata_batches(batch INTEGER PRIMARY KEY,selected TEXT NOT NULL,revisions TEXT NOT NULL)")?;
        db.prepare("INSERT INTO track_metadata_batches(selected,revisions) VALUES(?,?)")?.run(&[&selected,&serde_json::to_string(&revisions).map_err(|e|e.to_string())?],0)?;
    }
    db.exec("COMMIT")?;
    Ok(count)
}
/// Undo exactly the last local edit for a selected track. Rejects unexpected
/// current metadata rather than overwriting a competing change.
pub fn undo_track_metadata(path: &Path, id: &str) -> Result<(), String> {
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    let rows=db.prepare("SELECT revision,prior,after FROM track_metadata_history WHERE track_id=? ORDER BY revision DESC LIMIT 1")?.run(&[id],3)?;
    let row = rows.first().ok_or("No metadata edit to undo")?;
    ensure_track_active(&db,id)?;
    let current = metadata_raw(&db, id)?;
    let expected: Value = serde_json::from_str(&row[2]).map_err(|e| e.to_string())?;
    if current != expected {
        return Err("Track metadata changed; undo refused".into());
    }
    let prior: Value = serde_json::from_str(&row[1]).map_err(|e| e.to_string())?;
    metadata_update(&db, id, &prior)?;
    db.prepare("DELETE FROM track_metadata_history WHERE revision=?")?
        .run(&[&row[0]], 0)?;
    db.exec("COMMIT")?;
    Ok(())
}

/// Undo all changed members of the latest exact selection together. If even
/// one member was subsequently edited (or independently undone), do nothing.
pub fn undo_track_metadata_batch(path:&Path,ids:&[String])->Result<usize,String>{
    if ids.is_empty()||ids.len()>1000{return Err("Select 1–1000 tracks".into())}
    let selected=serde_json::to_string(&ids.iter().collect::<std::collections::BTreeSet<_>>()).map_err(|e|e.to_string())?;
    let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    let exists=db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='track_metadata_batches'")?.run(&[],1)?;
    if exists.is_empty(){return Err("No grouped edit to undo".into())}
    let rows=db.prepare("SELECT batch,revisions FROM track_metadata_batches WHERE selected=? ORDER BY batch DESC LIMIT 1")?.run(&[&selected],2)?;
    let batch=rows.first().ok_or("No grouped edit for this exact selection")?;
    let revisions:Vec<String>=serde_json::from_str(&batch[1]).map_err(|e|e.to_string())?;
    if revisions.is_empty()||revisions.len()>1000{return Err("Invalid grouped revision".into())}
    let mut restore=Vec::new();
    for id in ids{ensure_track_active(&db,id)?;}
    for revision in &revisions{
        let rows=db.prepare("SELECT track_id,prior,after FROM track_metadata_history WHERE revision=?")?.run(&[revision],3)?;
        let row=rows.first().ok_or("One item was already undone; grouped undo refused")?;
        let latest=db.prepare("SELECT revision FROM track_metadata_history WHERE track_id=? ORDER BY revision DESC LIMIT 1")?.run(&[&row[0]],1)?;
        if latest.first().and_then(|r|r.first())!=Some(revision){return Err("One track was edited again; grouped undo refused".into())}
        let expected:Value=serde_json::from_str(&row[2]).map_err(|e|e.to_string())?;
        if metadata_raw(&db,&row[0])?!=expected{return Err("Track metadata changed; grouped undo refused".into())}
        let prior:Value=serde_json::from_str(&row[1]).map_err(|e|e.to_string())?;
        restore.push((row[0].clone(),prior));
    }
    for (id,raw) in &restore{metadata_update(&db,id,raw)?;}
    for revision in &revisions{db.prepare("DELETE FROM track_metadata_history WHERE revision=?")?.run(&[revision],0)?;}
    db.prepare("DELETE FROM track_metadata_batches WHERE batch=?")?.run(&[&batch[0]],0)?;
    db.exec("COMMIT")?;
    Ok(restore.len())
}
const ART_MAX: usize = 8 * 1024 * 1024;
pub(crate) fn art_dimensions(bytes: &[u8]) -> Result<&'static str, String> {
    let (mime, w, h) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        && bytes.len() >= 33
        && &bytes[12..16] == b"IHDR"
    {
        (
            "image/png",
            u32::from_be_bytes(bytes[16..20].try_into().unwrap()),
            u32::from_be_bytes(bytes[20..24].try_into().unwrap()),
        )
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        let mut p = 2;
        let mut dimensions = None;
        while p + 4 <= bytes.len() {
            if bytes[p] != 0xff {
                break;
            }
            while p < bytes.len() && bytes[p] == 0xff {
                p += 1
            }
            let marker = *bytes.get(p).ok_or("Invalid JPEG")?;
            p += 1;
            if marker == 0xda || marker == 0xd9 {
                break;
            }
            if marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
                continue;
            }
            let length = u16::from_be_bytes(
                bytes
                    .get(p..p + 2)
                    .ok_or("Invalid JPEG")?
                    .try_into()
                    .unwrap(),
            ) as usize;
            if length < 2 || p.checked_add(length).is_none_or(|n| n > bytes.len()) {
                return Err("Invalid JPEG segment".into());
            }
            if matches!(
                marker,
                0xc0 | 0xc1
                    | 0xc2
                    | 0xc3
                    | 0xc5
                    | 0xc6
                    | 0xc7
                    | 0xc9
                    | 0xca
                    | 0xcb
                    | 0xcd
                    | 0xce
                    | 0xcf
            ) && length >= 7
            {
                dimensions = Some((
                    u16::from_be_bytes(bytes[p + 5..p + 7].try_into().unwrap()) as u32,
                    u16::from_be_bytes(bytes[p + 3..p + 5].try_into().unwrap()) as u32,
                ));
                break;
            }
            p += length;
        }
        let (w, h) = dimensions.ok_or("Invalid JPEG dimensions")?;
        ("image/jpeg", w, h)
    } else {
        return Err("Only PNG and JPEG artwork are supported".into());
    };
    if bytes.len() > ART_MAX || w == 0 || h == 0 || w > 4096 || h > 4096 {
        return Err("Artwork exceeds 8 MiB or 4096 × 4096 pixels".into());
    }
    Ok(mime)
}
fn hex_art(data: &[u8]) -> String {
    const H: &[u8] = b"0123456789abcdef";
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char)
    }
    s
}
fn unhex_art(s: &str) -> Result<Vec<u8>, String> {
    if s.len() > ART_MAX * 2 || s.len() % 2 != 0 || !s.is_ascii() {
        return Err("Invalid artwork bytes".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}
fn base64_art(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for chunk in data.chunks(3) {
        let a = chunk[0];
        let b = *chunk.get(1).unwrap_or(&0);
        let c = *chunk.get(2).unwrap_or(&0);
        s.push(T[(a >> 2) as usize] as char);
        s.push(T[(((a & 3) << 4) | (b >> 4)) as usize] as char);
        s.push(if chunk.len() > 1 {
            T[(((b & 15) << 2) | (c >> 6)) as usize] as char
        } else {
            '='
        });
        s.push(if chunk.len() > 2 {
            T[(c & 63) as usize] as char
        } else {
            '='
        });
    }
    s
}
fn ensure_art(db: &Db) -> Result<(), String> {
    db.exec(
        "CREATE TABLE IF NOT EXISTS artwork_blobs(sha TEXT PRIMARY KEY,encoded TEXT NOT NULL)",
    )?;
    db.exec("CREATE TABLE IF NOT EXISTS artwork_links(track_id TEXT PRIMARY KEY,sha TEXT NOT NULL)")
}
/// Explicit local image import. Identical images are deduplicated by hash;
/// the source image and source audio are never modified.
pub fn set_artwork(path: &Path, id: &str, image: &Path) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(image)
        .map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Artwork is not a local regular file".into());
    }
    let mut data = Vec::new();
    f.take((ART_MAX + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    art_dimensions(&data)?;
    if library_metadata(path)?["Wapititune Direct ITL Source"].is_string(){return crate::native_artwork::edit(path,id,crate::native_artwork::Edit::Set(&data))}
    let sha = format!("{:x}", Sha256::digest(&data));
    let hex = hex_art(&data);
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    ensure_art(&db)?;
    if !track_exists(&db, id)? {
        return Err("Track not found".into());
    }
    db.prepare("INSERT OR IGNORE INTO artwork_blobs(sha,encoded) VALUES(?,?)")?
        .run(&[&sha, &hex], 0)?;
    db.prepare("INSERT INTO artwork_links(track_id,sha) VALUES(?,?) ON CONFLICT(track_id) DO UPDATE SET sha=excluded.sha")?.run(&[id,&sha],0)?;
    db.exec("COMMIT")
}
/// Empty link is an explicit local hide. Never removes embedded media artwork.
pub fn remove_artwork(path: &Path, id: &str) -> Result<(), String> {
    if library_metadata(path)?["Wapititune Direct ITL Source"].is_string(){return crate::native_artwork::edit(path,id,crate::native_artwork::Edit::Hide)}
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    ensure_art(&db)?;
    if !track_exists(&db, id)? {
        return Err("Track not found".into());
    }
    db.prepare("INSERT INTO artwork_links(track_id,sha) VALUES(?,'') ON CONFLICT(track_id) DO UPDATE SET sha=''")?.run(&[id],0)?;
    db.exec("COMMIT")
}
/// Remove only the local override/hide marker. Embedded images and any
/// album sidecar remain untouched and become visible again.
pub fn restore_artwork_default(path:&Path,id:&str)->Result<(),String>{
    if library_metadata(path)?["Wapititune Direct ITL Source"].is_string(){return crate::native_artwork::edit(path,id,crate::native_artwork::Edit::Restore)}
    let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;ensure_art(&db)?;
    if !track_exists(&db,id)?{return Err("Track not found".into())}
    db.prepare("DELETE FROM artwork_links WHERE track_id=?")?.run(&[id],0)?;
    db.exec("COMMIT")
}
const SIDECAR_CACHE_BYTES:usize=16*1024*1024;
const SIDECAR_CACHE_ENTRIES:usize=16;
#[derive(Clone,Debug,PartialEq,Eq)]
struct ArtworkFileStamp{dev:u64,ino:u64,len:u64,mtime:i64,mtime_ns:i64,ctime:i64,ctime_ns:i64}
impl ArtworkFileStamp{
    fn of(m:&fs::Metadata)->Self{Self{dev:m.dev(),ino:m.ino(),len:m.len(),mtime:m.mtime(),mtime_ns:m.mtime_nsec(),ctime:m.ctime(),ctime_ns:m.ctime_nsec()}}
}
/// Small in-process cache owned by the actual thumbnail worker. A file is
/// always opened nofollow and restatted before a cached image can be reused.
#[derive(Default)]
pub struct SidecarCache{
    entries:std::collections::VecDeque<(ArtworkFileStamp,Vec<u8>)>,
    bytes:usize,
}
impl SidecarCache{
    fn get(&mut self,key:&ArtworkFileStamp)->Option<Vec<u8>>{
        let pos=self.entries.iter().position(|(k,_)|k==key)?;
        let entry=self.entries.remove(pos)?;
        let data=entry.1.clone();self.entries.push_back(entry);Some(data)
    }
    fn insert(&mut self,key:ArtworkFileStamp,data:Vec<u8>){
        while self.entries.len()>=SIDECAR_CACHE_ENTRIES||self.bytes+data.len()>SIDECAR_CACHE_BYTES{
            let Some((_,old))=self.entries.pop_front()else{break};
            self.bytes-=old.len();
        }
        if data.len()<=SIDECAR_CACHE_BYTES{self.bytes+=data.len();self.entries.push_back((key,data))}
    }
}
fn open_at_nofollow(dir:&fs::File,name:&std::ffi::OsStr,directory:bool)->Result<fs::File,String>{
    use std::os::fd::{AsRawFd,FromRawFd};
    let name=CString::new(name.as_bytes()).map_err(|_|"Invalid filename")?;
    let flags=libc::O_RDONLY|libc::O_NOFOLLOW|libc::O_NONBLOCK|libc::O_CLOEXEC|if directory{libc::O_DIRECTORY}else{0};
    // This is a single path component relative to a pinned local directory.
    let fd=unsafe{libc::openat(dir.as_raw_fd(),name.as_ptr(),flags)};
    if fd<0{return Err(std::io::Error::last_os_error().to_string())}
    Ok(unsafe{fs::File::from_raw_fd(fd)})
}
fn local_parent_nofollow(path:&Path)->Result<fs::File,String>{
    use std::path::Component;
    if !path.is_absolute(){return Err("Artwork path must be absolute".into())}
    let parent=path.parent().ok_or("Missing media parent")?;
    let mut dir=OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY|libc::O_NOFOLLOW|libc::O_CLOEXEC).open("/").map_err(|e|e.to_string())?;
    let mut depth=0;
    for part in parent.components(){
        match part{
            Component::RootDir=>{},
            Component::Normal(name)=>{depth+=1;if depth>128{return Err("Media directory depth limit".into())}dir=open_at_nofollow(&dir,name,true)?;},
            _=>return Err("Unsafe media directory traversal".into())
        }
    }
    Ok(dir)
}
fn sidecar_artwork(dir:&fs::File,cache:&mut SidecarCache)->Option<Vec<u8>>{
    use std::io::Read;
    // Deterministic finite candidates only: never enumerate an album folder,
    // inspect arbitrary image names, walk ancestors, or follow a symlink.
    for stem in ["cover","Cover","COVER","folder","Folder","FOLDER","album","Album","ALBUM"]{
        for ext in ["jpg","jpeg","png","JPG","JPEG","PNG"]{
            let name=format!("{stem}.{ext}");
            let Ok(mut file)=open_at_nofollow(dir,std::ffi::OsStr::new(&name),false)else{continue};
            let Ok(meta)=file.metadata()else{continue};
            if !meta.is_file()||meta.len()==0||meta.len()>ART_MAX as u64{continue}
            let stamp=ArtworkFileStamp::of(&meta);
            if let Some(data)=cache.get(&stamp){return Some(data)}
            let mut data=Vec::with_capacity(meta.len() as usize);
            if (&mut file).take(ART_MAX as u64+1).read_to_end(&mut data).is_err(){continue}
            let Ok(after)=file.metadata()else{continue};
            if stamp!=ArtworkFileStamp::of(&after)||data.len() as u64!=stamp.len||art_dimensions(&data).is_err(){continue}
            cache.insert(stamp,data.clone());return Some(data)
        }
    }
    None
}
fn legacy_cache_artwork(path:&Path,db:&Db,raw:&Value)->Option<Vec<u8>>{
    use std::io::Read;
    let rows=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'").ok()?.run(&[],1).ok()?;
    let meta:Value=serde_json::from_str(&rows.first()?[0]).ok()?;
    // Ordinary XML catalogs are not authoritative direct ITL indexes. Match
    // the private index filename/properties produced by direct_index.
    let key=meta["Wapititune Direct Index Key"].as_str()?;
    let sha=meta["Wapititune Direct Source SHA256"].as_str()?;
    if [key,sha].iter().any(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit())) ||
       path.file_name()?.to_str()?!=format!("{key}.sqlite"){return None}
    let index=fs::symlink_metadata(path).ok()?;
    if !index.is_file()||index.file_type().is_symlink()||index.mode()&0o222!=0||index.uid()!=unsafe{libc::geteuid()}{return None}
    let library=crate::legacy_cache_artwork::pid(meta["Library Persistent ID"].as_str()?)?;
    let track=crate::legacy_cache_artwork::pid(raw["Persistent ID"].as_str()?)?;
    let source=Path::new(meta["Wapititune Direct ITL Source"].as_str()?);
    let mut dir=local_parent_nofollow(source).ok()?;
    // Require the adjacent direct ITL still exists as a local regular file.
    let mut native=open_at_nofollow(&dir,source.file_name()?,false).ok()?;
    let nm=native.metadata().ok()?;
    if !nm.is_file(){return None}
    let mut header=[0u8;144];native.read_exact(&mut header).ok()?;
    if &header[..4]!=b"hdfm" || u32::from_be_bytes(header[4..8].try_into().ok()?)!=144 ||
       u32::from_be_bytes(header[8..12].try_into().ok()?) as u64!=nm.len() ||
       header[16] as usize!=crate::itl::TESTED_HEADER_VERSION.len() ||
       &header[17..17+crate::itl::TESTED_HEADER_VERSION.len()]!=crate::itl::TESTED_HEADER_VERSION.as_bytes() ||
       header[52..60]!=library.to_be_bytes() ||
       ArtworkFileStamp::of(&nm)!=ArtworkFileStamp::of(&native.metadata().ok()?){return None}
    let components=crate::legacy_cache_artwork::components(library,track);
    for component in &components[..6]{dir=open_at_nofollow(&dir,std::ffi::OsStr::new(component),true).ok()?;}
    let mut f=open_at_nofollow(&dir,std::ffi::OsStr::new(&components[6]),false).ok()?;
    let md=f.metadata().ok()?;
    if !md.is_file() || md.len()>ART_MAX as u64{return None}
    let stamp=ArtworkFileStamp::of(&md);
    // Validate IDs every time. An inode-only hit might have moved from another
    // track. Do not reuse the sidecar cache for decoded Apple data.
    let mut bytes=Vec::with_capacity(md.len() as usize);
    (&mut f).take(ART_MAX as u64+1).read_to_end(&mut bytes).ok()?;
    if stamp!=ArtworkFileStamp::of(&f.metadata().ok()?) || bytes.len() as u64!=stamp.len{return None}
    let data=crate::legacy_cache_artwork::decode(&bytes,library,track)?;
    art_dimensions(&data).ok()?;Some(data)
}
fn get_artwork_cached(path:&Path,id:&str,cache:&mut SidecarCache)->Result<Option<Vec<u8>>,String>{
    use lofty::{config::ParseOptions,file::TaggedFileExt,probe::Probe};
    let db=Db::open(path,1)?;verify_catalog(&db)?;ensure_track_active(&db,id)?;
    let exists=!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='artwork_links'")?.run(&[],1)?.is_empty();
    if exists{
        let rows=db.prepare("SELECT l.sha,b.encoded FROM artwork_links l LEFT JOIN artwork_blobs b ON l.sha=b.sha WHERE l.track_id=?")?.run(&[id],2)?;
        if let Some(row)=rows.first(){
            if row[0].is_empty(){return Ok(None)}
            let data=unhex_art(&row[1])?;art_dimensions(&data)?;return Ok(Some(data))
        }
    }
    let raw=metadata_raw(&db,id)?;
    if crate::native_artwork::registry_exists(){
        let meta=library_metadata_from_db(&db)?;
        if meta["Wapititune Direct ITL Source"].is_string(){
            if let Some(override_image)=crate::native_artwork::read(&meta,&raw)?{return Ok(override_image)}
        }
    }
    let fallback=||Ok(legacy_cache_artwork(path,&db,&raw));
    let Some(uri)=raw["Location"].as_str()else{return fallback()};
    let Ok(media)=decode_local_file_uri(uri)else{return fallback()};
    let Some(name)=media.file_name()else{return fallback()};
    let Ok(dir)=local_parent_nofollow(&media)else{return fallback()};
    let Ok(file)=open_at_nofollow(&dir,name,false)else{return fallback()};
    if !file.metadata().map_err(|e|e.to_string())?.is_file(){return fallback()}
    // Prefer the embedded artwork of the selected local audio. If that
    // parser has no valid picture, only the known names in its pinned
    // containing directory may supply a sidecar.
    let embedded=Probe::new(std::io::BufReader::new(file)).guess_file_type().ok()
        .and_then(|p|p.options(ParseOptions::new().read_cover_art(true)).read().ok());
    if let Some(tagged)=embedded{
        // The front cover wins over booklet/back/artist images regardless of
        // tag order; otherwise use the primary tag's first valid picture.
        if let Some(pic)=tagged.tags().iter().flat_map(|tag|tag.pictures()).find(|pic|pic.pic_type()==lofty::picture::PictureType::CoverFront&&art_dimensions(pic.data()).is_ok()){
            return Ok(Some(pic.data().to_vec()))
        }
        for tag in tagged.primary_tag().into_iter().chain(tagged.tags()){
            for pic in tag.pictures(){
                let data=pic.data();
                if art_dimensions(data).is_ok(){return Ok(Some(data.to_vec()))}
            }
        }
    }
    Ok(sidecar_artwork(&dir,cache).or_else(||legacy_cache_artwork(path,&db,&raw)))
}
pub(crate) fn get_artwork(path:&Path,id:&str)->Result<Option<Vec<u8>>,String>{
    get_artwork_cached(path,id,&mut SidecarCache::default())
}
pub fn artwork_data_uri_cached(path:&Path,id:&str,cache:&mut SidecarCache)->Result<String,String>{
    let Some(data)=get_artwork_cached(path,id,cache)?else{return Ok(String::new())};
    Ok(format!("data:{};base64,{}",art_dimensions(&data)?,base64_art(&data)))
}
/// Album artwork only: keep track-specific edits separate, and try a
/// bounded number of additional tracks in the same identified album when
/// the representative lacks artwork. Never mix unrelated unknown albums.
pub fn album_artwork_data_uri_cached(path:&Path,representative:&str,cache:&mut SidecarCache)->Result<String,String>{
    let direct=artwork_data_uri_cached(path,representative,cache).unwrap_or_default();
    if !direct.is_empty(){return Ok(direct)}
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let group=db.prepare(r#"SELECT album,COALESCE(NULLIF(json_extract(raw,'$."Album Artist"'),''),artist) FROM tracks WHERE track_id=?"#)?.run(&[representative],2)?;
    let Some(group)=group.first()else{return Ok(String::new())};
    if group[0].is_empty(){return Ok(String::new())}
    let sql=format!(r#"SELECT t.track_id FROM tracks t WHERE album=? AND COALESCE(NULLIF(json_extract(raw,'$."Album Artist"'),''),artist)=? AND track_id<>? AND {} ORDER BY CAST(COALESCE(json_extract(raw,'$."Disc Number"'),0) AS INTEGER),CAST(COALESCE(json_extract(raw,'$."Track Number"'),0) AS INTEGER),CAST(track_id AS INTEGER) LIMIT 12"#,active_clause(&db,"t.track_id")?);
    let candidates=db.prepare(&sql)?.run(&[&group[0],&group[1],representative],1)?;
    for row in candidates{
        if let Ok(art)=artwork_data_uri_cached(path,&row[0],cache){
            if !art.is_empty(){return Ok(art)}
        }
    }
    Ok(String::new())
}
pub fn artwork_data_uri(path:&Path,id:&str)->Result<String,String>{
    artwork_data_uri_cached(path,id,&mut SidecarCache::default())
}
pub fn export_artwork(path: &Path, id: &str, dest: &Path) -> Result<(), String> {
    use std::io::Write;
    let bytes = get_artwork(path, id)?.ok_or("No artwork")?;
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dest)
        .map_err(|e| e.to_string())?;
    if let Err(e) = f.write_all(&bytes).and_then(|_| f.sync_all()) {
        drop(f);
        let _ = fs::remove_file(dest);
        return Err(e.to_string());
    }
    Ok(())
}

/// Preview only; sums known catalog sizes, not current disk free space or
/// device transfer estimates. No audio files, devices or writes.
#[derive(serde::Deserialize)]
pub struct MusicSelection {
    pub all: bool,
    #[serde(default)]
    pub playlists: Vec<usize>,
    #[serde(default)]
    pub facets: Vec<SelectedFacet>,
}
#[derive(serde::Deserialize)]
pub struct SelectedFacet {
    pub kind: String,
    pub key: String,
    #[serde(default)]
    pub secondary: String,
}
pub fn music_selection_preview(path: &Path, selection: &MusicSelection) -> Result<Value, String> {
    use std::collections::{BTreeMap, BTreeSet};
    if selection.playlists.len() > 1000 || selection.facets.len() > 3000 {
        return Err("Selection limit exceeded".into());
    }
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    db.exec("BEGIN")?;
    let mut lists = BTreeSet::new();
    if selection.all {
        for r in db.prepare("SELECT ordinal FROM playlists")?.run(&[], 1)? {
            let ord=r[0].parse::<usize>().map_err(|_|"Invalid playlist ordinal")?;
            let p=imported_effective(&db,ord)?;if !p.deleted&&p.raw["Folder"]!=true{lists.insert(ord);}
        }
        for (id,p) in active_local(&db)? {
            if !p.folder{lists.insert(LOCAL_PLAYLIST_OFFSET + id);}
        }
    } else {
        lists.extend(selection.playlists.iter().copied())
    }
    let mut selected_ids = BTreeSet::new();
    let mut membership_count = 0usize;
    let mut list_summaries = Vec::new();
    for ordinal in lists {
        let (name, members) = if let Some(id) = ordinal
            .checked_sub(LOCAL_PLAYLIST_OFFSET)
            .filter(|id| *id > 0)
        {
            let p = local_read(&db, id, None)?;
            if p.deleted||p.folder{return Err("Selected entry is deleted or is a folder".into())}
            (p.name.clone(),local_members(&db,&p)?)
        } else {
            let p=imported_effective(&db,ordinal)?;
            if p.deleted||p.raw["Folder"]==true{return Err("Selected entry is deleted or is a folder".into())}
            (text(&p.raw,"Name"),visible_imported_ids(&db,&p.raw)?)
        };
        membership_count = membership_count
            .checked_add(members.len())
            .ok_or("Playlist count overflow")?;
        selected_ids.extend(members.iter().cloned());
        list_summaries.push(json!({"ordinal":ordinal,"name":name,"member_count":members.len()}));
    }
    let mut groups: BTreeMap<&str, BTreeSet<(&str, &str)>> = BTreeMap::new();
    for facet in &selection.facets {
        if !matches!(facet.kind.as_str(), "artists" | "albums" | "genres")
            || facet.key.len() > 16384
            || facet.secondary.len() > 16384
        {
            return Err("Invalid music selection facet".into());
        }
        groups
            .entry(&facet.kind)
            .or_default()
            .insert((&facet.key, &facet.secondary));
    }
    let mut seen = BTreeSet::new();
    let mut count = 0usize;
    let mut known_bytes = 0u64;
    let mut unknown_size = 0usize;
    // One query across metadata; union selected playlists and media groups,
    // duplicate references remain in summary but count a unique file once.
    for r in db.prepare(&format!("SELECT track_id,artist,album,COALESCE(json_extract(raw,'$.\"Genre\"'),''),COALESCE(json_extract(raw,'$.\"Size\"'),''),{ALBUM_ARTIST_SQL} FROM tracks t WHERE {}",active_clause(&db,"t.track_id")?))?.run(&[],6)?{
        let id=&r[0];let artist=&r[1];let album=&r[2];let genre=&r[3];
        if selected_ids.contains(id){seen.insert(id.clone());}
        let matched=selection.all||selected_ids.contains(id)||
            groups.get("artists").is_some_and(|s|s.contains(&(artist.as_str(),"")))||
            groups.get("albums").is_some_and(|s|s.contains(&(album.as_str(),r[5].as_str())))||
            groups.get("genres").is_some_and(|s|s.contains(&(genre.as_str(),"")));
        if matched{
            count+=1;
            if let Ok(size)=r[4].parse::<u64>(){known_bytes=known_bytes.checked_add(size).ok_or("Size overflow")?;}else{unknown_size+=1}
        }
    }
    let unresolved = selected_ids.len() - seen.len();
    db.exec("COMMIT")?;
    Ok(
        json!({"local_only":true,"device_capacity":null,"transfer_bytes":null,"sync_enabled":false,
        "unique_tracks":count,"known_catalog_bytes":known_bytes,"unknown_size_tracks":unknown_size,
        "selected_playlists":list_summaries,"playlist_member_count":membership_count,
        "unresolved_playlist_tracks":unresolved,"selected_facets":selection.facets.len()}),
    )
}

/// Sort and filter the complete catalog rather than a displayed page.
#[derive(Default, Clone, serde::Deserialize,serde::Serialize)]
pub struct ColumnFilters {
    pub genre: Option<String>,
    pub grouping: Option<String>,
    pub composer: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
}
const ALBUM_ARTIST_SQL:&str=r#"COALESCE(NULLIF(json_extract(t.raw,'$."Album Artist"'),''),t.artist)"#;
fn raw_col(name: &str) -> String {
    format!(r#"COALESCE(json_extract(t.raw,'$."{name}"'),'')"#)
}
fn column_where(filters: &ColumnFilters, args: &mut Vec<String>) -> Vec<String> {
    let mut terms = Vec::new();
    for (key, value) in [
        ("Genre", &filters.genre),
        ("Grouping", &filters.grouping),
        ("Composer", &filters.composer),
    ] {
        if let Some(v) = value {
            terms.push(format!("{}=?", raw_col(key)));
            args.push(v.clone())
        }
    }
    for (col, val) in [
        ("t.artist", &filters.artist),
        ("t.album", &filters.album),
        (ALBUM_ARTIST_SQL, &filters.album_artist),
    ] {
        if let Some(v) = val {
            terms.push(format!("{col}=?"));
            args.push(v.clone())
        }
    }
    terms
}
fn sql_args(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}
fn count_sql(db: &Db, sql: &str, args: &[String]) -> Result<usize, String> {
    db.prepare(sql)?
        .run(&sql_args(args), 1)?
        .first()
        .and_then(|r| r.first())
        .and_then(|n| n.parse().ok())
        .ok_or("Invalid row count".into())
}
struct TrackSelection {
    from:&'static str,id:&'static str,position:Option<&'static str>,
    wh:String,order:String,args:Vec<String>,playlist_revision:Option<usize>,
}
#[allow(clippy::too_many_arguments)]
fn track_selection(
    db:&Db,ordinal:Option<usize>,facet:Option<(&str,&str,&str)>,recent:bool,
    filters:&ColumnFilters,sort:&str,descending:bool,query:&str,
)->Result<TrackSelection,String>{
    let mut args = Vec::<String>::new();
    let mut where_terms = Vec::new();
    let imported=match ordinal{Some(n) if n<LOCAL_PLAYLIST_OFFSET=>imported_overlay(&db,n,None)?,_=>None};
    let mut playlist_revision=ordinal.map(|_|0usize);
    let (from, id, position) = match ordinal {
        Some(_) if imported.is_some()=>{
            let p=imported.as_ref().unwrap();playlist_revision=Some(p.revision);
            if p.deleted{return Err("Playlist deleted".into())}
            args.push(serde_json::to_string(&imported_track_ids(&p.raw)?).map_err(|e|e.to_string())?);
            ("json_each(?) j LEFT JOIN tracks t ON t.track_id=j.value","j.value",Some("CAST(j.key AS INTEGER)"))
        }
        Some(n) if n >= LOCAL_PLAYLIST_OFFSET => {
            let p = local_read(&db, n - LOCAL_PLAYLIST_OFFSET, None)?;
            playlist_revision=Some(p.revision);
            if p.deleted||p.folder{return Err("Playlist deleted or is a folder".into())}
            args.push(serde_json::to_string(&if p.smart_rules.is_some(){local_members(db,&p)?}else{p.items.clone()}).map_err(|e| e.to_string())?);
            (
                "json_each(?) j LEFT JOIN tracks t ON t.track_id=j.value",
                "j.value",
                Some("CAST(j.key AS INTEGER)"),
            )
        }
        Some(n) => {
            if db.prepare("SELECT json_extract(raw,'$.Folder') FROM playlists WHERE ordinal=?")?.run(&[&n.to_string()],1)?.first().and_then(|r|r.first()).is_some_and(|v|v=="1"){return Err("Folder is not a playable playlist".into())}
            where_terms.push("i.playlist_ordinal=?".into());
            args.push(n.to_string());
            (
                "playlist_items i LEFT JOIN tracks t ON t.track_id=i.track_id",
                "i.track_id",
                Some("i.position"),
            )
        }
        None => ("tracks t", "t.track_id", None),
    };
    where_terms.push(active_clause(db,id)?);
    if let Some((kind, key, secondary)) = facet {
        let (music_only,kind)=kind.strip_prefix("music-").map(|k|(true,k)).filter(|(_,k)|matches!(*k,"artists"|"albums"|"genres"|"composers")).unwrap_or((false,kind));
        if music_only{where_terms.push(format!("({})='music'",crate::media_categories::sql_expression()));}
        let (f, s) = match kind {
            "artists" => ("t.artist".to_owned(), "''".to_owned()),
            "albums" => ("t.album".into(), ALBUM_ARTIST_SQL.into()),
            "genres" => (raw_col("Genre"), "''".into()),
            "composers" => (raw_col("Composer"), "''".into()),
            "media" if crate::media_categories::is_view_category(key) => (crate::media_categories::sql_expression(), "''".into()),
            _ => return Err("Invalid facet".into()),
        };
        where_terms.push(format!("({f})=? AND ({s})=?"));
        args.push(key.to_owned());
        args.push(secondary.to_owned());
    }
    where_terms.extend(column_where(filters, &mut args));
    if recent {
        where_terms.push("json_extract(t.raw,'$.\"Date Added\".value') IS NOT NULL".into())
    }
    if let Some(term)=search_where(&db,query,&mut args)?{where_terms.push(term)}
    let wh = if where_terms.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", where_terms.join(" AND "))
    };
    let date = "json_extract(t.raw,'$.\"Date Added\".value')";
    let dir = if descending { "DESC" } else { "ASC" };
    let expression = match sort {
        "default" => {
            if let Some(p) = position {
                p.into()
            } else if recent {
                format!("{date} DESC")
            } else if facet.is_some_and(|(kind,_,_)|matches!(kind,"albums"|"music-albums")){
                format!("CAST({} AS INTEGER),CAST({} AS INTEGER),t.sort_title",raw_col("Disc Number"),raw_col("Track Number"))
            } else {
                format!(
                    "CASE WHEN substr(t.sort_artist,1,1) GLOB '[0-9]' THEN 1 ELSE 0 END,t.sort_artist,t.sort_album,CAST({} AS INTEGER),CAST({} AS INTEGER),t.sort_title",
                    raw_col("Disc Number"),
                    raw_col("Track Number")
                )
            }
        }
        "position" => position.ok_or("Not a playlist")?.into(),
        "title" => format!("t.sort_title {dir}"),
        "artist" => format!(
            "CASE WHEN substr(t.sort_artist,1,1) GLOB '[0-9]' THEN 1 ELSE 0 END {dir},t.sort_artist {dir},t.sort_album,CAST({} AS INTEGER),CAST({} AS INTEGER),t.sort_title",
            raw_col("Disc Number"),
            raw_col("Track Number")
        ),
        "album-group" => format!("lower({ALBUM_ARTIST_SQL}) {dir},{ALBUM_ARTIST_SQL},lower(t.album) {dir},t.album,CAST({} AS INTEGER),CAST({} AS INTEGER),t.sort_title",raw_col("Disc Number"),raw_col("Track Number")),
        "album" => format!(
            "t.sort_album {dir},t.sort_artist,CAST({} AS INTEGER),CAST({} AS INTEGER),t.sort_title",
            raw_col("Disc Number"),
            raw_col("Track Number")
        ),
        "genre" => format!(
            "lower({}) {dir},t.sort_artist,t.sort_title",
            raw_col("Genre")
        ),
        "album_artist" => format!("lower({ALBUM_ARTIST_SQL}) {dir},t.sort_album,t.sort_title"),
        "composer"|"grouping"|"comments"|"kind"=>{
            let key=match sort{"composer"=>"Composer","grouping"=>"Grouping","comments"=>"Comments",_=>"Kind"};
            format!("lower({}) {dir},t.sort_title",raw_col(key))
        }
        "date_added"|"last_played"=>{
            let key=if sort=="date_added"{"Date Added"}else{"Play Date UTC"};
            format!(r#"COALESCE(json_extract(t.raw,'$."{key}".value'),'') {dir},t.sort_title"#)
        }
        "duration"|"year"|"rating"|"plays"|"track"|"disc"|"bpm"|"size"|"bit_rate"|"sample_rate" => {
            let key=match sort{
                "duration"=>"Total Time","year"=>"Year","rating"=>"Rating","plays"=>"Play Count",
                "track"=>"Track Number","disc"=>"Disc Number","bpm"=>"BPM","size"=>"Size","bit_rate"=>"Bit Rate",_=>"Sample Rate"
            };
            format!("CAST({} AS INTEGER) {dir},t.sort_title",raw_col(key))
        }
        _ => return Err("Invalid sort key".into()),
    };
    let order = format!("{expression},{}", position.unwrap_or("t.track_id"));
    Ok(TrackSelection{from,id,position,wh,order,args,playlist_revision})
}
#[allow(clippy::too_many_arguments)]
pub fn sorted_tracks(
    path:&Path,ordinal:Option<usize>,facet:Option<(&str,&str,&str)>,recent:bool,
    filters:&ColumnFilters,sort:&str,descending:bool,limit:usize,offset:usize,query:&str,
)->Result<Value,String>{
    if !(1..=1000).contains(&limit){return Err("Invalid page size".into())}
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    db.exec("BEGIN")?;
    let TrackSelection{from,id,position,wh,order,mut args,playlist_revision}=track_selection(&db,ordinal,facet,recent,filters,sort,descending,query)?;
    let count=count_sql(&db,&format!("SELECT COUNT(*) FROM {from}{wh}"),&args)?;
    let position_col = position.map(|s| format!(",{s}")).unwrap_or_default();
    let cols = format!(
        "{id},COALESCE(t.persistent_id,''),COALESCE(t.title,'[Morceau absent]'),COALESCE(t.artist,''),COALESCE(t.album,''),COALESCE(t.raw,'{{}}'){position_col}"
    );
    args.push(limit.to_string());
    args.push(offset.to_string());
    let rows = db
        .prepare(&format!(
            "SELECT {cols} FROM {from}{wh} ORDER BY {order} LIMIT ? OFFSET ?"
        ))?
        .run(&sql_args(&args), if position.is_some() { 7 } else { 6 })?;
    db.exec("COMMIT")?;Ok(
        json!({"library_count":count,"offset":offset,"playlist_revision":playlist_revision,"rows":rows.into_iter().map(|r|display_row(&r,position.is_some())).collect::<Vec<_>>()}),
    )
}
/// Dedicated assistant field search. Only fixed columns and modes are
/// selected by callers; all query text, cursor and limits are bound values.
/// No media paths are requested or opened. Raw JSON is returned internally
/// only for identity verification and projection by the Aide IA session.
pub(crate) fn ai_field_search(path:&Path,field:&str,mode:&str,value:&str,after:&str,limit:usize)->Result<(Vec<(String,Value)>,Option<String>),String>{
    let column=match field{"artist"=>"t.artist","title"=>"t.title","album"=>"t.album","genre"=>r#"json_extract(t.raw,'$."Genre"')"#,_=>return Err("Champ de recherche non autorisé.".into())};
    if !matches!(mode,"exact"|"contains")||(value.trim().is_empty() && !(mode=="contains" && value.is_empty()))||value.len()>512||value.chars().any(char::is_control)||
       (mode=="contains"&&!value.is_empty()&&value.chars().count()<2)||!(1..=100).contains(&limit)||after.len()>128{return Err("Critère de recherche invalide.".into())}
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let _budget=db.restrict_assistant();
    let rc=unsafe{sqlite3_create_function_v2(db.0.as_ptr(),c"wapititune_ai_match".as_ptr(),3,1|0x800|0x80000,ptr::null_mut(),Some(ai_field_match),None,None,None)};
    if rc!=0{return Err("Moteur de recherche indisponible.".into())}
    let active=active_clause(&db,"t.track_id")?;
    let sql=format!("SELECT t.track_id, CASE WHEN length(CAST(t.raw AS BLOB))<=65536 THEN t.raw ELSE NULL END FROM tracks t WHERE t.track_id>? AND ({active}) AND wapititune_ai_match(COALESCE({column},''),?,?)=1 AND ({})='music' ORDER BY t.track_id LIMIT ?",crate::media_categories::sql_expression());
    let needle=value.to_lowercase();let n=(limit+1).to_string();
    let mut rows=db.prepare(&sql)?.run(&[after,&needle,mode,&n],2).map_err(|_|"Recherche interrompue ou catalogue invalide.")?;
    let more=rows.len()>limit;if more{rows.pop();}
    let next=if more{rows.last().map(|r|r[0].clone())}else{None};
    let rows=rows.into_iter().map(|r|{
        if r[0].is_empty()||r[0].len()>128||r[1].is_empty(){return Err("Une métadonnée correspondante dépasse la limite sûre.".into())}
        let raw:Value=serde_json::from_str(&r[1]).map_err(|_|"Métadonnée invalide.")?;
        if crate::media_categories::category(&raw).0!="music"{return Err("Catégorie incohérente.".into())}
        Ok((r[0].clone(),raw))
    }).collect::<Result<Vec<_>,String>>()?;
    Ok((rows,next))
}
/// Rank search hypotheses against the full active music catalogue, locally.
/// Only projected metadata is read; raw media locations are never selected.
/// The shortlist is explicit, never an unreported first-page truncation.
pub(crate) fn siwc_catalogue_candidates(path:&Path,criteria:&[crate::siwc_protocol::SearchCriterion])->Result<(Vec<String>,usize),String>{
    siwc_candidates(path,criteria,false)
}
pub(crate) fn siwc_discussed_candidates(path:&Path,criteria:&[crate::siwc_protocol::SearchCriterion])->Result<(Vec<String>,usize),String>{
    if criteria.iter().any(|q|q.field!="title"||q.mode!="exact"||q.artist.is_none()){return Err("Sélection discutée invalide.".into())}
    siwc_candidates(path,criteria,true)
}
fn siwc_candidates(path:&Path,criteria:&[crate::siwc_protocol::SearchCriterion],ordered:bool)->Result<(Vec<String>,usize),String>{
    use std::collections::HashMap;
    if criteria.is_empty()||criteria.len()>64{return Err("Critères invalides.".into())}
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let _budget=db.restrict_assistant();
    let active=active_clause(&db,"t.track_id")?;
    let sql=format!(r#"SELECT t.track_id,substr(COALESCE(t.title,''),1,512),substr(COALESCE(t.artist,''),1,512),substr(COALESCE(t.album,''),1,512),substr(COALESCE(json_extract(t.raw,'$."Genre"'),''),1,512),CAST(COALESCE(json_extract(t.raw,'$."Rating"'),0) AS INTEGER),CAST(COALESCE(json_extract(t.raw,'$."Play Count"'),0) AS INTEGER) FROM tracks t WHERE ({active}) AND ({})='music' ORDER BY t.track_id LIMIT 200001"#,crate::media_categories::sql_expression());
    let rows=db.prepare(&sql)?.run(&[],7).map_err(|_|"Recherche locale interrompue ou catalogue invalide.")?;
    if rows.len()>200000{return Err("Bibliothèque de plus de 200 000 morceaux : précisez une sélection pour cette version.".into())}
    let rules=criteria.iter().map(|q|{
        let col=match q.field.as_str(){"title"=>1,"artist"=>2,"album"=>3,"genre"=>4,_=>0};
        let exact=q.mode=="exact";
        let priority=match(q.field.as_str(),exact,q.artist.is_some()){
            ("title",true,true)=>0,("title",false,true)=>1,("title",true,false)=>2,("title",false,false)=>3,
            ("album",true,_)=>4,("artist",true,_)=>5,("album",false,_)=>6,("artist",false,_)=>7,
            ("genre",true,_)=>8,_=>9
        };
        (col,exact,priority,q.value.to_lowercase(),q.artist.as_ref().map(|a|a.to_lowercase()))
    }).collect::<Vec<_>>();
    struct Candidate{id:String,artist:String,title:String,rank:u8,hits:usize,rating:u64,plays:u64,round:usize}
    let mut matches=Vec::new();
    // For a previously discussed selection, preserve its explicit order and
    // select at most one local recording per title/artist pair.
    let mut ordered_matches=(0..rules.len()).map(|_|None::<Candidate>).collect::<Vec<_>>();
    for row in rows{
        let lower=row[1..5].iter().map(|x|x.to_lowercase()).collect::<Vec<_>>();
        let mut rank=10;let mut hits=0;
        for (index,(col,exact,priority,value,artist)) in rules.iter().enumerate(){
            if *col==0||artist.as_ref().is_some_and(|a|a!=&lower[1]){continue}
            let v=&lower[*col-1];
            if if *exact{v==value}else{v.contains(value)}{
                rank=rank.min(*priority);hits+=1;
                if ordered{
                    let c=Candidate{id:row[0].clone(),artist:lower[1].clone(),title:lower[0].clone(),rank,hits,rating:row[5].parse().unwrap_or(0),plays:row[6].parse().unwrap_or(0),round:0};
                    let slot=&mut ordered_matches[index];
                    if slot.as_ref().is_none_or(|old|(c.rating,c.plays)>(old.rating,old.plays)){*slot=Some(c);}
                }
            }
        }
        if hits!=0{matches.push(Candidate{id:row[0].clone(),artist:lower[1].clone(),title:lower[0].clone(),rank,hits,rating:row[5].parse().unwrap_or(0),plays:row[6].parse().unwrap_or(0),round:0});}
    }
    let total=matches.len();
    if ordered{return Ok((ordered_matches.into_iter().flatten().map(|m|m.id).collect(),total))}
    // Within a relevance tier choose diverse artists, then favor multiple
    // criteria, local rating/play count (not global popularity), and stable ties.
    use std::cmp::Reverse;
    matches.sort_unstable_by(|a,b|(a.rank,Reverse(a.hits),Reverse(a.rating),Reverse(a.plays),&a.artist,&a.title,&a.id).cmp(&(b.rank,Reverse(b.hits),Reverse(b.rating),Reverse(b.plays),&b.artist,&b.title,&b.id)));
    let mut per_artist=HashMap::<(u8,String),usize>::new();
    for m in &mut matches{let n=per_artist.entry((m.rank,m.artist.clone())).or_default();m.round=*n;*n+=1;}
    matches.sort_unstable_by(|a,b|(a.rank,a.round,Reverse(a.hits),Reverse(a.rating),Reverse(a.plays),&a.artist,&a.title,&a.id).cmp(&(b.rank,b.round,Reverse(b.hits),Reverse(b.rating),Reverse(b.plays),&b.artist,&b.title,&b.id)));
    Ok((matches.into_iter().take(100).map(|m|m.id).collect(),total))
}
impl Db{
    fn restrict_assistant(&self)->ReadBudget<'_>{
        let mut deadline=Box::new(std::time::Instant::now()+std::time::Duration::from_millis(1200));
        unsafe{
            sqlite3_limit(self.0.as_ptr(),0,2*1024*1024);
            sqlite3_progress_handler(self.0.as_ptr(),1000,Some(read_deadline),(&mut *deadline as *mut std::time::Instant).cast());
        }
        ReadBudget{db:self,_deadline:deadline}
    }
}
unsafe extern "C" fn ai_field_match(context:*mut c_void,argc:c_int,argv:*mut *mut c_void){
    let result=std::panic::catch_unwind(||{
        if argc!=3||argv.is_null(){return Err(())}
        let value=|i:usize|->Result<&str,()>{
            let v=unsafe{*argv.add(i)};let p=unsafe{sqlite3_value_text(v)};let len=unsafe{sqlite3_value_bytes(v)};
            if p.is_null()||!(0..=2*1024*1024).contains(&len){return Err(())}
            std::str::from_utf8(unsafe{std::slice::from_raw_parts(p,len as usize)}).map_err(|_|())
        };
        let hay=value(0)?.to_lowercase();let needle=value(1)?;
        match value(2)?{"exact"=>Ok(hay==needle),"contains"=>Ok(hay.contains(needle)),_=>Err(())}
    });
    match result{Ok(Ok(v))=>unsafe{sqlite3_result_int(context,v as c_int)},_=>unsafe{sqlite3_result_error(context,c"Invalid assistant search metadata".as_ptr(),-1)}}
}
/// Capture only ordered occurrence identities in one read-only DB snapshot.
#[allow(clippy::too_many_arguments)]
pub fn playback_occurrences(
    path:&Path,ordinal:Option<usize>,facet:Option<(&str,&str,&str)>,recent:bool,
    filters:&ColumnFilters,sort:&str,descending:bool,query:&str,
)->Result<Vec<crate::playback::Occurrence>,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let TrackSelection{from,id,position,wh,order,args,..}=track_selection(&db,ordinal,facet,recent,filters,sort,descending,query)?;
    let pos=position.unwrap_or("NULL");
    let rows=db.prepare(&format!("SELECT {id},{pos} FROM {from}{wh} ORDER BY {order} LIMIT 200001"))?.run(&sql_args(&args),2)?;
    if rows.len()>crate::playback::MAX_OCCURRENCES{return Err("Shuffle scope exceeds 200,000 occurrences; select a smaller group".into())}
    let out=rows.into_iter().map(|r|crate::playback::Occurrence{track_id:r[0].clone(),position:if position.is_some(){r[1].parse().ok()}else{None}}).collect();
    db.exec("COMMIT")?;Ok(out)
}
/// A bookmark binds the local library identity, track identity and exact
/// referenced location/duration. It never resolves or opens the media.
pub fn playback_bookmark_row(path:&Path,id:&str)->Result<(Value,String),String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let lib=library_id(&db)?;if lib.is_empty(){return Err("Library identity unavailable".into())}
    let rows=db.prepare(&format!("SELECT track_id,persistent_id,title,artist,album,raw FROM tracks t WHERE track_id=? AND {}",active_clause(&db,"t.track_id")?))?.run(&[id],6)?;
    let r=rows.first().ok_or("Bookmarked track not found")?;
    let raw:Value=serde_json::from_str(&r[5]).map_err(|e|e.to_string())?;
    if raw["Location"].as_str().is_none(){return Err("Bookmarked track has no local reference".into())}
    let identity=raw_sha(&json!({"library":lib,"id":r[0],"pid":r[1],"location":raw["Location"],"duration":raw["Total Time"]}));
    let row=display_row(r,false);db.exec("COMMIT")?;Ok((row,identity))
}
/// Fetch display metadata for a bounded ordered list of captured identities.
/// The array join preserves repeated entries and original scope positions.
pub fn playback_occurrence_rows(path:&Path,occurrences:&[(usize,crate::playback::Occurrence)])->Result<Vec<Value>,String>{
    if occurrences.len()>32{return Err("Playback preview is limited to 32 occurrences".into())}
    if occurrences.is_empty(){return Ok(vec![])}
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let ids=occurrences.iter().map(|(_,o)|o.track_id.as_str()).collect::<Vec<_>>();
    let encoded=serde_json::to_string(&ids).map_err(|e|e.to_string())?;
    let rows=db.prepare(&format!("SELECT j.value,COALESCE(t.persistent_id,''),COALESCE(t.title,'[Morceau absent]'),COALESCE(t.artist,''),COALESCE(t.album,''),COALESCE(t.raw,'{{}}') FROM json_each(?) j LEFT JOIN tracks t ON t.track_id=j.value AND {} ORDER BY CAST(j.key AS INTEGER)",active_clause(&db,"j.value")?))?.run(&[&encoded],6)?;
    if rows.len()!=occurrences.len(){return Err("Playback occurrence count changed".into())}
    Ok(rows.iter().zip(occurrences).map(|(r,(i,o))|{
        let mut v=display_row(r,false);
        v["scope_index"]=json!(i);if let Some(p)=o.position{v["position"]=json!(p.to_string())}
        v
    }).collect())
}
pub fn column_groups(
    path: &Path,
    dimension: &str,
    filters: &ColumnFilters,
    limit: usize,
    offset: usize,
    query: &str,
) -> Result<Value, String> {
    column_groups_scoped(path,dimension,filters,limit,offset,query,None)
}
/// Same existing grouping relation, optionally bounded to an explicit media
/// category. Legacy callers and mixed playlist/device scopes stay unfiltered.
pub fn column_groups_scoped(
    path:&Path,dimension:&str,filters:&ColumnFilters,limit:usize,offset:usize,query:&str,media_category:Option<&str>
)->Result<Value,String>{
    if !(1..=1000).contains(&limit) {
        return Err("Invalid page size".into());
    }
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    let (field, secondary) = match dimension {
        "genre" => (raw_col("Genre"), "''"),
        "grouping" => (raw_col("Grouping"), "''"),
        "composer" => (raw_col("Composer"), "''"),
        "artist" => ("t.artist".into(), "''"),
        "album" => ("t.album".into(), ALBUM_ARTIST_SQL),
        _ => return Err("Invalid column dimension".into()),
    };
    let mut args = Vec::new();
    let mut terms = column_where(filters, &mut args);
    terms.push(active_clause(&db,"t.track_id")?);
    if let Some(category)=media_category{
        if !crate::media_categories::is_view_category(category){return Err("Invalid media category scope".into())}
        terms.push(format!("({})=?",crate::media_categories::sql_expression()));args.push(category.to_owned());
    }
    if let Some(term)=search_where(&db,query,&mut args)?{terms.push(term)}
    let wh = if terms.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", terms.join(" AND "))
    };
    let group = format!("FROM tracks t{wh} GROUP BY {field},{secondary}");
    let count = count_sql(
        &db,
        &format!("SELECT COUNT(*) FROM (SELECT {field},{secondary} {group})"),
        &args,
    )?;
    args.push(limit.to_string());
    args.push(offset.to_string());
    let rows=db.prepare(&format!("SELECT {field},{secondary},COUNT(*) {group} ORDER BY lower({field}),lower({secondary}) LIMIT ? OFFSET ?"))?.run(&sql_args(&args),3)?;
    Ok(
        json!({"count":count,"rows":rows.into_iter().map(|r|json!({"key":r[0],"secondary":r[1],"name":if r[0].is_empty(){"Inconnu"}else{&r[0]},"count":r[2]})).collect::<Vec<_>>()}),
    )
}

/// Review-time candidate lookup. Persistent IDs are normalized only as hex;
/// never title-match. One index scan avoids per-track full-table searches.
pub(crate) fn native_pid_candidates(
    path: &Path,
    pids: &std::collections::BTreeSet<String>,
) -> Result<std::collections::BTreeMap<String, Vec<(String, Value)>>, String> {
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    db.exec("BEGIN")?;
    let mut result = std::collections::BTreeMap::<String, Vec<(String, Value)>>::new();let removed=removed_ids(&db)?;
    for r in db
        .prepare("SELECT track_id,persistent_id FROM tracks")?
        .run(&[], 2)?
    {
        let key = r[1].to_ascii_uppercase();
        if pids.contains(&key) {
            let mut raw=metadata_raw(&db,&r[0])?;if removed.contains(&r[0]){raw["RockDock Temporary Removal Candidate"]=json!(true)}
            result.entry(key).or_default().push((r[0].clone(),raw));
        }
    }
    db.exec("COMMIT")?;
    Ok(result)
}
fn raw_sha(v: &Value) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(v.to_string().as_bytes()))
}
/// Commit only an independently reviewed local copy; validates every raw
/// host track again under the write transaction and deduplicates replay token.
pub(crate) fn import_reviewed_local(
    path: &Path,
    name: &str,
    token: &str,
    expected_library: &str,
    items: &[(String, String)],
) -> Result<usize, String> {
    let name = valid_name(name)?;
    if items.is_empty() || items.len() > 200000 || token.len() != 64 {
        return Err("Invalid reviewed import".into());
    }
    let db = Db::open(path, 2)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    ensure_local(&db)?;
    if library_id(&db)? != expected_library {
        return Err("Host library identity changed after review".into());
    }
    db.exec("CREATE TABLE IF NOT EXISTS native_review_imports(token TEXT PRIMARY KEY,local_id INTEGER NOT NULL)")?;
    let existing = db
        .prepare("SELECT local_id FROM native_review_imports WHERE token=?")?
        .run(&[token], 1)?;
    if let Some(row) = existing.first() {
        let id = row[0]
            .parse::<usize>()
            .map_err(|_| "Invalid review import")?;
        if local_read(&db, id, None)?.deleted {
            return Err(
                "This reviewed import was removed; restore it rather than duplicate".into(),
            );
        }
        db.exec("COMMIT")?;
        return Ok(LOCAL_PLAYLIST_OFFSET + id);
    }
    let mut checked = std::collections::BTreeSet::new();
    for (id, sha) in items {
        ensure_track_active(&db,id)?;
        if checked.insert(id.as_str()) && raw_sha(&metadata_raw(&db, id)?) != *sha {
            return Err("Host metadata changed after review".into());
        }
    }
    let id=allocate_local_id(&db)?;
    let ordinal=LOCAL_PLAYLIST_OFFSET+id;
    local_write(
        &db,
        id,
        &LocalPlaylist {
            revision: 1,
            name,
            deleted: false,
            items:items.iter().map(|v|v.0.clone()).collect(),parent_id:String::new(),folder:false,smart_rules:None,
        },
    )?;
    db.prepare("INSERT INTO native_review_imports(token,local_id) VALUES(?,?)")?
        .run(&[token, &id.to_string()], 0)?;
    db.exec("COMMIT")?;
    Ok(ordinal)
}
pub(crate) fn metadata_sha(v: &Value) -> String {
    raw_sha(v)
}

/// Add explicit new media references to a local RockDock catalog, preserving
/// existing track raw data, IDs, non-master playlist membership and overlays.
/// No existing file is copied, moved, written, replaced or deleted.
/// Snapshot of existing referenced paths for an add-only scan. The checked
/// append rejects a catalog replacement or disappeared pre-existing reference.
pub struct ReferenceSnapshot {
    pub paths:std::collections::HashMap<std::path::PathBuf,crate::folder::KnownMedia>,
    dev:u64,ino:u64,library:String,
}
fn location_catalog_identity(path:&Path)->Result<(u64,u64),String>{
    use std::os::unix::fs::MetadataExt;
    let m=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if !m.is_file()||m.file_type().is_symlink(){return Err("Catalog must be a real regular file".into())}
    Ok((m.dev(),m.ino()))
}
fn location_inputs(db:&Db)->Result<Vec<crate::media_map::LocationInput>,String>{
    let meta=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'")?.run(&[],1)?;
    let metadata:Value=serde_json::from_str(meta.first().and_then(|r|r.first()).ok_or("Missing metadata")?).map_err(|e|e.to_string())?;
    let legacy_managed=metadata["RockDock File Mode"]=="copy-organized";
    // Bound extracted metadata before materializing potentially enormous
    // strings. Real 40k collections are far below this 64 MiB path budget.
    let removed=removed_ids(db)?;
    let budget=db.prepare(r#"SELECT COUNT(*),COALESCE(SUM(length(CAST(COALESCE(json_extract(raw,'$.Location'),'') AS BLOB))+
        length(CAST(COALESCE(json_extract(raw,'$."RockDock Original Location"'),'') AS BLOB))),0) FROM tracks"#)?.run(&[],2)?;
    let totals=budget.first().ok_or("Missing association metadata budget")?;
    if totals[0].parse::<usize>().unwrap_or(usize::MAX)>crate::media_map::MAX_MAPPING_TRACKS||totals[1].parse::<usize>().unwrap_or(usize::MAX)>64*1024*1024{
        return Err("Location review exceeds the bounded track/path metadata budget; use a smaller copied library".into());
    }
    let rows=db.prepare(r#"SELECT track_id,COALESCE(json_extract(raw,'$.Location'),''),
        COALESCE(json_extract(raw,'$."RockDock Original Location"'),''),
        COALESCE(json_extract(raw,'$."RockDock Managed Copy"'),''),
        COALESCE(json_extract(raw,'$.Size'),'')
        FROM tracks ORDER BY track_id LIMIT 200001"#)?.run(&[],5)?;
    if rows.len()>crate::media_map::MAX_MAPPING_TRACKS{return Err("Location review limited to 200,000 tracks".into())}
    let bounded=|s:&str|if s.len()>8192{format!("[oversized path: {} bytes, SHA256 {}]",s.len(),raw_sha(&json!(s)))}else{s.to_owned()};
    Ok(rows.into_iter().map(|r|crate::media_map::LocationInput{
        id:r[0].clone(),removed:removed.contains(&r[0]),source:bounded(if r[2].is_empty(){&r[1]}else{&r[2]}),current:bounded(&r[1]),
        protected:r[3]=="1"||(legacy_managed&&r[3].is_empty()&&!r[2].is_empty()),expected_size:r[4].parse::<u64>().ok().filter(|v|*v>0),
    }).collect())
}
fn location_plan(db:&Db,identity:(u64,u64),rules:&[crate::media_map::Rule],cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<crate::media_map::MappingPlan,String>{
    let pid=library_id(db)?;if pid.is_empty(){return Err("Catalog identity missing".into())}
    crate::media_map::analyze(location_inputs(db)?,rules,&format!("{pid}:{}:{}",identity.0,identity.1),cancel,progress)
}
pub fn preview_location_mapping(path:&Path,rules:&[crate::media_map::Rule],cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<Value,String>{
    let identity=location_catalog_identity(path)?;let db=Db::open(path,1|0x01000000)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let plan=location_plan(&db,identity,rules,cancel,progress)?;
    if location_catalog_identity(path)?!=identity{return Err("Catalog replaced; review again".into())}
    db.exec("COMMIT")?;Ok(plan.report)
}
/// Export complete, freshly recalculated report only when it matches the user
/// approved preview token. No overwrite; JSON is local and contains paths.
pub fn export_location_report(path:&Path,rules:&[crate::media_map::Rule],token:&str,destination:&Path,cancel:&std::sync::atomic::AtomicBool,progress:impl FnMut(usize,usize))->Result<usize,String>{
    use std::{io::{BufWriter,Write},os::unix::fs::OpenOptionsExt,sync::atomic::Ordering};
    let identity=location_catalog_identity(path)?;let db=Db::open(path,1|0x01000000)?;verify_catalog(&db)?;db.exec("BEGIN")?;
    let plan=location_plan(&db,identity,rules,cancel,progress)?;
    if plan.token!=token||location_catalog_identity(path)?!=identity{return Err("Location review changed; preview again".into())}
    db.exec("COMMIT")?;
    let count=plan.rows.len();
    #[derive(serde::Serialize)]
    struct Export<'a>{summary:&'a Value,rules:&'a [crate::media_map::Rule],rows:&'a [crate::media_map::LocationRow]}
    let value=Export{summary:&plan.report,rules,rows:&plan.rows};
    let parent=destination.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut stage=None;
    for n in 0..100{
        let p=parent.join(format!(".rockdock-location-report-{}-{n}.tmp",std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&p){
            Ok(f)=>{stage=Some((p,f));break}
            Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(e)=>return Err(e.to_string()),
        }
    }
    let (stage,file)=stage.ok_or("Unable to stage private report")?;
    let m=file.metadata().map_err(|e|e.to_string())?;
    let stage_identity=(m.dev(),m.ino());
    let owned=||location_catalog_identity(&stage).ok()==Some(stage_identity);
    let result=(||->Result<(),String>{
        let mut w=BufWriter::new(file);
        serde_json::to_writer_pretty(&mut w,&value).map_err(|e|e.to_string())?;
        w.write_all(b"\n").map_err(|e|e.to_string())?;w.flush().map_err(|e|e.to_string())?;
        w.get_ref().sync_all().map_err(|e|e.to_string())?;drop(w);
        if cancel.load(Ordering::Relaxed){return Err("Report cancelled".into())}
        if !owned(){return Err("Temporary report path replaced".into())}
        fs::hard_link(&stage,destination).map_err(|e|format!("New report destination must not exist: {e}"))?;
        Ok(())
    })();
    if owned(){let _=fs::remove_file(&stage);}result?;
    Ok(count)
}
/// Explicit association of existing regular local files only. Recompute
/// presence/collisions and token under the transaction; no source file is read
/// or altered, and raw original paths remain in the copied catalog.
pub fn apply_location_mapping(path:&Path,rules:&[crate::media_map::Rule],token:&str,allow_replacing_existing:bool,cancel:&std::sync::atomic::AtomicBool,mut progress:impl FnMut(usize,usize))->Result<Value,String>{
    use std::sync::atomic::Ordering;
    let identity=location_catalog_identity(path)?;let db=Db::open(path,2|0x01000000)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    let plan=location_plan(&db,identity,rules,cancel,&mut progress)?;
    if plan.token!=token||location_catalog_identity(path)?!=identity{return Err("Location preview expired; review again".into())}
    if plan.report["can_apply"]!=true{return Err("No eligible associations, or ambiguous/colliding rules; nothing changed".into())}
    if plan.report["replacing_existing"].as_u64().unwrap_or(0)>0&&!allow_replacing_existing{return Err("Existing local references would be changed; confirm explicitly".into())}
    db.exec("CREATE TABLE IF NOT EXISTS location_mapping_batches(id INTEGER PRIMARY KEY AUTOINCREMENT)")?;
    db.exec("CREATE TABLE IF NOT EXISTS location_mapping_changes(batch INTEGER NOT NULL,track_id TEXT NOT NULL,prior TEXT NOT NULL,after TEXT NOT NULL,PRIMARY KEY(batch,track_id))")?;
    db.exec("INSERT INTO location_mapping_batches DEFAULT VALUES")?;
    let batch=db.prepare("SELECT last_insert_rowid()")?.run(&[],1)?.first().and_then(|r|r.first()).cloned().ok_or("Missing association batch")?;
    let mut count=0usize;
    for row in plan.rows.iter().filter(|r|r.status=="mapped_exists"){
        if cancel.load(Ordering::Relaxed){return Err("Association cancelled; catalog unchanged".into())}
        let mut raw=metadata_raw(&db,&row.id)?;
        let prior=location_fields(&raw)?;
        crate::media_map::apply_row(&mut raw,row)?;
        let after=location_fields(&raw)?;
        db.prepare("INSERT INTO location_mapping_changes VALUES(?,?,?,?)")?.run(&[&batch,&row.id,&prior.to_string(),&after.to_string()],0)?;
        // Only location-related metadata is replaced. All other fields,
        // identity, playlist order and media files are untouched.
        db.prepare("UPDATE tracks SET raw=? WHERE track_id=?")?.run(&[&raw.to_string(),&row.id],0)?;
        count+=1;
    }
    // Revalidate all proposed files once more at the commit boundary.
    for row in plan.rows.iter().filter(|r|r.status=="mapped_exists"){
        if cancel.load(Ordering::Relaxed){return Err("Association cancelled; no commit".into())}
        crate::media_map::verify_target(row)?;
    }
    if cancel.load(Ordering::Relaxed)||location_catalog_identity(path)?!=identity{return Err("Association cancelled/catalog replaced; no commit".into())}
    db.exec("COMMIT")?;
    Ok(json!({"updated":count,"untouched":plan.rows.len()-count,"source_media_read":false,"source_media_written":false,"undo_batch":batch}))
}
const LOCATION_FIELDS:&[&str]=&["Location","RockDock Original Location","RockDock Source Fingerprint","RockDock Managed Copy"];
fn location_fields(raw:&Value)->Result<Value,String>{
    let raw=raw.as_object().ok_or("Invalid track metadata")?;
    let mut result=serde_json::Map::new();for key in LOCATION_FIELDS{if let Some(v)=raw.get(*key){result.insert((*key).into(),v.clone());}}
    Ok(Value::Object(result))
}
fn latest_location_batch(db:&Db)->Result<Option<(String,usize)>,String>{
    if db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='location_mapping_batches'")?.run(&[],1)?.is_empty(){return Ok(None)}
    let rows=db.prepare("SELECT b.id,COUNT(c.track_id) FROM location_mapping_batches b JOIN location_mapping_changes c ON c.batch=b.id GROUP BY b.id ORDER BY b.id DESC LIMIT 1")?.run(&[],2)?;
    match rows.first(){None=>Ok(None),Some(r)=>Ok(Some((r[0].clone(),r[1].parse().map_err(|_|"Invalid association batch count")?)))}
}
pub fn last_location_mapping(path:&Path)->Result<Value,String>{
    let db=Db::open(path,1|0x01000000)?;verify_catalog(&db)?;
    Ok(match latest_location_batch(&db)?{Some((id,count))=>json!({"batch":id,"count":count}),None=>Value::Null})
}
/// Undo the explicitly selected last association, not arbitrary historic
/// metadata edits. Compare only path fields, preserving newer title/ratings
/// etc. Fail closed if another operation altered any current path.
pub fn undo_location_mapping(path:&Path,expected_batch:&str,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    use std::sync::atomic::Ordering;
    let identity=location_catalog_identity(path)?;
    let db=Db::open(path,2|0x01000000)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    let Some((batch,count))=latest_location_batch(&db)?else{return Err("No local association to undo".into())};
    if batch!=expected_batch||count>crate::media_map::MAX_MAPPING_TRACKS{return Err("Last association changed; review first".into())}
    let rows=db.prepare("SELECT track_id,prior,after FROM location_mapping_changes WHERE batch=? ORDER BY track_id")?.run(&[&batch],3)?;
    if rows.len()!=count{return Err("Incomplete association history".into())}
    for r in rows{
        if cancel.load(Ordering::Relaxed){return Err("Undo cancelled; catalog unchanged".into())}
        let mut raw=metadata_raw(&db,&r[0])?;
        let prior:Value=serde_json::from_str(&r[1]).map_err(|e|e.to_string())?;
        let after:Value=serde_json::from_str(&r[2]).map_err(|e|e.to_string())?;
        if location_fields(&raw)?!=after{return Err("A reference changed after this association; undo blocked".into())}
        let obj=raw.as_object_mut().ok_or("Invalid track metadata")?;
        let old=prior.as_object().ok_or("Invalid association history")?;
        if old.keys().any(|k|!LOCATION_FIELDS.contains(&k.as_str())){return Err("Invalid path fields in association history".into())}
        for key in LOCATION_FIELDS{obj.remove(*key);if let Some(v)=old.get(*key){obj.insert((*key).into(),v.clone());}}
        db.prepare("UPDATE tracks SET raw=? WHERE track_id=?")?.run(&[&raw.to_string(),&r[0]],0)?;
    }
    if cancel.load(Ordering::Relaxed)||location_catalog_identity(path)?!=identity{return Err("Undo cancelled/catalog replaced; no commit".into())}
    db.prepare("DELETE FROM location_mapping_changes WHERE batch=?")?.run(&[&batch],0)?;
    db.prepare("DELETE FROM location_mapping_batches WHERE id=?")?.run(&[&batch],0)?;
    db.exec("COMMIT")?;Ok(json!({"restored":count,"source_media_read":false,"source_media_written":false}))
}

pub fn reference_snapshot(path:&Path)->Result<ReferenceSnapshot,String>{
    use std::collections::HashMap;
    let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if !meta.is_file()||meta.file_type().is_symlink(){return Err("Choose the real local catalog file".into())}
    let db=Db::open(path,1|0x01000000)?;
    verify_catalog(&db)?;db.exec("BEGIN")?;
    let library=library_id(&db)?;
    let mut paths=HashMap::<std::path::PathBuf,crate::folder::KnownMedia>::new();
    let metadata=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'")?.run(&[],1)?;
    let raw_meta:Value=serde_json::from_str(metadata.first().and_then(|r|r.first()).ok_or("Missing library metadata")?).map_err(|e|e.to_string())?;
    let legacy_managed=raw_meta["RockDock File Mode"]=="copy-organized";
    let rows=db.prepare(r#"SELECT COALESCE(json_extract(raw,'$."Location"'),''),
        json_extract(raw,'$."RockDock Source Fingerprint"'),json_extract(raw,'$.Size'),
        COALESCE(json_extract(raw,'$."RockDock Original Location"'),''),
        json_extract(raw,'$."RockDock Original Source Fingerprint"'),COALESCE(json_extract(raw,'$."RockDock Managed Copy"'),'') FROM tracks"#)?.run(&[],6)?;
    let mut add=|uri:&str,fp:&str,size:&str|{
        if let Ok(p)=decode_local_file_uri(uri){
            let v=crate::folder::KnownMedia{fingerprint:serde_json::from_str(fp).ok(),size:size.parse().ok()};
            if let Some(old)=paths.get_mut(&p){if old!=&v{old.fingerprint=None;if old.size!=v.size{old.size=None}}}
            else{paths.insert(p,v);}
        }
    };
    for r in rows{
        add(&r[0],&r[1],&r[2]);
        // Legacy managed libraries stored only copy's fingerprint. Preserve
        // original path as an unverified duplicate (never assume its stat
        // matches the copy). Windows path-remap provenance is not managed.
        if r[5]=="1"||(legacy_managed&&r[5].is_empty()){add(&r[3],&r[4],&r[2]);}
    }
    db.exec("COMMIT")?;
    let after=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
    if (meta.dev(),meta.ino())!=(after.dev(),after.ino())||after.file_type().is_symlink(){return Err("Catalog replaced during reference snapshot".into())}
    Ok(ReferenceSnapshot{paths,dev:meta.dev(),ino:meta.ino(),library})
}
pub fn append_media_references_checked(path:&Path,scan:&Value,cancel:&std::sync::atomic::AtomicBool,snapshot:&ReferenceSnapshot)->Result<Value,String>{
    append_media_references_impl(path,scan,cancel,Some(snapshot),false,||Ok(()))
}
pub fn append_media_references(path:&Path,scan:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
    append_media_references_impl(path,scan,cancel,None,false,||Ok(()))
}
/// Managed append stages and verifies files before the SQLite transaction,
/// publishes exclusively new batch only after all database validation, then
/// commits. Caller owns cleanup/recovery if COMMIT fails after publication.
pub(crate) fn append_managed_references_checked(path:&Path,scan:&Value,cancel:&std::sync::atomic::AtomicBool,snapshot:&ReferenceSnapshot,publish:impl FnOnce()->Result<(),String>)->Result<Value,String>{
    append_media_references_impl(path,scan,cancel,Some(snapshot),true,publish)
}
fn append_media_references_impl(
    path:&Path,scan:&Value,cancel:&std::sync::atomic::AtomicBool,snapshot:Option<&ReferenceSnapshot>,strict_new:bool,publish:impl FnOnce()->Result<(),String>,
)->Result<Value,String>{
    use sha2::{Digest, Sha256};
    use std::collections::HashSet;
    use std::sync::atomic::Ordering;
    let check = || {
        if cancel.load(Ordering::Relaxed) {
            Err("Ajout annulé; catalogue intact".to_owned())
        } else {
            Ok(())
        }
    };
    check()?;
    let new = scan["Tracks"].as_object().ok_or("Missing scanned tracks")?;
    if new.len() > 100_000 {
        return Err("Import too large".into());
    }
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err("Choose the real local catalog file".into());
    }
    if snapshot.is_some_and(|s|(s.dev,s.ino)!=(meta.dev(),meta.ino())){return Err("Catalog replaced during scan; retry".into())}
    let db = Db::open(path, 2 | 0x01000000)?;
    verify_catalog(&db)?;
    db.exec("BEGIN IMMEDIATE")?;
    let lib = library_id(&db)?;
    if let Some(s)=snapshot{
        let after=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
        if after.file_type().is_symlink()||(s.dev,s.ino)!=(after.dev(),after.ino())||s.library!=lib{return Err("Catalog replaced during scan; retry".into())}
    }
    let library_rows=db.prepare("SELECT value FROM metadata WHERE key='library_metadata'")?.run(&[],1)?;
    let library_meta:Value=serde_json::from_str(library_rows.first().and_then(|r|r.first()).ok_or("Missing library metadata")?).map_err(|e|e.to_string())?;
    let legacy_managed=library_meta["RockDock File Mode"]=="copy-organized";
    let rows = db
        .prepare(r#"SELECT track_id,persistent_id,COALESCE(json_extract(raw,'$."Location"'),''),
        COALESCE(json_extract(raw,'$."RockDock Original Location"'),''),COALESCE(json_extract(raw,'$."RockDock Managed Copy"'),'') FROM tracks"#)?
        .run(&[], 5)?;
    let mut locations = HashSet::new();
    let mut ids = HashSet::new();
    let mut max = 0u64;
    for r in &rows {
        check()?;
        let id = r[0].parse::<u64>().map_err(|_| "Non-numeric track ID")?;
        max = max.max(id);
        ids.insert(r[1].to_ascii_uppercase());
        if let Ok(p)=decode_local_file_uri(&r[2]){locations.insert(p);}
        if r[4]=="1"||(legacy_managed&&r[4].is_empty()){if let Ok(p)=decode_local_file_uri(&r[3]){locations.insert(p);}}
    }
    if let Some(s)=snapshot{
        if s.paths.keys().any(|p|!locations.contains(p)){return Err("Existing references changed during scan; retry".into())}
    }
    let mut masters = Vec::new();
    for row in db
        .prepare("SELECT ordinal,raw FROM playlists")?
        .run(&[], 2)?
    {
        let raw: Value = serde_json::from_str(&row[1]).map_err(|e| e.to_string())?;
        if raw["Master"] == true {
            let members = raw["Playlist Items"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let actual = db
                .prepare("SELECT count(*) FROM playlist_items WHERE playlist_ordinal=?")?
                .run(&[&row[0]], 1)?[0][0]
                .parse::<usize>()
                .map_err(|_| "Invalid master membership")?;
            if actual != members.len() {
                return Err("Master playlist metadata differs; no append".into());
            }
            masters.push((row[0].clone(), raw, members));
        }
    }
    let search_available=has_search_text(&db)?;
    let mut added = 0usize;
    let mut duplicates = 0usize;
    for raw in new.values() {
        check()?;
        let loc = decode_local_file_uri(
            raw["Location"]
                .as_str()
                .ok_or("Missing local source path")?,
        )?;
        let original=if raw["RockDock Managed Copy"]==true{Some(decode_local_file_uri(raw["RockDock Original Location"].as_str().ok_or("Missing managed copy provenance")?)?)}else{None};
        if locations.contains(&loc)||original.as_ref().is_some_and(|p|locations.contains(p)){
            if strict_new{return Err("A source or destination was added during copy; no batch committed, retry".into())}
            duplicates+=1;continue
        }
        locations.insert(loc.clone());
        if let Some(p)=&original{locations.insert(p.clone());}
        max = max
            .checked_add(1)
            .filter(|n| *n <= i64::MAX as u64)
            .ok_or("Track ID limit")?;
        let mut hash = Sha256::new();
        hash.update(b"rockdock-catalog-add-v1");
        hash.update([0]);
        hash.update(lib.as_bytes());
        hash.update([0]);
        hash.update(original.as_ref().unwrap_or(&loc).as_os_str().as_bytes());
        let pid = format!("{:X}", hash.finalize())[..16].to_owned();
        if !ids.insert(pid.clone()) {
            return Err("Persistent ID collision; addition aborted".into());
        }
        let mut record = raw.clone();
        let object = record.as_object_mut().ok_or("Invalid track metadata")?;
        object.insert("Track ID".into(), json!(max));
        object.insert("Persistent ID".into(), json!(pid));
        let title = text(&record, "Name");
        let artist = text(&record, "Artist");
        let album = text(&record, "Album");
        let mut cols=vec![max.to_string(),pid.clone(),title.clone(),artist.clone(),album.clone(),sort_text(&record,"Sort Name",&title),sort_text(&record,"Sort Artist",&artist),sort_text(&record,"Sort Album",&album),record.to_string()];
        let sql=if search_available{cols.push(searchable_text(&record));"INSERT INTO tracks(track_id,persistent_id,title,artist,album,sort_title,sort_artist,sort_album,raw,search_text) VALUES(?,?,?,?,?,?,?,?,?,?)"}else{"INSERT INTO tracks(track_id,persistent_id,title,artist,album,sort_title,sort_artist,sort_album,raw) VALUES(?,?,?,?,?,?,?,?,?)"};
        db.prepare(sql)?.run(&sql_args(&cols),0)?;
        for (ord, _, members) in &mut masters {
            let item = json!({"Track ID":max});
            db.prepare("INSERT INTO playlist_items VALUES(?,?,?,?)")?
                .run(
                    &[
                        ord,
                        &members.len().to_string(),
                        &max.to_string(),
                        &item.to_string(),
                    ],
                    0,
                )?;
            members.push(item);
        }
        added += 1;
    }
    for (ord, mut raw, members) in masters {
        raw["Playlist Items"] = Value::Array(members);
        db.prepare("UPDATE playlists SET raw=? WHERE ordinal=?")?
            .run(&[&raw.to_string(), &ord], 0)?;
    }
    let count = rows
        .len()
        .checked_add(added)
        .ok_or("Track count overflow")?;
    db.prepare("UPDATE metadata SET value=? WHERE key='track_count'")?
        .run(&[&count.to_string()], 0)?;
    let active_count=count.checked_sub(removed_ids(&db)?.len()).ok_or("Invalid active track count")?;
    check()?;
    publish()?; // commit boundary; no cancellation after publication
    db.exec("COMMIT")?;
    Ok(json!({"added":added,"duplicates":duplicates,"library_count":active_count}))
}

/// Bounded iTunes-style artist detail: album groups and representative local
/// art, with tracks in disc/track order. No media bytes read by this query.
pub fn artist_detail(
    path: &Path,
    artist: &str,
    offset: usize,
    limit: usize,
) -> Result<Value, String> {
    artist_detail_scoped(path,artist,offset,limit,false)
}
pub fn artist_detail_scoped(path:&Path,artist:&str,offset:usize,limit:usize,music_only:bool)->Result<Value,String>{
    let mut tracks = sorted_tracks(
        path,
        None,
        Some((if music_only{"music-artists"}else{"artists"}, artist, "")),
        false,
        &ColumnFilters::default(),
        "default",
        false,
        limit,
        offset,
        "",
    )?;
    let db = Db::open(path, 1)?;
    verify_catalog(&db)?;
    let mut condition=active_clause(&db,"t.track_id")?;
    if music_only{condition.push_str(&format!(" AND ({})='music'",crate::media_categories::sql_expression()));}
    let grouped=format!("FROM tracks t WHERE artist=? AND {condition} GROUP BY album");
    let album_count=count_sql(&db,&format!("SELECT COUNT(*) FROM (SELECT album {grouped})"),&[artist.to_owned()])?;
    // Large artist detail uses its virtual track rows with an album column.
    // No full album metadata array needs to cross the UI boundary.
    let groups=if tracks["library_count"].as_u64().unwrap_or(0)>500{vec![]}else{db.prepare(&format!("SELECT album,count(*),MIN(track_id) {grouped} ORDER BY lower(album)"))?.run(&[artist],3)?};
    let albums=groups.into_iter().map(|r|json!({"album":r[0],"count":r[1].parse::<usize>().unwrap_or(0),"representative":r[2]})).collect::<Vec<_>>();
    tracks["artist"] = json!(artist);
    tracks["album_count"] = json!(album_count);
    tracks["albums"] = json!(albums);
    Ok(tracks)
}

#[cfg(test)]
mod legacy_folder_schema_tests{
    use super::*;
    #[test]
    fn legacy_local_revision_schema_read_then_additive_folder_migration(){
        let dir=std::env::temp_dir().join(format!("rockdock-legacy-folder-schema-{}",std::process::id()));fs::create_dir(&dir).unwrap();
        let path=dir.join("old.sqlite");
        build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Fictional"}}}),&path).unwrap();
        let db=Db::open(&path,2).unwrap();
        db.exec("CREATE TABLE local_playlist_versions(id INTEGER NOT NULL,revision INTEGER NOT NULL,name TEXT NOT NULL,deleted INTEGER NOT NULL,items TEXT NOT NULL,PRIMARY KEY(id,revision))").unwrap();
        db.prepare("INSERT INTO local_playlist_versions VALUES(1,1,?,0,?)").unwrap().run(&["Old list","[\"1\"]"],0).unwrap();drop(db);
        let old=playlists(&path).unwrap();assert_eq!(old[0]["name"],"Old list");assert_eq!(old[0]["folder"],false);
        let old_pid=old[0]["persistent_id"].as_str().unwrap().to_owned();
        let folder=create_local_folder(&path,"New folder","").unwrap();
        let lists=playlists(&path).unwrap();let parent=lists.as_array().unwrap().iter().find(|p|p["ordinal"]==folder.to_string()).unwrap()["persistent_id"].as_str().unwrap().to_owned();
        edit_playlist(&path,LOCAL_PLAYLIST_OFFSET+1,PlaylistEdit::MoveInto(parent.clone())).unwrap();
        let updated=playlists(&path).unwrap();assert_eq!(updated[0]["persistent_id"],old_pid);assert_eq!(updated[0]["parent_id"],parent);
        let db=Db::open(&path,1).unwrap();let columns=local_columns(&db).unwrap();assert_eq!(columns,(true,true,true));
        let old=local_read(&db,1,Some(1)).unwrap();assert_eq!(old.name,"Old list");assert!(old.parent_id.is_empty());assert!(!old.folder);drop(db);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod legacy_search_tests{
    use super::*;
    #[test]
    fn legacy_schema_unicode_search_is_read_only_and_editable(){
        let d=std::env::temp_dir().join(format!("rockdock-legacy-search-{}",std::process::id()));fs::create_dir(&d).unwrap();let path=d.join("catalog.sqlite");
        build_catalog(&json!({"Tracks":{"1":{"Track ID":1,"Name":"Étoile","Sort Name":"Star","Artist":"Émile","Composer":"Léna"}}}),&path).unwrap();
        {let db=Db::open(&path,2).unwrap();db.exec("ALTER TABLE tracks DROP COLUMN search_text").unwrap();}
        let original=fs::read(&path).unwrap();
        assert_eq!(page(&path,100,0,"ÉTOILE LÉNA").unwrap()["library_count"],1);
        assert_eq!(page(&path,100,0,"star ÉMILE").unwrap()["library_count"],1);
        assert_eq!(page(&path,100,0,"No match").unwrap()["library_count"],0);
        assert_eq!(fs::read(&path).unwrap(),original);
        edit_track_metadata(&path,&["1".into()],&json!({"Name":"Lumière"})).unwrap();
        assert_eq!(page(&path,100,0,"LUMIÈRE").unwrap()["library_count"],1);
        let before=fs::read(&path).unwrap();let cancel=std::sync::atomic::AtomicBool::new(false);
        assert!(optimize_catalog_search(&path,&cancel,|_,_|cancel.store(true,std::sync::atomic::Ordering::Relaxed)).is_err());
        assert_eq!(fs::read(&path).unwrap(),before);
        cancel.store(false,std::sync::atomic::Ordering::Relaxed);
        let old_export=export_library(&path).unwrap();
        let report=optimize_catalog_search(&path,&cancel,|_,_|{}).unwrap();assert_eq!(report["new_search_records"],1);
        assert_eq!(export_library(&path).unwrap(),old_export);
        assert_eq!(page(&path,100,0,"LUMIÈRE").unwrap()["library_count"],1);
        assert_eq!(optimize_catalog_search(&path,&cancel,|_,_|{}).unwrap()["already_indexed"],true);
        fs::remove_dir_all(d).unwrap();
    }
}

#[cfg(test)]
mod location_association_undo_tests{
    use super::*;
    #[test]
    fn changed_current_location_blocks_entire_undo(){
        let d=std::env::temp_dir().join(format!("rockdock-undo-location-conflict-{}",std::process::id()));fs::create_dir(&d).unwrap();
        let media=d.join("media");fs::create_dir(&media).unwrap();fs::write(media.join("a.wav"),b"sentinel").unwrap();fs::write(media.join("b.wav"),b"sentinel").unwrap();
        let path=d.join("catalog.sqlite");
        build_catalog(&json!({"Library Persistent ID":"1234567890ABCDFF","Tracks":{
            "1":{"Track ID":1,"Name":"A","Location":"C:/Music/a.wav"},
            "2":{"Track ID":2,"Name":"B","Location":"C:/Music/b.wav"}}}),&path).unwrap();
        let rule=crate::media_map::Rule{source:"C:/Music".into(),destination:media.clone()};
        let cancel=std::sync::atomic::AtomicBool::new(false);
        let plan=preview_location_mapping(&path,&[rule.clone()],&cancel,|_,_|{}).unwrap();
        let result=apply_location_mapping(&path,&[rule],plan["token"].as_str().unwrap(),false,&cancel,|_,_|{}).unwrap();
        let batch=result["undo_batch"].as_str().unwrap();
        // Simulate an independent catalog writer after the planned association.
        let db=Db::open(&path,2).unwrap();let mut second=metadata_raw(&db,"2").unwrap();
        second["Location"]=json!("file:///fictional-external-change.wav");
        db.prepare("UPDATE tracks SET raw=? WHERE track_id=?").unwrap().run(&[&second.to_string(),"2"],0).unwrap();drop(db);
        let first=track_metadata(&path,"1").unwrap();
        assert!(undo_location_mapping(&path,batch,&cancel).is_err());
        assert_eq!(track_metadata(&path,"1").unwrap(),first);
        assert_eq!(track_metadata(&path,"2").unwrap(),second);
        assert_eq!(last_location_mapping(&path).unwrap()["batch"],batch);
        assert_eq!(fs::read(media.join("a.wav")).unwrap(),b"sentinel");
        fs::remove_dir_all(d).unwrap();
    }
}

// Local recommendation index and optional bounded cache. The cache contains
// only publicly available recording IDs/scores and timestamps, not media or
// listen history. Old schema-compatible catalog readers ignore these tables.
pub(crate) fn recommendation_tracks(path:&Path)->Result<Vec<crate::recommendations::Track>,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    let _budget=db.restrict_snapshot();
    let rows=db.prepare(&format!(r#"SELECT t.track_id,t.persistent_id,t.title,t.artist,t.album,
        COALESCE(json_extract(t.raw,'$.Genre'),''),
        COALESCE(json_extract(t.raw,'$.Year'),''),
        COALESCE(json_extract(t.raw,'$."Total Time"'),0),
        COALESCE(json_extract(t.raw,'$."MusicBrainz Recording ID"'),''),
        COALESCE(json_extract(t.raw,'$.Location'),'')
        FROM tracks t WHERE {} LIMIT 200001"#,active_clause(&db,"t.track_id")?))?.run(&[],10)?;
    if rows.len()>200000{return Err("Bibliothèque de plus de 200 000 pistes : aperçu trop volumineux".into())}
    Ok(rows.into_iter().filter_map(|r|{
        let [id,pid,title,artist,album,genre,year,duration,recording_mbid,uri]:[String;10]=r.try_into().ok()?;
        Some(crate::recommendations::Track{id,pid,title,artist,album,genre,year,duration_ms:duration.parse().unwrap_or(0),recording_mbid:crate::recommendations::mbid(&recording_mbid),uri})
    }).collect())
}
fn recommendation_table(db:&Db,table:&str)->Result<bool,String>{
    Ok(!db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name=?")?.run(&[table],1)?.is_empty())
}
pub(crate) fn recommendation_cache(path:&Path,seed:&str)->Result<Option<(u64,Vec<crate::recommendations::Similar>)>,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    if !recommendation_table(&db,"recommendation_cache")?{return Ok(None)}
    let rows=db.prepare("SELECT fetched_at,payload FROM recommendation_cache WHERE seed=?")?.run(&[seed],2)?;
    let Some(row)=rows.first()else{return Ok(None)};
    if row[1].len()>128*1024{return Ok(None)}
    let Some(date)=row[0].parse().ok()else{return Ok(None)};
    let Some(values)=serde_json::from_str::<Vec<crate::recommendations::Similar>>(&row[1]).ok()else{return Ok(None)};
    if values.len()>100||values.iter().any(|v|crate::recommendations::mbid(&v.recording_mbid).as_deref()!=Some(&v.recording_mbid)||v.score==0){return Ok(None)}
    Ok(Some((date,values)))
}
pub(crate) fn store_recommendation_cache(path:&Path,seed:&str,when:u64,values:&[crate::recommendations::Similar])->Result<(),String>{
    let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    let result=(||{
        db.exec("CREATE TABLE IF NOT EXISTS recommendation_cache(seed TEXT PRIMARY KEY,fetched_at INTEGER NOT NULL,payload TEXT NOT NULL)")?;
        let payload=serde_json::to_string(values).map_err(|e|e.to_string())?;
        db.prepare("INSERT INTO recommendation_cache(seed,fetched_at,payload) VALUES(?,?,?) ON CONFLICT(seed) DO UPDATE SET fetched_at=excluded.fetched_at,payload=excluded.payload")?.run(&[seed,&when.to_string(),&payload],0)?;
        db.exec("DELETE FROM recommendation_cache WHERE seed IN (SELECT seed FROM recommendation_cache ORDER BY fetched_at DESC,seed LIMIT -1 OFFSET 1000)")?;
        Ok(())
    })();
    match result{Ok(())=>db.exec("COMMIT"),Err(e)=>{let _=db.exec("ROLLBACK");Err(e)}}
}
pub(crate) fn recommendation_cooldown(path:&Path)->Result<u64,String>{
    let db=Db::open(path,1)?;verify_catalog(&db)?;
    if !recommendation_table(&db,"recommendation_rate_limit")?{return Ok(0)}
    Ok(db.prepare("SELECT not_before FROM recommendation_rate_limit WHERE id=1")?.run(&[],1)?.first().and_then(|r|r[0].parse().ok()).unwrap_or(0))
}
pub(crate) fn store_recommendation_cooldown(path:&Path,when:u64)->Result<(),String>{
    let db=Db::open(path,2)?;verify_catalog(&db)?;
    db.exec("CREATE TABLE IF NOT EXISTS recommendation_rate_limit(id INTEGER PRIMARY KEY CHECK(id=1),not_before INTEGER NOT NULL)")?;
    db.prepare("INSERT INTO recommendation_rate_limit(id,not_before) VALUES(1,?) ON CONFLICT(id) DO UPDATE SET not_before=MAX(not_before,excluded.not_before)")?.run(&[&when.to_string()],0)?;
    Ok(())
}

fn put_recommendation_info(db:&Db,id:usize,seed:&str,source:&str,limit:usize)->Result<(),String>{
    if !matches!(source,"local"|"cache"|"listenbrainz")||!matches!(limit,25|50|75|100){return Err("Invalid recommendation metadata".into())}
    db.exec("CREATE TABLE IF NOT EXISTS recommendation_playlists(local_id INTEGER PRIMARY KEY,seed_id TEXT NOT NULL,source TEXT NOT NULL,max_size INTEGER NOT NULL)")?;
    db.prepare("INSERT INTO recommendation_playlists(local_id,seed_id,source,max_size) VALUES(?,?,?,?) ON CONFLICT(local_id) DO UPDATE SET seed_id=excluded.seed_id,source=excluded.source,max_size=excluded.max_size")?
        .run(&[&id.to_string(),seed,source,&limit.to_string()],0)?;
    Ok(())
}
pub(crate) fn create_recommendation_local_playlist(path:&Path,name:&str,items:&[String],seed:&str,source:&str,limit:usize)->Result<usize,String>{
    if items.len()<2||items.len()>limit||items[0]!=seed||items.iter().collect::<std::collections::HashSet<_>>().len()!=items.len(){return Err("Invalid recommendations".into())}
    let name=valid_name(name)?;let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;ensure_local(&db)?;
    for track in items{ensure_track_active(&db,track)?}
    let id=allocate_local_id(&db)?;
    local_write(&db,id,&LocalPlaylist{name,items:items.to_vec(),revision:1,deleted:false,parent_id:String::new(),folder:false,smart_rules:None})?;
    put_recommendation_info(&db,id,seed,source,limit)?;
    db.exec("COMMIT")?;Ok(LOCAL_PLAYLIST_OFFSET+id)
}
/// Refresh is an undoable local revision; refuses concurrent edits or a
/// changed seed. No audio modification, automatic network query or silent loss.
pub fn refresh_recommendation_playlist(path:&Path,ordinal:usize,expected_revision:usize,report:&crate::recommendations::Report)->Result<(),String>{
    let id=ordinal.checked_sub(LOCAL_PLAYLIST_OFFSET).filter(|n|*n>0).ok_or("Not a local recommendation playlist")?;
    let items=report.items.iter().map(|t|t.id.clone()).collect::<Vec<_>>();
    if items.len()<2||items.len()>report.limit||items[0]!=report.seed_id||items.iter().collect::<std::collections::HashSet<_>>().len()!=items.len(){return Err("No valid recommendations to refresh".into())}
    for t in &items{media_uri(path,t)?;}
    let db=Db::open(path,2)?;verify_catalog(&db)?;db.exec("BEGIN IMMEDIATE")?;
    if !recommendation_table(&db,"recommendation_playlists")?{return Err("Not a recommendation playlist".into())}
    let rows=db.prepare("SELECT seed_id FROM recommendation_playlists WHERE local_id=?")?.run(&[&id.to_string()],1)?;
    if rows.first().and_then(|r|r.first())!=Some(&report.seed_id){return Err("Recommendation seed changed".into())}
    let mut p=local_read(&db,id,None)?;
    if p.deleted||p.folder||p.smart_rules.is_some()||p.revision!=expected_revision{return Err("Playlist changed; reload before refreshing".into())}
    for t in &items{ensure_track_active(&db,t)?}
    p.items=items;p.revision=p.revision.checked_add(1).ok_or("Revision limit exceeded")?;
    local_write(&db,id,&p)?;
    put_recommendation_info(&db,id,&report.seed_id,&report.source,report.limit)?;
    db.exec("COMMIT")
}

#[cfg(test)]
mod album_index_tests {
    use super::*;
    #[test]
    fn indexed_album_facets_match_legacy_read_only_catalog() {
        let d=std::env::temp_dir().join(format!("wapititune-album-index-{}",std::process::id()));
        fs::create_dir(&d).unwrap();
        let path=d.join("catalog.sqlite");
        let lib=json!({"Tracks":{
            "1":{"Track ID":1,"Artist":"Solo Z","Album Artist":"Collectif É","Album":"Compilation","Name":"Lune"},
            "2":{"Track ID":2,"Artist":"Solo A","Album Artist":"Collectif É","Album":"Compilation","Name":"Écho"},
            "3":{"Track ID":3,"Artist":"Étoile","Album Artist":"","Album":"Compilation","Name":"Nuit"},
            "4":{"Track ID":4,"Artist":"Étoile","Album":"Compilation","Name":"Jour"},
            "5":{"Track ID":5,"Name":"Inconnu"},
            "6":{"Track ID":6,"Artist":"Zed","Album":"À venir","Name":"Soleil"},
            "7":{"Track ID":7,"Artist":"Zed","Album":"Alpha","Name":"Soleil"}
        }});
        build_catalog(&lib,&path).unwrap();
        let db=Db::open(&path,1).unwrap();
        let plan=db.prepare(&format!("EXPLAIN QUERY PLAN SELECT album,{ALBUM_ARTIST_SQL},COUNT(*),MIN(track_id) FROM tracks t GROUP BY album,{ALBUM_ARTIST_SQL}")).unwrap().run(&[],4).unwrap();
        assert!(plan.iter().any(|row|row[3].contains("tracks_album_group")),"{plan:?}");
        drop(db);
        let indexed=facets(&path,"albums",100,0,"").unwrap();
        let pages=(facets(&path,"albums",2,2,"").unwrap(),facets(&path,"albums",2,500,"").unwrap(),facets(&path,"albums",100,0,"écho").unwrap());
        assert_eq!(indexed["count"],5);
        assert!(indexed["rows"].as_array().unwrap().iter().any(|v|v["name"]=="Inconnu"&&v["count"]=="1"));
        assert!(indexed["rows"].as_array().unwrap().iter().any(|v|v["secondary"]=="Collectif É"&&v["count"]=="2"));
        assert!(indexed["rows"].as_array().unwrap().iter().any(|v|v["secondary"]=="Étoile"&&v["count"]=="2"));
        let db=Db::open(&path,2).unwrap();db.exec("DROP INDEX tracks_album_group").unwrap();drop(db);
        let old_bytes=fs::read(&path).unwrap();
        assert_eq!(indexed,facets(&path,"albums",100,0,"").unwrap());
        assert_eq!(pages,(facets(&path,"albums",2,2,"").unwrap(),facets(&path,"albums",2,500,"").unwrap(),facets(&path,"albums",100,0,"écho").unwrap()));
        assert_eq!(old_bytes,fs::read(&path).unwrap());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    #[ignore="synthetic exact app album browse benchmark"]
    fn benchmark_album_group_index() {
        let d=std::env::temp_dir().join(format!("wapititune-album-bench-{}",std::process::id()));
        fs::create_dir(&d).unwrap();let path=d.join("catalog.sqlite");
        let mut tracks=serde_json::Map::new();
        for i in 1..=40_000u64{
            tracks.insert(i.to_string(),json!({"Track ID":i,"Name":format!("Fictional title {i}"),"Artist":format!("Artist {}",i%500),"Album":format!("Album {:04}",i%5000),"Album Artist":if i%2==1{format!("Artist {}",i%500)}else{String::new()},"Comments":"F".repeat(400)}));
        }
        build_catalog(&json!({"Tracks":tracks}),&path).unwrap();
        let measure=||{
            let expected=facets(&path,"albums",100,100,"").unwrap();let mut times=Vec::new();
            for _ in 0..9{
                let t=std::time::Instant::now();let actual=facets(&path,"albums",100,100,"").unwrap();times.push(t.elapsed().as_secs_f64()*1000.0);
                assert_eq!(actual,expected);
            }
            times.sort_by(f64::total_cmp);(times[4],expected)
        };
        let (indexed,a)=measure();
        let db=Db::open(&path,2).unwrap();db.exec("DROP INDEX tracks_album_group").unwrap();drop(db);
        let (baseline,b)=measure();assert_eq!(a,b);
        let db=Db::open(&path,2).unwrap();let t=std::time::Instant::now();ensure_search_indexes(&db).unwrap();let build=t.elapsed().as_secs_f64()*1000.0;drop(db);
        let (rebuilt,c)=measure();assert_eq!(a,c);
        println!("40k warm actual facets: baseline {baseline:.3} ms, indexed {indexed:.3} ms, rebuilt {rebuilt:.3} ms; index build {build:.3} ms");
        fs::remove_dir_all(d).unwrap();
    }
}
