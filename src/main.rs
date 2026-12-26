// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{self, Write};
use std::{env, path::Path, process::ExitCode};

fn read_location_rules(path:&std::ffi::OsStr)->Result<Vec<rockdock::media_map::Rule>,String>{
    let p=Path::new(path);
    let m=std::fs::symlink_metadata(p).map_err(|e|e.to_string())?;
    if !m.is_file()||m.file_type().is_symlink()||m.len()>256*1024{return Err("Expected bounded regular JSON rules file".into())}
    serde_json::from_slice(&std::fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
}
fn execute() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    match args.next().as_deref().and_then(|a| a.to_str()) {
        None | Some("-h" | "--help") => {
            println!(
                "RockDock · moteur Rust natif\nUsage : rockdock import-xml BIBLIOTHÈQUE.xml [--json]\ncache-build XML NOUVEAU.sqlite [--map ANCIEN=DESTINATION] · cache-page BASE.sqlite [RECHERCHE] · optimize-search BASE.sqlite\nbridge-preview XML SNAPSHOT.json · bridge-import XML SNAPSHOT.json NOUVEAU.sqlite\ncreate-library NOUVEAU.sqlite NOM · import-folder DOSSIER NOUVEAU.sqlite · export-xml BASE.sqlite NOUVEAU.xml · export-playlist BASE.sqlite ORDINAL NOUVEAU.xml\npreview-playlist-import BASE.sqlite LISTE.xml · apply-playlist-import BASE.sqlite LISTE.xml JETON [--allow-same-name]\nreview-library BASE.sqlite duplicates|locations [NOUVEAU_RAPPORT.json] · preview-track-removal BASE.sqlite ID… · apply-track-removal BASE.sqlite JETON ID… · last-track-removal BASE.sqlite · undo-track-removal BASE.sqlite LOT\npreview-locations BASE.sqlite REGLES.json · apply-locations BASE.sqlite REGLES.json JETON [--replace-existing] · export-location-report BASE.sqlite REGLES.json JETON NOUVEAU.json\ndirect-itl ITL_OU_DOSSIER CACHE_PRIVÉ [--map ANCIEN=DESTINATION]\ninspect-itunes-folder DOSSIER · proposed-library-folder · aperçus lecture seule\nprobe-itl COPIE.itl · compare-itl-xml COPIE.itl COPIE.xml · import-itl-experimental COPIE.itl NOUVEAU.sqlite\nrecommendations BASE.sqlite ID [--online] · suggestions locales, option ListenBrainz explicite\nrecording-search BASE.sqlite ID --online · recherche explicite d’un enregistrement MusicBrainz (titre, artiste, album)\ntag-preview BASE.sqlite ID · tag-export BASE.sqlite ID NOUVEAU_FICHIER [--cover]\nartwork-file-preview BASE.sqlite ID IMAGE BACKUP|- · artwork-file-apply BASE.sqlite ID IMAGE BACKUP|- JETON --replace-original\nflac-file-tags-preview BASE.sqlite ID CHAMPS.json BACKUP|- · flac-file-tags-apply BASE.sqlite ID CHAMPS.json BACKUP|- JETON --replace-original (FLAC local uniquement; catalogue inchangé)\nmp3-file-tags-preview BASE.sqlite ID CHAMPS.json BACKUP|- · mp3-file-tags-apply BASE.sqlite ID CHAMPS.json BACKUP|- JETON --replace-original (MP3 local ID3v2.3/2.4 strict; catalogue inchangé)\ninspect-ios-snapshot COPIE.sqlite (--wal COPIE-wal | --checkpointed) [--playlist ID]\npreview-ios-route BASE.sqlite ID_LISTE COPIE_IPAD.sqlite (--wal WAL | --checkpointed) COPIE_IPOD.sqlite (--wal WAL | --checkpointed)\ndiscover-ios · détecter USB sans appairage\nlab-simulate NOUVEAU_DOSSIER · simulation sans appareil physique\ngui [BASE.sqlite | --choose-library] · Interface Qt6 native
gui-gtk-reference · Ancienne interface de référence (feature gtk4)\nLecture seule sur les sources · aucun accès aux appareils."
            );
            Ok(())
        }
        Some("gui") => {
            let current = env::current_exe().map_err(|e| e.to_string())?;
            let sibling = current
                .parent()
                .ok_or("Invalid executable path")?
                .join("rockdock-qt");
            let dev = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("qt-desktop/target/debug/rockdock-qt");
            let exe = if sibling.is_file() {
                sibling
            } else if dev.is_file() {
                dev
            } else {
                return Err("Interface Qt non compilée : consultez README.md (qt-desktop). Aucun déploiement automatique.".into());
            };
            let status = std::process::Command::new(exe)
                .args(args)
                .status()
                .map_err(|e| e.to_string())?;
            if status.success() {
                Ok(())
            } else {
                Err(format!("Interface Qt terminée : {status}"))
            }
        }
        Some("gui-gtk-reference") => {
            #[cfg(feature = "gtk4")]
            {
                let catalogue = args.next().map(std::path::PathBuf::from);
                if args.next().is_some() {
                    return Err("Arguments inattendus".into());
                }
                rockdock::ui::run(catalogue);
                Ok(())
            }
            #[cfg(not(feature = "gtk4"))]
            {
                Err("Interface native : compilez avec --features gtk4".into())
            }
        }
        Some("import-xml") => {
            let path = args.next().ok_or("Un chemin XML est requis")?;
            let json = match args.next() {
                None => false,
                Some(a) if a == "--json" => true,
                _ => return Err("Argument inattendu".into()),
            };
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let lib = rockdock::import_xml(Path::new(&path))?;
            let mut out = io::stdout().lock();
            if json {
                serde_json::to_writer_pretty(&mut out, &lib).map_err(|e| e.to_string())?;
                writeln!(out).map_err(|e| e.to_string())?;
            } else {
                write!(out, "{}", rockdock::summary(&lib)?).map_err(|e| e.to_string())?;
            }
            Ok(())
        }
        Some(action @ ("artwork-file-preview"|"artwork-file-apply"))=>{
            let apply=action=="artwork-file-apply";
            let db=args.next().ok_or("Base requise")?;let id=args.next().ok_or("ID requis")?;
            let cover=args.next().ok_or("Image PNG/JPEG locale requise")?;let backup=args.next().ok_or("Chemin de sauvegarde frère ou '-' pour le nom automatique requis")?;
            let backup=if backup=="-"{None}else{Some(Path::new(&backup))};
            let report=if apply{
                let token=args.next().ok_or("Jeton du dernier aperçu requis")?;
                if args.next().as_deref()!=Some(std::ffi::OsStr::new("--replace-original"))||args.next().is_some(){return Err("Confirmation explicite --replace-original requise".into())}
                rockdock::artwork_write::apply(Path::new(&db),&id.to_string_lossy(),Path::new(&cover),backup,&token.to_string_lossy(),true)?
            }else{
                if args.next().is_some(){return Err("Arguments inattendus".into())}
                rockdock::artwork_write::preview(Path::new(&db),&id.to_string_lossy(),Path::new(&cover),backup)?
            };
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some(action @ ("flac-file-tags-preview"|"flac-file-tags-apply"|"mp3-file-tags-preview"|"mp3-file-tags-apply"))=>{
            use std::{io::Read,os::unix::fs::OpenOptionsExt};
            let db=args.next().ok_or("Base locale requise")?;let id=args.next().ok_or("ID requis")?;
            let patch=args.next().ok_or("Fichier JSON de champs explicites requis")?;
            let backup=args.next().ok_or("Chemin de sauvegarde frère ou '-' requis")?;
            let backup=if backup=="-"{None}else{Some(Path::new(&backup))};
            let f=std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(&patch).map_err(|e|e.to_string())?;
            if !f.metadata().map_err(|e|e.to_string())?.is_file(){return Err("JSON régulier requis".into())}
            let mut bytes=vec![];f.take(32*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
            if bytes.len()>32*1024{return Err("JSON de champs trop grand".into())}
            let patch:serde_json::Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
            let mp3=action.starts_with("mp3");
            let report=if action.ends_with("-apply"){
                let token=args.next().ok_or("Jeton du dernier aperçu requis")?;
                if args.next().as_deref()!=Some(std::ffi::OsStr::new("--replace-original"))||args.next().is_some(){return Err("Confirmation explicite --replace-original requise".into())}
                if mp3{rockdock::artwork_write::mp3_text_apply_cancellable(Path::new(&db),&id.to_string_lossy(),&patch,backup,&token.to_string_lossy(),true,&std::sync::atomic::AtomicBool::new(false))?}
                else{rockdock::artwork_write::text_apply_cancellable(Path::new(&db),&id.to_string_lossy(),&patch,backup,&token.to_string_lossy(),true,&std::sync::atomic::AtomicBool::new(false))?}
            }else{
                if args.next().is_some(){return Err("Arguments inattendus".into())}
                if mp3{rockdock::artwork_write::mp3_text_preview(Path::new(&db),&id.to_string_lossy(),&patch,backup)?}
                else{rockdock::artwork_write::text_preview(Path::new(&db),&id.to_string_lossy(),&patch,backup)?}
            };
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("tag-preview") => {
            let db = args.next().ok_or("Base requise")?;
            let id = args.next().ok_or("ID requis")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&rockdock::tags::preview(
                    Path::new(&db),
                    &id.to_string_lossy()
                )?)
                .map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("recording-search")=>{
            let db=args.next().ok_or("Base requise")?;let id=args.next().ok_or("ID requis")?;
            if args.next().as_deref().and_then(|s|s.to_str())!=Some("--online")||args.next().is_some(){return Err("Recherche explicite requise: recording-search BASE.sqlite ID --online".into())}
            let candidates=rockdock::musicbrainz::search(Path::new(&db),&id.to_string_lossy(),&std::sync::atomic::AtomicBool::new(false))?;
            println!("{}",serde_json::to_string_pretty(&candidates).map_err(|e|e.to_string())?);Ok(())
        }
        Some("recommendations")=>{
            let db=args.next().ok_or("Base requise")?;
            let id=args.next().ok_or("ID requis")?;
            let online=match args.next(){None=>false,Some(s) if s=="--online"=>true,_=>return Err("Option inconnue".into())};
            if args.next().is_some(){return Err("Argument inattendu".into())}
            let report=rockdock::recommendations::preview(Path::new(&db),&id.to_string_lossy(),online,&std::sync::atomic::AtomicBool::new(false))?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("tag-export") => {
            let db = args.next().ok_or("Base requise")?;
            let id = args.next().ok_or("ID requis")?;
            let dest = args.next().ok_or("Nouveau fichier requis")?;
            let cover = match args.next() {
                None => false,
                Some(v) if v == "--cover" => true,
                _ => return Err("Argument inattendu".into()),
            };
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&rockdock::tags::export_copy_with_art(
                    Path::new(&db),
                    &id.to_string_lossy(),
                    Path::new(&dest),
                    cover
                )?)
                .map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("inspect-ios-snapshot") => {
            let file = args.next().ok_or("Copie SQLite requise")?;
            let mode = args.next().ok_or("Précisez --wal ou --checkpointed")?;
            let wal = if mode == "--wal" {
                Some(args.next().ok_or("Copie WAL requise")?)
            } else if mode == "--checkpointed" {
                None
            } else {
                return Err("Précisez --wal ou --checkpointed".into());
            };
            let selected = match args.next() {
                None => None,
                Some(v) if v == "--playlist" => Some(
                    args.next()
                        .ok_or("ID de liste requis")?
                        .to_string_lossy()
                        .into_owned(),
                ),
                _ => return Err("Argument inattendu".into()),
            };
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let mode = wal
                .as_ref()
                .map(|p| rockdock::ios_snapshot::SnapshotMode::WithWal(Path::new(p)))
                .unwrap_or(rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed);
            let report =
                rockdock::ios_snapshot::inspect(Path::new(&file), mode, selected.as_deref())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("preview-ios-route") => {
            let catalog=args.next().ok_or("Catalogue requis")?;
            let playlist=args.next().ok_or("ID de liste requis")?;
            let ipad=args.next().ok_or("Copie iPad requise")?;
            let ipad_mode=args.next().ok_or("Précisez --wal ou --checkpointed")?;
            let ipad_wal=if ipad_mode=="--wal" { Some(args.next().ok_or("Copie WAL requise")?) }
                else if ipad_mode=="--checkpointed" { None } else { return Err("Précisez --wal ou --checkpointed".into()); };
            let ipod=args.next().ok_or("Copie iPod requise")?;
            let ipod_mode=args.next().ok_or("Précisez --wal ou --checkpointed")?;
            let ipod_wal=if ipod_mode=="--wal" { Some(args.next().ok_or("Copie WAL requise")?) }
                else if ipod_mode=="--checkpointed" { None } else { return Err("Précisez --wal ou --checkpointed".into()); };
            if args.next().is_some() { return Err("Arguments inattendus".into()); }
            use rockdock::ios_snapshot::SnapshotMode;
            let result=rockdock::ios_snapshot::preview_two_device_route(
                Path::new(&ipad),ipad_wal.as_ref().map(|p|SnapshotMode::WithWal(Path::new(p))).unwrap_or(SnapshotMode::ConfirmedCheckpointed),
                playlist.to_str().ok_or("ID de liste invalide")?,
                Path::new(&ipod),ipod_wal.as_ref().map(|p|SnapshotMode::WithWal(Path::new(p))).unwrap_or(SnapshotMode::ConfirmedCheckpointed),
                Path::new(&catalog))?;
            println!("{}",serde_json::to_string_pretty(&result).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("discover-ios") => {
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&rockdock::ios_discovery::discover())
                    .map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("lab-simulate") => {
            let dest = args.next().ok_or("Nouveau dossier de laboratoire requis")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let report = rockdock::device_lab::demo(Path::new(&dest))?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("compare-itl-xml")=>{
            let itl=args.next().ok_or("Copie ITL requise")?;
            let xml=args.next().ok_or("Copie XML requise")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::itl::compare_copies(Path::new(&itl),Path::new(&xml))?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("direct-itl") => {
            let source=args.next().ok_or("ITL ou dossier iTunes requis")?;
            let cache=args.next().ok_or("Dossier de cache privé requis")?;
            let mut rules=vec![];
            while let Some(arg)=args.next(){
                if arg!="--map"{return Err("Utilisez --map ANCIEN=DESTINATION".into())}
                let rule=args.next().ok_or("Mappage requis")?.to_string_lossy().into_owned();
                let (prefix,dest)=rule.split_once('=').ok_or("Format ANCIEN=DESTINATION")?;
                rules.push(rockdock::media_map::Rule{source:prefix.into(),destination:dest.into()});
            }
            let v=rockdock::itl::direct_index(Path::new(&source),Path::new(&cache),&rules,&std::sync::atomic::AtomicBool::new(false))?;
            println!("{}",serde_json::to_string_pretty(&v).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("inspect-itunes-folder") => {
            let path=args.next().ok_or("Usage : rockdock inspect-itunes-folder DOSSIER")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            println!("{}",serde_json::to_string_pretty(&rockdock::itunes_folder::inspect(std::path::Path::new(&path))?).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("proposed-library-folder") => {
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let home=std::env::var_os("HOME").map(std::path::PathBuf::from).ok_or("HOME non défini")?;
            let config=std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).filter(|p|p.is_absolute()).unwrap_or_else(||home.join(".config"));
            let path=config.join("user-dirs.dirs");
            let cfg=std::fs::symlink_metadata(&path).ok().filter(|m|m.is_file()&&!m.file_type().is_symlink()&&m.len()<=64*1024).and_then(|_|std::fs::read_to_string(path).ok());
            println!("{}",rockdock::itunes_folder::proposed_default(&home,cfg.as_deref())?.display());
            Ok(())
        }
        Some("probe-itl") => {
            let source = args.next().ok_or("Copie ITL requise")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let report = rockdock::itl::probe(Path::new(&source))?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some("import-itl-experimental") => {
            let source = args.next().ok_or("Copie ITL requise")?;
            let dest = args.next().ok_or("Nouvelle bibliothèque SQLite requise")?;
            let mut maps = Vec::new();
            while let Some(arg) = args.next() {
                if arg != "--map" {
                    return Err("Argument inconnu; utilisez --map ANCIEN=DESTINATION".into());
                }
                let value = args
                    .next()
                    .ok_or("Mapping requis")?
                    .to_string_lossy()
                    .into_owned();
                let (prefix, dest) = value
                    .split_once('=')
                    .ok_or("Format mapping ANCIEN=DESTINATION")?;
                maps.push(rockdock::media_map::PathMap::new(prefix, Path::new(dest))?);
            }
            let mut library = rockdock::itl::import_experimental(Path::new(&source))?;
            let mapped = rockdock::media_map::apply(&mut library, &maps)?;
            rockdock::catalog::build_catalog(&library, Path::new(&dest))?;
            println!("{mapped} chemins associés explicitement; aucun fichier audio consulté.");
            println!(
                "Import expérimental en lecture seule · fidélité réelle non certifiée · fichier ITL source intact."
            );
            Ok(())
        }
        Some("create-library")=>{
            let dest=args.next().ok_or("Nouveau catalogue requis")?;
            let name=args.next().ok_or("Nom de bibliothèque requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            rockdock::catalog::create_empty_library(Path::new(&dest),&name.to_string_lossy())?;
            println!("Bibliothèque vide créée sans écrasement.");
            Ok(())
        }
        Some("itl-editable-copy")=>{
            let source=args.next().ok_or("Source ITL indépendante requise")?;
            let dest=args.next().ok_or("Nouveau fichier .itl requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::itl_constructor::create_native_editable_copy(Path::new(&source),Path::new(&dest))?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("itl-edit-copy")=>{
            let path=args.next().ok_or("Copie ITL éditable requise")?;
            let revision=args.next().ok_or("SHA-256 exact requis")?;
            let operation=args.next().ok_or("Fichier JSON de modification requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let bytes=std::fs::read(&operation).map_err(|e|e.to_string())?;
            if bytes.len()>1024*1024{return Err("Modification trop grande".into())}
            let edit:rockdock::itl_constructor::NativeEdit=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
            let report=rockdock::itl_constructor::edit_native_candidate(Path::new(&path),&revision.to_string_lossy(),edit)?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("preview-native-media")=>{
            let current=std::env::current_dir().map_err(|e|e.to_string())?;
            let paths=args.map(std::path::PathBuf::from).map(|p|if p.is_absolute(){p}else{current.join(p)}).collect::<Vec<_>>();
            let recursive=paths.len()==1&&paths[0].is_dir();
            let report=rockdock::itl_constructor::preview_native_media(&paths,recursive,&std::sync::atomic::AtomicBool::new(false),|_,_|{})?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("create-itl-experimental")=>{
            let source=args.next().ok_or("Dossier de musique source requis")?;
            let dest=args.next().ok_or("Nouveau fichier .itl dans un dossier séparé requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::itl_constructor::scan_to_new_itl(Path::new(&source),Path::new(&dest),&std::sync::atomic::AtomicBool::new(false),|a,b|if a%100==0{eprintln!("{a} fichiers examinés, {b} reconnus")})?;
            println!("{}",serde_json::to_string_pretty(&report["scan"]).map_err(|e|e.to_string())?);Ok(())
        }
        Some("import-folder") => {
            let root = args.next().ok_or("Dossier source requis")?;
            let dest = args.next().ok_or("Nouveau chemin SQLite requis")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let result = rockdock::folder::scan(
                Path::new(&root),
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            rockdock::catalog::build_catalog(&result.library, Path::new(&dest))?;
            println!("{}",serde_json::to_string_pretty(&serde_json::json!({"imported":result.imported,"ignored":result.ignored,"recovered_mp3":result.library["RockDock Metadata Recovery Count"],"warnings":result.warnings})).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("append-folder") => {
            let dest=args.next().ok_or("Catalogue SQLite requis")?;
            let root=args.next().ok_or("Dossier source requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let cancel=std::sync::atomic::AtomicBool::new(false);
            let snapshot=rockdock::catalog::reference_snapshot(Path::new(&dest))?;
            let scan=rockdock::folder::scan_with_known(Path::new(&root),&cancel,&snapshot.paths,|_,_|{})?;
            let mut report=rockdock::catalog::append_media_references_checked(Path::new(&dest),&scan.library,&cancel,&snapshot)?;
            report["unchanged"]=serde_json::json!(scan.existing_unchanged);report["changed"]=serde_json::json!(scan.existing_changed);report["unverified"]=serde_json::json!(scan.existing_unverified);
            report["warnings"]=serde_json::json!(scan.warnings);
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("append-files") => {
            let dest=args.next().ok_or("Catalogue SQLite requis")?;
            let paths=args.map(std::path::PathBuf::from).collect::<Vec<_>>();
            let cancel=std::sync::atomic::AtomicBool::new(false);
            let snapshot=rockdock::catalog::reference_snapshot(Path::new(&dest))?;
            let scan=rockdock::folder::scan_files_with_known(&paths,&cancel,&snapshot.paths,|_,_|{})?;
            let mut report=rockdock::catalog::append_media_references_checked(Path::new(&dest),&scan.library,&cancel,&snapshot)?;
            report["unchanged"]=serde_json::json!(scan.existing_unchanged);report["changed"]=serde_json::json!(scan.existing_changed);report["unverified"]=serde_json::json!(scan.existing_unverified);
            report["warnings"]=serde_json::json!(scan.warnings);
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("append-folder-copy") => {
            let dest=args.next().ok_or("Catalogue SQLite requis")?;
            let source=args.next().ok_or("Dossier source requis")?;
            let media=args.next().ok_or("Dossier médias requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::folder::append_managed_folder(Path::new(&dest),Path::new(&source),Path::new(&media),&std::sync::atomic::AtomicBool::new(false),|_,_,_|{})?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("append-files-copy") => {
            let dest=args.next().ok_or("Catalogue SQLite requis")?;
            let media=args.next().ok_or("Dossier médias requis")?;
            let paths=args.map(std::path::PathBuf::from).collect::<Vec<_>>();
            let report=rockdock::folder::append_managed_files(Path::new(&dest),&paths,Path::new(&media),&std::sync::atomic::AtomicBool::new(false),|_,_,_|{})?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("import-folder-copy") => {
            let source = args.next().ok_or("Dossier source requis")?;
            let media = args.next().ok_or("Nouveau dossier médias requis")?;
            let catalog = args.next().ok_or("Nouvelle bibliothèque requise")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let result = rockdock::folder::import_managed(
                Path::new(&source),
                Path::new(&media),
                Path::new(&catalog),
                &std::sync::atomic::AtomicBool::new(false),
                |_, _, _| {},
            )?;
            println!("{}",serde_json::to_string_pretty(&serde_json::json!({"imported":result.imported,"ignored":result.ignored,"recovered_mp3":result.library["RockDock Metadata Recovery Count"],"warnings":result.warnings,
                "mode":"copy-organized"})).map_err(|e|e.to_string())?);
            Ok(())
        }
        Some("optimize-search") => {
            let catalog=args.next().ok_or("Catalogue SQLite existant requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let result=rockdock::catalog::optimize_catalog_search(Path::new(&catalog),&std::sync::atomic::AtomicBool::new(false),|_,_|{})?;
            println!("{}",serde_json::to_string_pretty(&result).map_err(|e|e.to_string())?);Ok(())
        }
        Some("preview-playlist-import") => {
            let catalog=args.next().ok_or("Catalogue SQLite existant requis")?;
            let source=args.next().ok_or("Copie XML de liste requise")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::catalog::preview_playlist_import(Path::new(&catalog),Path::new(&source))?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("apply-playlist-import") => {
            let catalog=args.next().ok_or("Catalogue SQLite existant requis")?;
            let source=args.next().ok_or("Copie XML de liste requise")?;
            let token=args.next().ok_or("Jeton de prévisualisation requis")?.to_string_lossy().into_owned();
            let allow=match args.next(){None=>false,Some(flag) if flag=="--allow-same-name"=>true,_=>return Err("Option inconnue".into())};
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let id=rockdock::catalog::apply_playlist_import(Path::new(&catalog),Path::new(&source),&token,allow)?;
            println!("{}",serde_json::json!({"ordinal":id,"local_only":true}));Ok(())
        }
        Some("export-playlist") => {
            let source=args.next().ok_or("Catalogue SQLite requis")?;
            let ordinal=args.next().ok_or("Ordinal de liste requis")?.to_string_lossy().parse::<usize>().map_err(|_|"Ordinal de liste invalide")?;
            let dest=args.next().ok_or("Nouveau chemin XML requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let lib=rockdock::catalog::export_playlist(Path::new(&source),ordinal)?;
            rockdock::export::write_xml_new(&lib,Path::new(&dest))?;
            println!("Export de liste XML créé; fichiers audio inchangés.");
            Ok(())
        }
        Some("export-xml") => {
            let source = args.next().ok_or("Catalogue SQLite requis")?;
            let dest = args.next().ok_or("Nouveau chemin XML requis")?;
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let lib = rockdock::catalog::export_library(Path::new(&source))?;
            rockdock::export::write_xml_new(&lib, Path::new(&dest))?;
            println!("Export XML créé; ce fichier n’est pas une base binaire ITL.");
            Ok(())
        }
        Some("cache-build") => {
            let source = args.next().ok_or("Chemin XML requis")?;
            let dest = args
                .next()
                .ok_or("Chemin du nouveau catalogue SQLite requis")?;
            let mut maps=Vec::new();
            while let Some(arg)=args.next(){
                if arg!="--map"{return Err("Argument inconnu; utilisez --map ANCIEN=DESTINATION".into())}
                let value=args.next().ok_or("Mapping requis")?.to_string_lossy().into_owned();
                let (prefix,target)=value.split_once('=').ok_or("Format mapping ANCIEN=DESTINATION")?;
                maps.push(rockdock::media_map::PathMap::new(prefix,Path::new(target))?);
            }
            let mut lib=rockdock::import_xml(Path::new(&source))?;
            let mapped=rockdock::media_map::apply(&mut lib,&maps)?;
            rockdock::catalog::build_catalog(&lib,Path::new(&dest))?;
            println!("Catalogue local créé; bibliothèque source inchangée; {mapped} chemins associés.");
            Ok(())
        }
        Some("review-library")=>{
            let catalog=args.next().ok_or("Catalogue SQLite requis")?;let mode=rockdock::triage::Mode::parse(&args.next().ok_or("Mode duplicates ou locations requis")?.to_string_lossy())?;
            let dest=args.next();if args.next().is_some(){return Err("Arguments inattendus".into())}
            let cancel=std::sync::atomic::AtomicBool::new(false);let report=rockdock::triage::review(Path::new(&catalog),mode,&cancel,|_,_|{})?;
            if let Some(dest)=dest{report.write_new(Path::new(&dest),&cancel)?;}
            println!("{}",serde_json::to_string_pretty(report.summary()).map_err(|e|e.to_string())?);Ok(())
        }
        Some(cmd @ ("preview-track-removal"|"apply-track-removal"))=>{
            let catalog=args.next().ok_or("Catalogue SQLite requis")?;
            let token=if cmd=="apply-track-removal"{Some(args.next().ok_or("Jeton de prévisualisation requis")?.to_string_lossy().into_owned())}else{None};
            let ids=args.map(|v|v.to_string_lossy().into_owned()).take(1001).collect::<Vec<_>>();
            if ids.len()>1000{return Err("Maximum 1000 morceaux".into())}
            let report=if let Some(token)=token{serde_json::json!({"removed":rockdock::catalog::remove_library_tracks(Path::new(&catalog),&ids,&token)?,"local_only":true,"files_modified":false})}
                else{rockdock::catalog::preview_track_removal(Path::new(&catalog),&ids)?};
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("last-track-removal")=>{
            let catalog=args.next().ok_or("Catalogue SQLite requis")?;if args.next().is_some(){return Err("Arguments inattendus".into())}
            let state=rockdock::catalog::last_track_removal(Path::new(&catalog))?.map(|(batch,count)|serde_json::json!({"batch":batch.to_string(),"count":count}));
            println!("{}",serde_json::json!(state));Ok(())
        }
        Some("undo-track-removal")=>{
            let catalog=args.next().ok_or("Catalogue SQLite requis")?;let batch=args.next().ok_or("Lot requis")?.to_string_lossy().parse().map_err(|_|"Lot invalide")?;if args.next().is_some(){return Err("Arguments inattendus".into())}
            let count=rockdock::catalog::undo_track_removal(Path::new(&catalog),batch)?;
            println!("{}",serde_json::json!({"restored":count,"local_only":true,"files_modified":false}));Ok(())
        }
        Some("last-location-association")=>{
            let db=args.next().ok_or("Catalogue SQLite requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            println!("{}",serde_json::to_string_pretty(&rockdock::catalog::last_location_mapping(Path::new(&db))?).map_err(|e|e.to_string())?);Ok(())
        }
        Some("undo-location-association")=>{
            let db=args.next().ok_or("Catalogue SQLite requis")?;
            let batch=args.next().and_then(|v|v.into_string().ok()).ok_or("Identifiant de dernière association requis")?;
            if args.next().is_some(){return Err("Arguments inattendus".into())}
            let report=rockdock::catalog::undo_location_mapping(Path::new(&db),&batch,&std::sync::atomic::AtomicBool::new(false))?;
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some(cmd @ ("preview-locations"|"apply-locations"|"export-location-report"))=>{
            let catalog=args.next().ok_or("Catalogue SQLite requis")?;
            let rules=read_location_rules(&args.next().ok_or("Fichier JSON de règles requis")?)?;
            let cancel=std::sync::atomic::AtomicBool::new(false);
            let report=match cmd{
                "preview-locations"=>{if args.next().is_some(){return Err("Arguments inattendus".into())}
                    rockdock::catalog::preview_location_mapping(Path::new(&catalog),&rules,&cancel,|_,_|{})?},
                "apply-locations"=>{
                    let token=args.next().and_then(|v|v.into_string().ok()).ok_or("Jeton de prévisualisation requis")?;
                    let replace=match args.next().as_deref().and_then(|v|v.to_str()){None=>false,Some("--replace-existing")=>true,_=>return Err("Argument inattendu".into())};
                    if args.next().is_some(){return Err("Arguments inattendus".into())}
                    rockdock::catalog::apply_location_mapping(Path::new(&catalog),&rules,&token,replace,&cancel,|_,_|{})?},
                _=>{
                    let token=args.next().and_then(|v|v.into_string().ok()).ok_or("Jeton de prévisualisation requis")?;
                    let dest=args.next().ok_or("Nouveau chemin JSON requis")?;
                    if args.next().is_some(){return Err("Arguments inattendus".into())}
                    let count=rockdock::catalog::export_location_report(Path::new(&catalog),&rules,&token,Path::new(&dest),&cancel,|_,_|{})?;
                    serde_json::json!({"exported_rows":count})
                }
            };
            println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
        }
        Some("cache-page") => {
            let source = args.next().ok_or("Chemin du catalogue SQLite requis")?;
            let search = args
                .next()
                .map(|a| a.to_string_lossy().into_owned())
                .unwrap_or_default();
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let page = rockdock::catalog::page(Path::new(&source), 100, 0, &search)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&page).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        Some(cmd @ ("bridge-preview" | "bridge-import")) => {
            let source = args.next().ok_or("Chemin XML requis")?;
            let snap = args
                .next()
                .ok_or("Chemin de l’instantané hors ligne requis")?;
            let output = if cmd == "bridge-import" {
                Some(args.next().ok_or("Nouveau chemin SQLite requis")?)
            } else {
                None
            };
            if args.next().is_some() {
                return Err("Arguments inattendus".into());
            }
            let plan = rockdock::bridge::plan_from_files(Path::new(&source), Path::new(&snap))?;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan.report).map_err(|e| e.to_string())?
            );
            if let Some(dest) = output {
                let derived = plan
                    .derived_library
                    .ok_or("Import local bloqué; aucun fichier créé")?;
                rockdock::catalog::build_catalog(&derived, Path::new(&dest))?;
            }
            Ok(())
        }
        _ => Err("Commande inconnue; utilisez --help".into()),
    }
}
fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rockdock: {e}");
            ExitCode::from(2)
        }
    }
}
