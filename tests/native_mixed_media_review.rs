// SPDX-License-Identifier: AGPL-3.0-only
use rockdock::{folder,itl_constructor as native};
use sha2::{Digest,Sha256};
use std::{fs,path::{Path,PathBuf},sync::atomic::AtomicBool,collections::BTreeMap};
struct Fixture(PathBuf);
impl Fixture{
    fn new(label:&str)->Self{let d=std::env::temp_dir().join(format!("wapititune-native-review-{label}-{}",std::process::id()));fs::create_dir(&d).unwrap();Self(d.canonicalize().unwrap())}
}
impl Drop for Fixture{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn contents(dir:&Path)->BTreeMap<PathBuf,Vec<u8>>{fs::read_dir(dir).unwrap().map(|x|x.unwrap().path()).filter(|p|p.is_file()).map(|p|(p.clone(),fs::read(p).unwrap())).collect()}
fn digest(path:&Path)->String{format!("{:x}",Sha256::digest(fs::read(path).unwrap()))}
#[test]
fn mixed_recognized_media_blocks_initial_reference_managed_and_drop_before_publish(){
    let f=Fixture::new("transactions");let d=&f.0;let mixed=d.join("mixed");let clean=d.join("clean");let lib=d.join("library");
    for p in [&mixed,&clean,&lib]{fs::create_dir(p).unwrap()}
    let good=mixed.join("Fictional music.flac");fs::write(&good,include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    let movie=mixed.join("Fictional film.m4v");fs::write(&movie,b"synthetic suffix test; not opened as video").unwrap();
    let book=mixed.join("Fictional book.pdf");fs::write(&book,b"%PDF-1.4\n% synthetic signature").unwrap();
    fs::write(mixed.join("cover.jpg"),b"fictional nonmedia sidecar").unwrap();
    let corrupt=mixed.join("corrupt.mp3");fs::write(&corrupt,b"not a valid MP3").unwrap();
    let before=contents(&mixed);let cancel=AtomicBool::new(false);
    let preview=native::preview_native_media(&[mixed.clone()],true,&cancel,|_,_|{}).unwrap();
    assert_eq!(preview["read_only"],true);assert_eq!(preview["eligible_profile_count"],1);
    assert_eq!(preview["recognized_unscanned_media"]["count"],2);assert_eq!(preview["native_profile_rejected"]["count"],0);
    assert_eq!(preview["other_unscanned_files"],1);assert_eq!(preview["metadata_warning_count"],1);assert_eq!(preview["native_format_blocked"],true);
    let unexamined=preview["recognized_unscanned_media"]["examples"].as_array().unwrap();
    assert!(unexamined.iter().any(|r|r["uri"].as_str().unwrap().ends_with("Fictional%20film.m4v")));
    assert!(unexamined.iter().any(|r|r["uri"].as_str().unwrap().ends_with("Fictional%20book.pdf")));
    let dropped=native::preview_native_media(&[good.clone(),movie.clone(),book.clone()],false,&cancel,|_,_|{}).unwrap();
    assert_eq!(dropped["eligible_profile_count"],1);assert_eq!(dropped["recognized_unscanned_media"]["count"],2);
    assert!(native::preview_native_media(&[mixed.clone()],true,&AtomicBool::new(true),|_,_|{}).is_err());
    let ambiguous=d.join("suffix-only.m4b");fs::write(&ambiguous,include_bytes!("fixtures/synthetic-silence.m4a")).unwrap();
    let profile=native::preview_native_media(&[good.clone(),ambiguous.clone()],false,&cancel,|_,_|{}).unwrap();
    assert_eq!(profile["eligible_profile_count"],1);assert_eq!(profile["recognized_unscanned_media"]["count"],0);
    assert_eq!(profile["native_profile_rejected"]["count"],1);assert_eq!(profile["native_format_blocked"],true);
    assert!(profile["native_profile_rejected"]["examples"][0]["uri"].as_str().unwrap().ends_with("suffix-only.m4b"));
    // Existing nonnative local scan still reads healthy audio, warns for
    // malformed audio and ignores unsupported/sidecar files, no native write.
    let legacy=folder::scan(&mixed,&cancel,|_,_|{}).unwrap();assert_eq!(legacy.imported,1);assert_eq!(legacy.ignored,3);assert_eq!(legacy.warnings.len(),1);
    assert_eq!(legacy.recognized_unsupported.count,2);assert_eq!(contents(&mixed),before);
    let bad=lib.join("Never.itl");
    let err=native::scan_to_new_itl(&mixed,&bad,&cancel,|_,_|{}).unwrap_err();
    assert!(err.contains("2 recognized potential media")&&err.contains("Fictional%20book.pdf")&&err.contains("Fictional%20film.m4v"),"{err}");assert!(!bad.exists());assert!(contents(&lib).is_empty());
    let dest=lib.join("Native.itl");native::create_empty_at(&dest).unwrap();let empty_snapshot=contents(&lib);let sha=digest(&dest);let media=d.join("Wapititune Media");
    assert!(native::fill_owned_default(&mixed,&dest,&cancel,|_,_|{}).unwrap_err().contains("2 recognized potential media"));
    assert!(native::fill_owned_managed_default_observed(&mixed,&dest,&sha,&media,&cancel,|_,_,_|{},|_|Ok(())).unwrap_err().contains("2 recognized potential media"));
    assert_eq!(contents(&lib),empty_snapshot);assert!(!media.exists());assert!(native::is_owned_empty(&dest));
    fs::write(clean.join("Initial.mp3"),include_bytes!("fixtures/synthetic-silence.mp3")).unwrap();
    native::fill_owned_default(&clean,&dest,&cancel,|_,_|{}).unwrap();let owned_snapshot=contents(&lib);let sha=digest(&dest);
    for (paths,recursive) in [(vec![mixed.clone()],true),(vec![mixed.clone()],false),(vec![good.clone(),movie.clone()],false),(vec![book.clone()],false)]{
        assert!(native::append_native_references(&dest,&sha,&paths,recursive,&cancel,|_,_|{}).unwrap_err().contains("recognized potential media"));
        assert!(native::append_native_managed(&dest,&sha,&paths,recursive,&media,&cancel,|_,_,_|{}).unwrap_err().contains("recognized potential media"));
        assert_eq!(contents(&lib),owned_snapshot);assert!(!media.exists());
    }
    assert!(native::append_native_references(&dest,&sha,&[good.clone(),ambiguous],false,&cancel,|_,_|{}).unwrap_err().contains("catégorie MP4 non musicale"));
    assert_eq!(contents(&lib),owned_snapshot);
    // Explicit new compatible selection only; no automatic subset from the
    // report. Existing native write invariants still apply.
    let added=native::append_native_references(&dest,&sha,&[good.clone()],false,&cancel,|_,_|{}).unwrap();
    assert_eq!(added["added"],1);assert_eq!(contents(&mixed),before);
}
#[test]
fn bounded_preview_examples_and_existing_audio_warning_behavior(){
    let f=Fixture::new("bounds");let d=&f.0;let source=d.join("source");let output=d.join("output");
    fs::create_dir(&source).unwrap();fs::create_dir(&output).unwrap();
    for i in 0..105{fs::write(source.join(format!("fiction-{i:03}.pdf")),b"fiction").unwrap();}
    let cancel=AtomicBool::new(false);let report=native::preview_native_media(&[source.clone()],true,&cancel,|_,_|{}).unwrap();
    assert_eq!(report["recognized_unscanned_media"]["count"],105);
    assert_eq!(report["recognized_unscanned_media"]["examples"].as_array().unwrap().len(),100);
    assert_eq!(report["eligible_profile_count"],0);assert_eq!(report["native_format_blocked"],true);
    let clean=d.join("clean");fs::create_dir(&clean).unwrap();
    fs::write(clean.join("fiction.flac"),include_bytes!("fixtures/synthetic-silence.flac")).unwrap();
    fs::write(clean.join("not-valid.mp3"),b"invalid synthetic audio").unwrap();
    fs::write(clean.join("cover.jpg"),b"fictional image sidecar").unwrap();
    let before=contents(&clean);let report=native::preview_native_media(&[clean.clone()],true,&cancel,|_,_|{}).unwrap();
    assert_eq!(report["native_format_blocked"],false);assert_eq!(report["metadata_warning_count"],1);
    let out=output.join("PreservedBehavior.itl");
    let created=native::scan_to_new_itl(&clean,&out,&cancel,|_,_|{}).unwrap();
    assert_eq!(created["scan"]["imported"],1);assert_eq!(created["scan"]["ignored"],1);
    assert_eq!(created["scan"]["warning_count"],1);assert_eq!(created["scan"]["warnings"].as_array().unwrap().len(),1);
    assert_eq!(contents(&clean),before);
}
