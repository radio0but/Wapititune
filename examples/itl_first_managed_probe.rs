// SPDX-License-Identifier: AGPL-3.0-only
//! Synthetic-only native ITL managed-copy acceptance fixture. Creates a new
//! directory with two fabricated silence managed copies and one later
//! reference; verifies exact initial empty backup/PID and oracle projection.
use rockdock::itl_constructor::{create_empty_at,fill_owned_managed_default_observed,append_native_references,edit_native_candidate,NativeEdit};
use std::{path::PathBuf,fs,sync::atomic::AtomicBool};use sha2::{Digest,Sha256};
fn sha(p:&std::path::Path)->Result<String,String>{Ok(format!("{:x}",Sha256::digest(fs::read(p).map_err(|e|e.to_string())?)))}
fn run()->Result<(),String>{
    let out=PathBuf::from(std::env::args_os().nth(1).ok_or("Choose a new synthetic oracle directory")?);if std::env::args_os().nth(2).is_some(){return Err("Unexpected argument".into())}
    fs::create_dir(&out).map_err(|e|e.to_string())?;let out=out.canonicalize().map_err(|e|e.to_string())?;
    let originals=out.join("fictional-originals");fs::create_dir(&originals).map_err(|e|e.to_string())?;
    let dest=out.join("management").join("Wapititune Library.itl");let media=out.join("Wapititune Media");
    let b=originals.join("Fictional copied MP3.mp3");let c=originals.join("Fictional copied AAC.m4a");let d=originals.join("Fictional new external reference.flac");
    create_empty_at(&dest)?;let original=rockdock::itl::import_experimental(&dest)?;let initial=sha(&dest)?;let empty_marker=sha(&dest.with_file_name(".wapititune-empty-owner.json"))?;
    fs::write(&b,include_bytes!("../tests/fixtures/synthetic-silence.mp3")).map_err(|e|e.to_string())?;fs::write(&c,include_bytes!("../tests/fixtures/synthetic-silence.m4a")).map_err(|e|e.to_string())?;
    let copied=fill_owned_managed_default_observed(&originals,&dest,&initial,&media,&AtomicBool::new(false),|_,_,_|{},|_|Ok(()))?;
    if copied["first_fill"]!=true||sha(std::path::Path::new(copied["backup"].as_str().ok_or("Missing empty backup")?))?!=initial||sha(std::path::Path::new(copied["previous_marker_backup"].as_str().ok_or("Missing empty marker backup")?))?!=empty_marker{return Err("Empty revision backup mismatch".into())}let ledger=copied["managed_copy_ledger_sha256"].as_str().ok_or("No managed proof digest")?.to_owned();
    let copy_projection=rockdock::itl::import_experimental(&dest)?;let copy_ids=copy_projection["Tracks"].as_object().ok_or("Missing copied tracks")?.values().filter(|row|rockdock::catalog::decode_local_file_uri(row["Location"].as_str().unwrap_or("")).is_ok_and(|p|p.starts_with(&media))).map(|row|row["Track ID"].as_u64().unwrap() as u32).collect::<Vec<_>>();if copy_ids.len()!=2{return Err("Missing managed references".into())}
    fs::write(&d,include_bytes!("../tests/fixtures/synthetic-silence.flac")).map_err(|e|e.to_string())?;
    let referenced=append_native_references(&dest,copied["sha256"].as_str().ok_or("Missing revision")?,&[d.clone()],false,&AtomicBool::new(false),|_,_|{})?;
    let listed=edit_native_candidate(&dest,referenced["sha256"].as_str().ok_or("Missing revision")?,NativeEdit::CreatePlaylist{name:"Fictional managed PID repeats".into(),members:vec![copy_ids[0],copy_ids[1],copy_ids[0]]})?;
    let edited=edit_native_candidate(&dest,listed["sha256"].as_str().ok_or("Missing revision")?,NativeEdit::TrackMetadata{ids:vec![copy_ids[0]],patch:serde_json::json!({"Name":"Fictional copied metadata edited","Artist":"Fictional artist edited","Album":"Fictional album edited","Rating":80})})?;
    let expected=rockdock::itl::import_experimental(&dest)?;
    if original["Library Persistent ID"]!=expected["Library Persistent ID"]{return Err("Original empty library PID changed".into())}
    let marker:serde_json::Value=serde_json::from_slice(&fs::read(dest.with_file_name(".Wapititune Library.itl.wapititune-edit-owner.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if marker["schema"]!=2||marker["managed_copy_ledger_sha256"]!=ledger||marker["sha256"]!=edited["sha256"]{return Err("Ledger or current owner mismatch".into())}
    let ledger_path=dest.with_file_name(format!(".Wapititune Library.itl.wapititune-copy-{ledger}.json"));let proof:serde_json::Value=serde_json::from_slice(&fs::read(&ledger_path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    for row in proof["entries"].as_array().ok_or("Missing proof entries")?{let original=rockdock::catalog::decode_local_file_uri(row["original_uri"].as_str().unwrap_or(""))?;let copy=rockdock::catalog::decode_local_file_uri(row["copy_uri"].as_str().unwrap_or(""))?;if sha(&original)?!=sha(&copy)?||sha(&copy)?!=row["sha256"].as_str().unwrap_or(""){return Err("Media bytes altered".into())}}
    fs::write(out.join("expected.json"),serde_json::to_vec_pretty(&expected).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    fs::write(out.join("original.json"),serde_json::to_vec_pretty(&original).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    println!("Schema2 managed-copy oracle: three tracks, two verified first-fill copies, one later reference, repeated ordinary playlist, metadata edit, exact old empty PID and backup. Native ITL SHA {}, immutable ledger {}",edited["sha256"],ledger);Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
