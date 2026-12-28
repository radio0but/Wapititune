// SPDX-License-Identifier: AGPL-3.0-only
//! Independent Qt bridge for Android mounted-folder planning and execution.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, status)]
        #[qproperty(QString, status_presentation, cxx_name="statusPresentation")]
        #[qproperty(QString, playlists)]
        #[qproperty(QString, report)]
        #[qproperty(bool, busy)]
        #[qproperty(i32, revision)]
        type AndroidFolderController = super::AndroidController;
        #[qinvokable]
        #[cxx_name="loadCatalog"]
        fn load_catalog(self:Pin<&mut Self>,path:&QString);
        #[qinvokable]
        #[cxx_name="tracksPage"]
        fn tracks_page(&self,query:&QString,offset:i32,selected:&QString)->QString;
        #[qinvokable]
        #[cxx_name="destinationHelp"]
        fn destination_help(&self,destination:&QString)->QString;
        #[qinvokable]
        #[cxx_name="preparePreview"]
        fn prepare_preview(self:Pin<&mut Self>,destination:&QString,selection:&QString);
        #[qinvokable]
        #[cxx_name="preparePortableExport"]
        fn prepare_portable_export(self:Pin<&mut Self>,destination:&QString,selection:&QString);
        #[qinvokable]
        #[cxx_name="applyPreview"]
        fn apply_preview(self:Pin<&mut Self>,token:&QString);
        #[qinvokable]
        fn cancel(self:Pin<&mut Self>);
        #[qinvokable]
        fn invalidate(self:Pin<&mut Self>);
        #[qinvokable]
        fn poll(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="smokeTarget"]
        fn smoke_target(&self)->QString;
        #[qinvokable]
        #[cxx_name="smokeTargetEmpty"]
        fn smoke_target_empty(&self)->bool;
    }
}
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString,QUrl};
use rockdock::android_sync as sync;
use std::{collections::BTreeSet,path::PathBuf,pin::Pin,sync::{mpsc,Arc,atomic::{AtomicBool,Ordering}},thread};
use serde_json::json;
#[derive(Default)]
pub struct AndroidController {
    status:QString,status_presentation:QString,playlists:QString,report:QString,busy:bool,revision:i32,
    catalog:PathBuf,tracks:Vec<sync::Track>,lists:Vec<sync::Playlist>,
    plan:Option<PendingPlan>,rx:Option<mpsc::Receiver<Result<Outcome,String>>>,cancel:Option<Arc<AtomicBool>>,
}
enum PendingPlan{Managed(sync::Plan),Portable(sync::PortablePlan)}
enum Outcome { Loaded(Vec<sync::Track>,Vec<sync::Playlist>), Preview(sync::Plan), Applied(sync::Preview),PortablePreview(sync::PortablePlan),PortableApplied(sync::PortablePreview) }
fn q(s:&str)->QString{QString::from(s)}
fn path(s:&QString)->PathBuf{let s=s.to_string();if s.starts_with("file:"){PathBuf::from(QUrl::from(s.as_str()).to_local_file().map(|s|s.to_string()).unwrap_or_default())}else{PathBuf::from(s)}}
fn chosen_folder(s:&QString)->Result<PathBuf,String>{
    match sync::destination_reference(&s.to_string())?{
        sync::DestinationReference::RawPath(path)|sync::DestinationReference::LocalFileUrl(path)=>Ok(path)
    }
}
fn report(p:&sync::Preview,applied:bool)->QString{
    q(&json!({"token":p.token,"destination":p.destination,"tracks":p.tracks,"playlists":p.playlists,"adds":p.adds,"updates":p.updates,"removes":p.removes,
        "unchanged":p.unchanged,"total_bytes":p.total_bytes,"changes":p.changes.iter().take(150).collect::<Vec<_>>(),"change_count":p.changes.len(),"applied":applied}).to_string())
}
fn portable_report(p:&sync::PortablePreview,applied:bool)->QString{
    let base=&p.preview;
    q(&json!({"token":base.token,"destination":base.destination,"tracks":base.tracks,"playlists":base.playlists,"adds":base.adds,"updates":0,"removes":0,
        "unchanged":0,"total_bytes":base.total_bytes,"changes":base.changes.iter().take(150).collect::<Vec<_>>(),"change_count":base.changes.len(),"applied":applied,
        "export_only":true,"export_directory":p.export_directory,"checksum_file":p.checksum_file,"manifest_file":p.manifest_file,"fat32_oversized_files":p.fat32_oversized_files}).to_string())
}
impl qobject::AndroidFolderController{
    fn set_local_status(mut self:Pin<&mut Self>,raw:QString){
        let presentation=crate::localization::status(&raw);
        self.as_mut().set_status_presentation(presentation);
        self.as_mut().set_status(raw);
    }
    fn set_format_status(mut self:Pin<&mut Self>,raw:QString,template:&str,args:&[String]){
        let presentation=crate::localization::formatted_status(template,args);
        self.as_mut().set_status_presentation(presentation);
        self.as_mut().set_status(raw);
    }

