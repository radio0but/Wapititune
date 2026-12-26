// SPDX-License-Identifier: AGPL-3.0-only
//! New-copy laboratory repair of Wapititune-generated ITLs only.
fn main(){
 let args=std::env::args_os().skip(1).collect::<Vec<_>>();
 if args.len()!=2{eprintln!("Input own candidate and new output required");std::process::exit(2)}
 match rockdock::itl_constructor::repair_own_candidate_copy(std::path::Path::new(&args[0]),std::path::Path::new(&args[1])){
 Ok(v)=>println!("{}",serde_json::to_string_pretty(&v).unwrap()),
 Err(e)=>{eprintln!("{e}");std::process::exit(1)}
 }
}
