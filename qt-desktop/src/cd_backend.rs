// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit CD import Qt bridge. No optical device opens during construction,
//! navigation or discovery; only inspect/apply invocations can read a CD.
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
        #[qproperty(QString, drives)]
        #[qproperty(QString, disc_data, cxx_name="discData")]
        #[qproperty(QString, disc_id, cxx_name="discId")]
        #[qproperty(QString, release_candidates, cxx_name="releaseCandidates")]
        #[qproperty(QString, report)]
        #[qproperty(QString, inspected_device, cxx_name="inspectedDevice")]
        #[qproperty(bool, busy)]
        #[qproperty(bool, read_available, cxx_name="readAvailable")]
        #[qproperty(bool, encode_available, cxx_name="encodeAvailable")]
        #[qproperty(i32, completed)]
        #[qproperty(i32, total)]
        type CdImportController = super::CdImportControllerState;
        #[qinvokable]
        fn discover(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="inspectDrive"]
        fn inspect_drive(self:Pin<&mut Self>,device:&QString);
        #[qinvokable]
        #[cxx_name="lookupDiscMetadata"]
        fn lookup_disc_metadata(self:Pin<&mut Self>,confirmed:&QString);
        #[qinvokable]
        #[cxx_name="selectReleaseMetadata"]
        fn select_release_metadata(self:Pin<&mut Self>,index:i32,current:&QString)->QString;
        #[qinvokable]
        #[cxx_name="preparePreview"]
        fn prepare_preview(self:Pin<&mut Self>,metadata:&QString,format:&QString,destination:&QString,selected:&QString);
        #[qinvokable]
        #[cxx_name="applyPreview"]
        fn apply_preview(self:Pin<&mut Self>,token:&QString);
        #[qinvokable]
        #[cxx_name="resetDisc"]
        fn reset_disc(self:Pin<&mut Self>);
        #[qinvokable]
        fn invalidate(self:Pin<&mut Self>);
        #[qinvokable]
        fn cancel(self:Pin<&mut Self>);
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
use rockdock::{cd_rip::{self,Disc,Drive,Format},cd_rip_execute::{self as rip,CddaReader,FfmpegEncoder,OpticalReader,PreparedRip,RipSummary,Toc,TocTrack}};
use std::{io::Write,path::{Path,PathBuf},pin::Pin,sync::{mpsc,Arc,atomic::{AtomicBool,Ordering}},thread,time::Duration};
use serde_json::json;
fn q(s:&str)->QString{QString::from(s)}
fn path(s:&QString)->PathBuf{let s=s.to_string();if s.starts_with("file:"){PathBuf::from(QUrl::from(s.as_str()).to_local_file().map(|s|s.to_string()).unwrap_or_default())}else{PathBuf::from(s)}}
#[derive(Default)]
pub struct CdImportControllerState{
    status:QString,status_presentation:QString,drives:QString,disc_data:QString,disc_id:QString,release_candidates:QString,report:QString,inspected_device:QString,busy:bool,read_available:bool,encode_available:bool,completed:i32,total:i32,
    detected:Vec<Drive>,disc:Option<(Drive,Toc,Disc)>,plan:Option<PreparedRip>,mock_target:Option<PathBuf>,releases:Vec<rockdock::cd_musicbrainz::ReleasePreview>,
    rx:Option<mpsc::Receiver<Event>>,cancel:Option<Arc<AtomicBool>>,
}
enum Outcome{Discovered(Vec<Drive>,bool,bool),Inspected(Drive,Toc,Disc),Metadata(Vec<rockdock::cd_musicbrainz::ReleasePreview>),Applied(RipSummary)}
enum Event{Progress(usize,usize),Done(Result<Outcome,String>)}
fn report(p:&RipSummary,applied:bool)->QString{
    q(&json!({"token":p.token,"source_id":p.source_id,"album_directory":p.album_directory,"tracks":p.tracks,"format":p.format,"total_pcm_bytes":p.total_pcm_bytes,"applied":applied}).to_string())
}
// Synthetic-only reader used by the explicitly marked offscreen harness.
// Never resolves a device path or calls libcdio.
struct SilentSmokeReader;
impl CddaReader for SilentSmokeReader{
    fn read_toc(&mut self,cancel:&AtomicBool)->Result<Toc,String>{
        if cancel.load(Ordering::Relaxed){return Err("Extraction annulée".into())}
        Ok(Toc{source_id:"qt-original-silence-only".into(),tracks:vec![
            TocTrack{number:1,first_sector:0,last_sector:74,audio:true},
            TocTrack{number:2,first_sector:75,last_sector:149,audio:true},
        ]})
    }
    fn copy_pcm(&mut self,t:&TocTrack,out:&mut dyn Write,cancel:&AtomicBool)->Result<(),String>{
        // Small bounded delay makes the cancellation button deterministically
        // exercisable without relying on any hardware or timing of a drive.
        for _ in 0..30{if cancel.load(Ordering::Relaxed){return Err("Extraction annulée".into())}thread::sleep(Duration::from_millis(10))}
        if t.sectors()?!=75{return Err("Unexpected synthetic track geometry".into())}
        out.write_all(&vec![0;75*2352]).map_err(|e|e.to_string())
    }
}
impl qobject::CdImportController{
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
        let Some(target)=crate::smoke_device_fixture::target("cd-import-mock","cd-target")else{return q("")};
        q(&target.to_string_lossy())
    }
    pub fn smoke_target_empty(&self)->bool{
        let target=self.smoke_target().to_string();
        !target.is_empty()&&crate::smoke_device_fixture::empty_except_sentinel(Path::new(&target))
    }

    fn start(mut self:Pin<&mut Self>,text:&str,work:impl FnOnce(Arc<AtomicBool>,mpsc::Sender<Event>)->Result<Outcome,String>+Send+'static){
        self.as_mut().set_local_status(q(text));self.as_mut().set_busy(true);
        let cancel=Arc::new(AtomicBool::new(false));let (tx,rx)=mpsc::channel();
        let r=self.as_mut().rust_mut().get_mut();r.cancel=Some(cancel.clone());r.rx=Some(rx);
        thread::spawn(move||{let result=work(cancel,tx.clone());let _=tx.send(Event::Done(result));});
    }
    fn clear_disc(mut self:Pin<&mut Self>){
        let r=self.as_mut().rust_mut().get_mut();r.disc=None;r.plan=None;r.releases.clear();
        self.as_mut().set_report(q(""));self.as_mut().set_disc_data(q(""));self.as_mut().set_disc_id(q(""));self.as_mut().set_release_candidates(q(""));self.as_mut().set_inspected_device(q(""));
        self.as_mut().set_completed(0);self.as_mut().set_total(0);
    }
    pub fn discover(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().clear_disc();
        self.as_mut().set_drives(q("[]"));
        self.as_mut().rust_mut().get_mut().detected.clear();
        self.as_mut().rust_mut().get_mut().mock_target=None;
        if std::env::var("ROCKDOCK_QT_CAPTURE_MODE").as_deref()==Ok("cd-import-mock"){
            let Some(target)=crate::smoke_device_fixture::target("cd-import-mock","cd-target")else{
                self.as_mut().set_local_status(q("Fixture CD non autorisée"));return
            };
            let device=target.join("synthetic-cd-only");
            self.as_mut().rust_mut().get_mut().mock_target=Some(target);
            self.start("Détection simulée · aucun matériel",move|_,_|Ok(Outcome::Discovered(vec![Drive{name:"simulated".into(),device,model:"Faux CD silencieux".into()}],true,FfmpegEncoder::available())));
            return
        }
        self.start("Détection des lecteurs optiques · sans ouvrir les appareils…",move|_,_|{
            let drives=cd_rip::discover_drives(Path::new("/sys/class/block"),Path::new("/dev"))?;
            Ok(Outcome::Discovered(drives,OpticalReader::available(),FfmpegEncoder::available()))
        });
    }
    pub fn inspect_drive(mut self:Pin<&mut Self>,device:&QString){
        if *self.busy(){return}
        let device=path(device);
        let Some(drive)=self.rust().detected.iter().find(|d|d.device==device).cloned()else{self.as_mut().set_local_status(q("Sélectionnez un lecteur détecté"));return};
        if !*self.read_available(){self.as_mut().set_local_status(q("Les bibliothèques CDDA optionnelles ne sont pas disponibles"));return}
        self.as_mut().clear_disc();
        if self.rust().mock_target.is_some(){
            self.start("TOC fictive · aucun lecteur physique",move|cancel,_|{
                let toc=SilentSmokeReader.read_toc(&cancel)?;let disc=toc.placeholder_disc()?;
                Ok(Outcome::Inspected(drive,toc,disc))
            });return
        }
        self.start("Lecture explicite de la table des pistes CD…",move|cancel,_|{
            let mut reader=OpticalReader::new(drive.clone())?;
            let toc=reader.read_toc(&cancel)?;let disc=toc.placeholder_disc()?;
            if disc.tracks.is_empty(){return Err("Aucune piste audio dans ce CD".into())}
            Ok(Outcome::Inspected(drive,toc,disc))
        });
    }
    pub fn reset_disc(mut self:Pin<&mut Self>){if !*self.busy(){self.as_mut().clear_disc();self.as_mut().set_local_status(q("Lisez explicitement les pistes du lecteur sélectionné"));}}
    pub fn invalidate(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().rust_mut().get_mut().plan=None;self.as_mut().set_report(q(""));
    }
    pub fn lookup_disc_metadata(mut self:Pin<&mut Self>,confirmed:&QString){
        if *self.busy(){return}
        let confirmed=confirmed.to_string();
        let Some((_,toc,_))=self.rust().disc.as_ref()else{return};
        let mock=self.rust().mock_target.clone();
        if std::env::var("ROCKDOCK_QT_CAPTURE_MODE").as_deref()==Ok("cd-import-mock")&&
           mock.as_ref().is_none_or(|target|crate::smoke_device_fixture::target("cd-import-mock","cd-target").as_ref()!=Some(target)){
            self.as_mut().set_local_status(q("Fixture de métadonnées CD invalide"));return
        }
        if rockdock::cd_musicbrainz::disc_id(toc).ok().as_deref()!=Some(&confirmed){self.as_mut().set_local_status(q("Disc ID non confirmé ou TOC non prise en charge"));return}
        let toc=toc.clone();
        self.as_mut().rust_mut().get_mut().releases.clear();self.as_mut().set_release_candidates(q(""));
        self.start("Recherche explicite de l’identifiant du CD…",move|cancel,_|{
            if mock.is_some(){
                if cancel.load(Ordering::Relaxed){return Err("Recherche annulée".into())}
                let tracks=json!([{"position":1,"number":"1","title":"Synthetic first","artist-credit":[{"name":"Fictif"}]},
                    {"position":2,"number":"2","title":"Synthetic second","artist-credit":[{"name":"Autre"}]}]);
                let release=|id:&str,title:&str,year:&str|json!({"id":id,"title":title,"date":year,"artist-credit":[{"name":"Fictif"}],
                    "media":[{"position":1,"track-count":2,"discs":[{"id":confirmed}],"tracks":tracks}]});
                let response=json!({"id":confirmed,"offsets":[150,225],"offset-count":2,"releases":[
                    release("11111111-1111-1111-1111-111111111111","Incorrect edition","2000"),
                    release("22222222-2222-2222-2222-222222222222","Synthetic CD","2001")]});
                return Ok(Outcome::Metadata(rockdock::cd_musicbrainz::parse_exact_response(&toc,response.to_string().as_bytes())?))
            }
            Ok(Outcome::Metadata(rockdock::cd_musicbrainz::lookup(&toc,&confirmed,&cancel)?))
        });
    }
    pub fn select_release_metadata(mut self:Pin<&mut Self>,index:i32,current:&QString)->QString{
        if *self.busy()||index<0{return q("")}
        let result=(||{
            let (_,toc,_)=self.rust().disc.as_ref().ok_or("CD non lu")?;
            let release=self.rust().releases.get(index as usize).ok_or("Choisissez une édition")?;
            let current:Disc=serde_json::from_str(&current.to_string()).map_err(|_|"Métadonnées manuelles invalides")?;
            rockdock::cd_musicbrainz::selected_metadata(toc,release,&current)
        })();
        match result{
            Ok(disc)=>{self.as_mut().invalidate();self.as_mut().set_local_status(q("Édition choisie · métadonnées modifiables; aucune extraction"));q(&json!(disc).to_string())}
            Err(e)=>{self.as_mut().set_local_status(q(&e));q("")}
        }
    }
    pub fn prepare_preview(mut self:Pin<&mut Self>,metadata:&QString,format:&QString,destination:&QString,selected:&QString){
        if *self.busy(){return}
        self.as_mut().invalidate();
        if !*self.encode_available(){self.as_mut().set_local_status(q("FFmpeg et ffprobe sont requis pour importer un CD"));return}
        let dest=path(destination);
        if let Some(expected)=&self.rust().mock_target{
            if &dest!=expected||crate::smoke_device_fixture::target("cd-import-mock","cd-target").as_ref()!=Some(expected){
                self.as_mut().set_local_status(q("Destination de fixture CD invalide"));return
            }
        }
        let result=(||{
            let (_,toc,_)=self.rust().disc.as_ref().ok_or("Lisez d’abord la table des pistes d’un CD")?;
            let metadata:Disc=serde_json::from_str(&metadata.to_string()).map_err(|e|e.to_string())?;
            let fmt:Format=serde_json::from_str(&format.to_string()).map_err(|e|e.to_string())?;
            let selected:Vec<u8>=serde_json::from_str(&selected.to_string()).map_err(|e|e.to_string())?;
            rip::prepare(toc,&metadata,fmt,&dest,&selected)
        })();
        match result{
            Ok(plan)=>{self.as_mut().set_report(report(plan.summary(),false));
                self.as_mut().rust_mut().get_mut().plan=Some(plan);
                self.as_mut().set_local_status(q("Aperçu calculé · aucune extraction ni écriture"));}
            Err(e)=>self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn apply_preview(mut self:Pin<&mut Self>,token:&QString){
        if *self.busy(){return}
        let token=token.to_string();
        let Some((drive,_,_))=self.rust().disc.as_ref()else{return};let drive=drive.clone();
        let Some(plan)=self.as_mut().rust_mut().get_mut().plan.take()else{return};
        if plan.summary().token!=token{self.as_mut().invalidate();self.as_mut().set_local_status(q("Confirmation invalide"));return}
        let mock=self.rust().mock_target.clone();
        if let Some(target)=&mock{
            if crate::smoke_device_fixture::target("cd-import-mock","cd-target").as_ref()!=Some(target)||plan.summary().album_directory.parent()!=Some(target.as_path()){
                self.as_mut().set_local_status(q("Destination de fixture CD invalide"));return
            }
        }
        let count=plan.summary().tracks.len()as i32;
        self.as_mut().set_completed(0);self.as_mut().set_total(count);self.as_mut().set_report(q(""));
        self.start("Extraction et encodage du CD · aucune lecture sonore…",move|cancel,tx|{
            let mut reader:Box<dyn CddaReader>=if mock.is_some(){Box::new(SilentSmokeReader)}else{Box::new(OpticalReader::new(drive)?)};
            if !FfmpegEncoder::available(){return Err("FFmpeg et ffprobe indisponibles ; extraction non lancée".into())}
            let mut encoder=FfmpegEncoder;
            let summary=rip::execute(plan,&token,reader.as_mut(),&mut encoder,&cancel,|i,n|{let _=tx.send(Event::Progress(i,n));})?;
            Ok(Outcome::Applied(summary))
        });
    }
    pub fn cancel(self:Pin<&mut Self>){if let Some(c)=&self.rust().cancel{c.store(true,Ordering::Relaxed)}}
    pub fn poll(mut self:Pin<&mut Self>){
        let event=match self.rust().rx.as_ref().map(|rx|rx.try_recv()){
            Some(Ok(e))=>e,Some(Err(mpsc::TryRecvError::Disconnected))=>Event::Done(Err("Opération interrompue".into())),_=>return
        };
        match event{
            Event::Progress(i,n)=>{self.as_mut().set_completed(i as i32);self.as_mut().set_total(n as i32);self.as_mut().set_format_status(q(&format!("{i}/{n} pistes encodées et vérifiées")),crate::localization::status_template("%1/%2 pistes encodées et vérifiées"),&[i.to_string(),n.to_string()]);}
            Event::Done(result)=>{
                let r=self.as_mut().rust_mut().get_mut();r.rx=None;r.cancel=None;
                self.as_mut().set_busy(false);
                match result{
                    Ok(Outcome::Discovered(drives,read,encode))=>{
                        let count=drives.len();self.as_mut().set_drives(q(&json!(drives).to_string()));self.as_mut().set_read_available(read);self.as_mut().set_encode_available(encode);
                        self.as_mut().rust_mut().get_mut().detected=drives;
                        self.as_mut().set_format_status(q(&format!("{count} lecteur(s) détecté(s) · aucun disque lu")),crate::localization::status_template("%1 lecteur(s) détecté(s) · aucun disque lu"),&[count.to_string()]);
                    }
                    Ok(Outcome::Inspected(drive,toc,disc))=>{
                        let count=disc.tracks.len();self.as_mut().set_disc_id(q(&rockdock::cd_musicbrainz::disc_id(&toc).unwrap_or_default()));self.as_mut().set_inspected_device(q(&drive.device.to_string_lossy()));self.as_mut().set_disc_data(q(&json!(disc).to_string()));self.as_mut().rust_mut().get_mut().disc=Some((drive,toc,disc));
                        self.as_mut().set_format_status(q(&format!("{count} pistes audio · renseignez les métadonnées")),crate::localization::status_template("%1 pistes audio · renseignez les métadonnées"),&[count.to_string()]);
                    }
                    Ok(Outcome::Metadata(releases))=>{
                        let count=releases.len();self.as_mut().set_release_candidates(q(&json!(releases).to_string()));
                        self.as_mut().rust_mut().get_mut().releases=releases;
                        self.as_mut().set_format_status(q(&format!("{count} édition(s) compatible(s) · choisissez explicitement, ou poursuivez manuellement")),crate::localization::status_template("%1 édition(s) compatible(s) · choisissez explicitement, ou poursuivez manuellement"),&[count.to_string()]);
                    }
                    Ok(Outcome::Applied(r))=>{self.as_mut().set_report(report(&r,true));self.as_mut().set_local_status(q("Album extrait, encodé et vérifié dans le nouveau dossier"));}
                    Err(e)=>{self.as_mut().set_local_status(q(&e));self.as_mut().set_report(q(""));}
                }
            }
        }
    }
}
