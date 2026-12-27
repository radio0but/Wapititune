// SPDX-License-Identifier: AGPL-3.0-only
//! Local app preferences. No account, network or system settings.
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TableLayout {
    pub widths: std::collections::BTreeMap<String, u16>,
    pub hidden: std::collections::BTreeSet<String>,
    pub row_height: u16,
    pub order:Vec<String>,
}
const TABLE_COLUMNS:&[(&str,u16,bool)]=&[
    ("title",280,false),("duration",55,false),("artist",160,false),("album",150,false),
    ("genre",80,false),("year",60,false),("rating",75,false),("plays",65,false),
    ("track",65,true),("disc",65,true),("album_artist",160,true),("composer",160,true),
    ("grouping",140,true),("comments",210,true),("bpm",65,true),("date_added",110,true),
    ("last_played",110,true),("kind",150,true),("size",85,true),("bit_rate",90,true),("sample_rate",95,true)
];
impl Default for TableLayout {
    fn default()->Self{
        Self{
            widths:TABLE_COLUMNS.iter().map(|(key,width,_)|((*key).into(),*width)).collect(),
            hidden:TABLE_COLUMNS.iter().filter(|(_,_,hidden)|*hidden).map(|(key,_,_)|(*key).into()).collect(),
            row_height:22,order:TABLE_COLUMNS.iter().map(|(key,_,_)|(*key).into()).collect(),
        }
    }
}

