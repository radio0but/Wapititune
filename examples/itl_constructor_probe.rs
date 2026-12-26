// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit laboratory-only constructor from supplied metadata JSON, not a
//! production or in-place migration tool. Writes a NEW file only.
use std::{path::PathBuf,fs,io::Read,os::unix::fs::OpenOptionsExt};
fn run()->Result<(),String>{
    let mut args=std::env::args_os().skip(1);
    let source=PathBuf::from(args.next().ok_or("Synthetic/library-spec JSON path required")?);
    let dest=PathBuf::from(args.next().ok_or("New candidate .itl path required")?);
    if args.next().is_some(){return Err("Unexpected argument".into())}
    let f=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(source).map_err(|e|e.to_string())?;
    if !f.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Spec must be a regular file".into())}
    let mut b=Vec::new();f.take(128*1024*1024+1).read_to_end(&mut b).map_err(|e|e.to_string())?;
    if b.len()>128*1024*1024{return Err("Spec exceeds size limit".into())}
    let spec:rockdock::itl_constructor::LibrarySpec=serde_json::from_slice(&b).map_err(|e|e.to_string())?;
    let report=rockdock::itl_constructor::write_new_candidate(&spec,&dest)?;
    println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