    pub fn smoke_target(&self)->QString{
        let mode=std::env::var("ROCKDOCK_QT_CAPTURE_MODE").unwrap_or_default();
        if !matches!(mode.as_str(),"android-folder-smoke"|"android-portable-smoke"){return q("")}
        let Some(target)=crate::smoke_device_fixture::target(&mode,"android-target")else{return q("")};
        if !crate::smoke_device_fixture::catalog_matches(&target,&self.rust().catalog){return q("")}
        q(&target.to_string_lossy())
    }
    pub fn smoke_target_empty(&self)->bool{
        let target=self.smoke_target().to_string();
        !target.is_empty()&&crate::smoke_device_fixture::empty_except_sentinel(std::path::Path::new(&target))
    }

    fn start(mut self:Pin<&mut Self>,message:&str,work:impl FnOnce(Arc<AtomicBool>)->Result<Outcome,String>+Send+'static){
        self.as_mut().set_local_status(q(message));self.as_mut().set_busy(true);
        let cancel=Arc::new(AtomicBool::new(false));let (tx,rx)=mpsc::channel();
        let r=self.as_mut().rust_mut().get_mut();r.cancel=Some(cancel.clone());r.rx=Some(rx);
        thread::spawn(move||{let _=tx.send(work(cancel));});
    }
    pub fn load_catalog(mut self:Pin<&mut Self>,source:&QString){
        if *self.busy(){return}self.as_mut().invalidate();
        let p=path(source);self.as_mut().rust_mut().get_mut().catalog=p.clone();
        let r=self.as_mut().rust_mut().get_mut();r.tracks.clear();r.lists.clear();
        self.as_mut().set_playlists(q("[]"));let n=*self.revision()+1;self.as_mut().set_revision(n);
        if source.to_string().is_empty(){return}
        self.start("Lecture du catalogue local…",move|_|{
            let lib=rockdock::catalog::export_library(&p)?;
            let (mut tracks,mut lists)=sync::catalogue_inputs(&lib)?;
            tracks.sort_by_cached_key(|t|(t.title.to_lowercase(),t.artist.to_lowercase(),t.id.clone()));
            lists.sort_by_cached_key(|p|(p.title.to_lowercase(),p.id.clone()));
            Ok(Outcome::Loaded(tracks,lists))
        });
    }
    pub fn tracks_page(&self,query:&QString,offset:i32,selected:&QString)->QString{
        let r=self.rust();let offset=offset.max(0) as usize;
        let selected:BTreeSet<String>=serde_json::from_str(&selected.to_string()).unwrap_or_default();
        let members:BTreeSet<&str>=r.lists.iter().filter(|p|selected.contains(&p.id)).flat_map(|p|p.tracks.iter().map(String::as_str)).collect();
        let needle=query.to_string().to_lowercase();
        let filtered=r.tracks.iter().filter(|t|needle.is_empty()||t.title.to_lowercase().contains(&needle)||t.artist.to_lowercase().contains(&needle));
        let count=filtered.clone().count();
        let rows=filtered.skip(offset).take(100).map(|t|json!({"id":t.id,"title":t.title,"artist":t.artist,"playlist_selected":members.contains(t.id.as_str())})).collect::<Vec<_>>();
        q(&json!({"count":count,"rows":rows}).to_string())
    }
    pub fn destination_help(&self,destination:&QString)->QString{
        match chosen_folder(destination){Ok(_)=>q(""),Err(e)=>q(&e)}
    }
    pub fn prepare_preview(mut self:Pin<&mut Self>,destination:&QString,selection:&QString){
        if *self.busy(){return}self.as_mut().invalidate();
        let s=match serde_json::from_str::<sync::Selection>(&selection.to_string()){Ok(s)=>s,Err(e)=>{self.as_mut().set_local_status(q(&e.to_string()));return}};
        let p=match chosen_folder(destination){Ok(p)=>p,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let cat=self.rust().catalog.clone();
        self.start("Vérification des fichiers et du dossier Android…",move|cancel|{
            let lib=rockdock::catalog::export_library(&cat)?;
            let (tracks,lists)=sync::catalogue_inputs(&lib)?;
            Ok(Outcome::Preview(sync::plan(&p,&tracks,&lists,&s,&cancel)?))
        });
    }
    pub fn prepare_portable_export(mut self:Pin<&mut Self>,destination:&QString,selection:&QString){
        if *self.busy(){return}self.as_mut().invalidate();
        let s=match serde_json::from_str::<sync::Selection>(&selection.to_string()){Ok(s)=>s,Err(e)=>{self.as_mut().set_local_status(q(&e.to_string()));return}};
        let p=match chosen_folder(destination){Ok(p)=>p,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let cat=self.rust().catalog.clone();
        self.start("Préparation de l’export local (aucun appareil)…",move|cancel|{
            let lib=rockdock::catalog::export_library(&cat)?;
            let (tracks,lists)=sync::catalogue_inputs(&lib)?;
            Ok(Outcome::PortablePreview(sync::plan_portable(&p,&tracks,&lists,&s,&cancel)?))
        });
    }
    pub fn apply_preview(mut self:Pin<&mut Self>,token:&QString){
        if *self.busy(){return}
        let token=token.to_string();let Some(p)=self.as_mut().rust_mut().get_mut().plan.take()else{return};
        let expected=match &p{PendingPlan::Managed(p)=>&p.preview.token,PendingPlan::Portable(p)=>&p.preview().preview.token};
        if expected!=&token{self.as_mut().invalidate();self.as_mut().set_local_status(q("Confirmation invalide"));return}
        self.as_mut().set_report(q(""));
        match p{
            PendingPlan::Managed(p)=>self.start("Copie temporaire et contrôle des empreintes…",move|cancel|Ok(Outcome::Applied(sync::apply(p,&token,&cancel)?))),
            PendingPlan::Portable(p)=>self.start("Copie locale et relecture des empreintes d’export…",move|cancel|Ok(Outcome::PortableApplied(sync::apply_portable(p,&token,&cancel)?))),
        }
    }
    pub fn cancel(self:Pin<&mut Self>){if let Some(cancel)=&self.rust().cancel{cancel.store(true,Ordering::Relaxed)}}
    pub fn invalidate(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().rust_mut().get_mut().plan=None;self.as_mut().set_report(q(""));
    }
    pub fn poll(mut self:Pin<&mut Self>){
        let out=match self.rust().rx.as_ref().map(|rx|rx.try_recv()){
            Some(Ok(out))=>out,Some(Err(mpsc::TryRecvError::Disconnected))=>Err("Opération interrompue".into()),_=>return
        };
        let r=self.as_mut().rust_mut().get_mut();r.rx=None;r.cancel=None;
        self.as_mut().set_busy(false);
        match out{
            Ok(Outcome::Loaded(tracks,lists))=>{
                let list=lists.iter().map(|p|json!({"id":p.id,"title":p.title,"count":p.tracks.len()})).collect::<Vec<_>>();
                let count=tracks.len();let r=self.as_mut().rust_mut().get_mut();r.tracks=tracks;r.lists=lists;
                self.as_mut().set_playlists(q(&json!(list).to_string()));let n=*self.revision()+1;self.as_mut().set_revision(n);
                self.as_mut().set_format_status(q(&format!("{count} fichiers audio référencés")),crate::localization::status_template("%1 fichiers audio référencés"),&[count.to_string()]);
            },
            Ok(Outcome::Preview(p))=>{self.as_mut().set_report(report(&p.preview,false));self.as_mut().rust_mut().get_mut().plan=Some(PendingPlan::Managed(p));self.as_mut().set_local_status(q("Aperçu calculé · aucun fichier modifié"));},
            Ok(Outcome::Applied(p))=>{self.as_mut().set_report(report(&p,true));self.as_mut().set_local_status(q("Synchronisation locale terminée · sélection écrite dans le dossier Wapititune Sync"));},
            Ok(Outcome::PortablePreview(p))=>{self.as_mut().set_report(portable_report(p.preview(),false));self.as_mut().rust_mut().get_mut().plan=Some(PendingPlan::Portable(p));self.as_mut().set_local_status(q("Aperçu d’export calculé · aucun appareil ni fichier modifié"));},
            Ok(Outcome::PortableApplied(p))=>{self.as_mut().set_report(portable_report(&p,true));self.as_mut().set_local_status(q("Export local vérifié · aucune musique n’a encore été transférée sur le téléphone"));},
            Err(e)=>{self.as_mut().set_local_status(q(&e));self.as_mut().set_report(q(""));},
        }
    }
}