impl TableLayout {
    /// Old preferences only know the original eight visible columns; add
    /// newly available ones hidden and append to the existing order.
    pub fn upgrade(&mut self){
        for (key,width,hidden) in TABLE_COLUMNS{
            if !self.widths.contains_key(*key){
                self.widths.insert((*key).into(),*width);
                if *hidden{self.hidden.insert((*key).into());}
            }
            if !self.order.iter().any(|v|v==key){self.order.push((*key).into())}
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let defaults = Self::default();
        if !(18..=38).contains(&self.row_height)
            || self.widths.len() != defaults.widths.len()
            || self
                .widths
                .iter()
                .any(|(k, v)| !defaults.widths.contains_key(k) || !(40..=600).contains(v))
            || self.hidden.contains("title")
            || self.hidden.iter().any(|k| !defaults.widths.contains_key(k))
            || self.order.len()!=defaults.order.len()
            || self.order.iter().collect::<std::collections::BTreeSet<_>>().len()!=defaults.order.len()
            || self.order.iter().any(|k|!defaults.widths.contains_key(k))
        {
            return Err("Disposition de colonnes invalide".into());
        }
        Ok(())
    }
}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct RecentLibrary {pub path:PathBuf,pub name:String}
fn valid_view_key(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn valid_library_name(name:&str)->bool{
    !name.trim().is_empty()&&name.chars().count()<=128&&!name.chars().any(char::is_control)
}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct PlaybackBookmark{pub catalog:PathBuf,pub track_id:String,pub identity:String,pub position_ms:u64}
/// Bounded persistent display choices. Section keys are app-defined, not
/// metadata, paths or arbitrary playlist IDs. Legacy playlist preferences
/// remain separate so changing a section never reorders a playlist.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(default,deny_unknown_fields)]
pub struct SectionView {
    pub mode:String,pub cover_size:u16,pub spacing:u16,pub sort:String,pub group:String,pub descending:bool,
}
impl Default for SectionView{
    fn default()->Self{Self{mode:"standard".into(),cover_size:186,spacing:24,sort:"title".into(),group:"none".into(),descending:false}}
}
impl SectionView{
    pub fn validate(&self,section:&str)->Result<(),String>{
        if !matches!(section,"tracks"|"music"|"recent"|"albums"|"artists"|"genres"|"composers"|"playlists")&&!crate::media_categories::is_view_category(section){return Err("Section inconnue".into())}
        let mode=match section{"albums"=>matches!(self.mode.as_str(),"standard"|"flow"),"music"|"tracks"|"recent"|"playlists"=>matches!(self.mode.as_str(),"standard"|"artwork-list"),_=>self.mode=="standard"};
        if !mode||!(80..=320).contains(&self.cover_size)||!(8..=48).contains(&self.spacing)||!matches!(self.sort.as_str(),"title"|"artist"|"year"|"count")||!matches!(self.group.as_str(),"none"|"artist"|"year") {return Err("Options d’affichage invalides".into())}
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub library_name: String,
    pub copy_files: bool,
    pub media_parent: PathBuf,
    pub media_name: String,
    pub last_catalog: Option<PathBuf>,
    pub recent_libraries:Vec<RecentLibrary>,
    pub volume: f64,
    pub table_layout: TableLayout,
    pub playlist_song_views:Vec<String>,
    pub section_views:std::collections::BTreeMap<String,SectionView>,
    pub section_table_layouts:std::collections::BTreeMap<String,TableLayout>,
    pub remember_playback:bool,
    pub ai_help_opt_in:bool,
    pub playback_bookmark:Option<PlaybackBookmark>,
}
impl Default for Settings {
    fn default() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let media_parent = ["Music", "Musique"]
            .iter()
            .map(|d| home.join(d))
            .find(|d| d.is_dir())
            .unwrap_or(home);
        Self {
            library_name: "Bibliothèque musicale".into(),
            copy_files: false,
            media_parent,
            media_name: "RockDock Media".into(),
            last_catalog: None,
            recent_libraries:vec![],
            volume: 0.65,
            table_layout: TableLayout::default(),
            playlist_song_views:vec![],section_views:Default::default(),section_table_layouts:Default::default(),remember_playback:false,ai_help_opt_in:false,playback_bookmark:None,
        }
    }
}
pub fn settings_path() -> Result<PathBuf, String> {
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or("No local config directory")?;
    Ok(root.join("rockdock/settings.json"))
}
impl Settings {
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut settings = Self::default();
        let bytes = match fs::read(path) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(settings),
            Err(e) => return Err(e.to_string()),
        };
        let value: Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("Invalid preferences: {e}"))?;
        if value["version"].as_u64() != Some(1) {
            return Err("Unsupported preferences version".into());
        }
        if let Some(v) = value["library_name"].as_str() {
            settings.library_name = v.to_owned();
        }
        if let Some(v) = value["copy_files"].as_bool() {
            settings.copy_files = v
        }
        if let Some(v) = value["media_parent"].as_str() {
            settings.media_parent = PathBuf::from(v);
        }
        if let Some(v) = value["media_name"].as_str() {
            settings.media_name = v.to_owned();
        }
        settings.last_catalog = value["last_catalog"].as_str().map(PathBuf::from);
        if let Some(recent)=value.get("recent_libraries"){
            settings.recent_libraries=serde_json::from_value(recent.clone()).map_err(|_|"Invalid recent libraries")?;
        }else if let Some(path)=settings.last_catalog.clone().filter(|p|p.is_absolute()){
            settings.recent_libraries.push(RecentLibrary{path,name:settings.library_name.clone()});
        }
        if let Some(v) = value["volume"].as_f64() {
            settings.volume = v.clamp(0.0, 1.0)
        }
        if !value["table_layout"].is_null() {
            settings.table_layout = serde_json::from_value(value["table_layout"].clone())
                .map_err(|_| "Invalid table layout")?;
            settings.table_layout.upgrade();
        }
        if let Some(v)=value.get("playlist_song_views"){settings.playlist_song_views=serde_json::from_value(v.clone()).map_err(|_|"Invalid playlist view preferences")?;}
        if let Some(v)=value.get("section_views"){settings.section_views=serde_json::from_value(v.clone()).map_err(|_|"Invalid section views")?;}
        if let Some(v)=value.get("section_table_layouts"){settings.section_table_layouts=serde_json::from_value(v.clone()).map_err(|_|"Invalid section tables")?;for layout in settings.section_table_layouts.values_mut(){layout.upgrade();}}
        settings.remember_playback=value["remember_playback"].as_bool().unwrap_or(false);
        settings.ai_help_opt_in=value["ai_help_opt_in"].as_bool().unwrap_or(false);
        if settings.remember_playback&&!value["playback_bookmark"].is_null(){settings.playback_bookmark=Some(serde_json::from_value(value["playback_bookmark"].clone()).map_err(|_|"Invalid playback bookmark")?)}
        settings.validate()?;
        Ok(settings)
    }
    pub fn validate(&self) -> Result<(), String> {
        if !valid_library_name(&self.library_name){return Err("Nom de bibliothèque invalide".into())}
        if self.recent_libraries.len()>12{return Err("Trop de bibliothèques récentes".into())}
        let mut paths=std::collections::BTreeSet::new();
        if self.recent_libraries.iter().any(|v|!v.path.is_absolute()||!valid_library_name(&v.name)||!paths.insert(&v.path)){
            return Err("Bibliothèques récentes invalides".into())
        }
        if self.media_name.trim().is_empty()
            || self.media_name == "."
            || self.media_name == ".."
            || self.media_name.contains(['/', '\\', '\0'])
            || self.media_name.chars().any(char::is_control)
        {
            return Err(
                "Le nom du dossier médias doit être un nom simple, sans séparateur.".into(),
            );
        }
        if self.copy_files && !self.media_parent.is_absolute() {
            return Err("Choisissez un dossier parent absolu pour les médias".into());
        }
        let mut view_keys=std::collections::BTreeSet::new();
        if self.playlist_song_views.len()>512||self.playlist_song_views.iter().any(|k|!valid_view_key(k)||!view_keys.insert(k)){return Err("Invalid playlist views".into())}
        if let Some(b)=&self.playback_bookmark{
            if !self.remember_playback||!b.catalog.is_absolute()||!valid_view_key(&b.identity)||b.track_id.parse::<u64>().is_err()||b.position_ms==0||b.position_ms>i32::MAX as u64{return Err("Invalid playback bookmark".into())}
        }
        if self.section_views.len()>16{return Err("Trop de préférences d’affichage".into())}
        for (section,view) in &self.section_views{view.validate(section)?;}
        if self.section_table_layouts.len()>16{return Err("Trop de dispositions de sections".into())}
        for (section,layout) in &self.section_table_layouts{SectionView::default().validate(section)?;layout.validate()?;}
        self.table_layout.validate()?;
        Ok(())
    }
    pub fn playlist_uses_song_view(&self,key:&str)->bool{self.playlist_song_views.iter().any(|v|v==key)}
    pub fn remember_playlist_view(&mut self,key:String,songs:bool)->Result<(),String>{
        if !valid_view_key(&key){return Err("Invalid playlist view identity".into())}
        self.playlist_song_views.retain(|v|v!=&key);
        if songs{self.playlist_song_views.insert(0,key);self.playlist_song_views.truncate(512)}
        Ok(())
    }
    pub fn remember_catalog(&mut self,path:PathBuf,name:String)->Result<(),String>{
        if !path.is_absolute()||!valid_library_name(&name){return Err("Nom ou chemin de bibliothèque invalide".into())}
        self.recent_libraries.retain(|p|p.path!=path);
        self.recent_libraries.insert(0,RecentLibrary{path:path.clone(),name:name.clone()});
        self.recent_libraries.truncate(12);
        self.last_catalog=Some(path);self.library_name=name;Ok(())
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let parent = path.parent().ok_or("Invalid settings path")?;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|e| e.to_string())?;
        // Refuse to overwrite corrupt/unknown settings instead of silently
        // discarding them. Existing valid app preferences may be replaced.
        if path.exists() {
            Self::load(path)?;
        }
        let value = json!({"version":1,"library_name":self.library_name,"copy_files":self.copy_files,"media_parent":self.media_parent.to_string_lossy(),
            "media_name":self.media_name,"last_catalog":self.last_catalog.as_ref().map(|p|p.to_string_lossy()),"recent_libraries":self.recent_libraries,"volume":self.volume,"table_layout":self.table_layout,"playlist_song_views":self.playlist_song_views,"section_views":self.section_views,"section_table_layouts":self.section_table_layouts,"remember_playback":self.remember_playback,"ai_help_opt_in":self.ai_help_opt_in,"playback_bookmark":self.playback_bookmark});
        let bytes = serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?;
        let mut temp = None;
        for n in 0..100 {
            let p = parent.join(format!(".settings-{}-{n}.tmp", std::process::id()));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&p)
            {
                Ok(f) => {
                    temp = Some((p, f));
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        let (p, mut f) = temp.ok_or("Unable to stage preferences")?;
        let result = (|| {
            f.write_all(&bytes).map_err(|e| e.to_string())?;
            f.sync_all().map_err(|e| e.to_string())?;
            drop(f);
            fs::rename(&p, path).map_err(|e| e.to_string())
        })();
        let _ = fs::remove_file(p);
        result
    }
}
