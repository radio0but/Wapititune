// SPDX-License-Identifier: AGPL-3.0-only
//! New-file-only iTunes-style XML property-list export. This is not binary ITL.
use serde_json::Value;
use std::{
    fs::{self, OpenOptions},
    io::{BufWriter, Write},
    os::unix::fs::{OpenOptionsExt,MetadataExt},
    path::Path,
};
fn xml_text(w: &mut impl Write, text: &str) -> Result<(), String> {
    for ch in text.chars() {
        match ch {
            '&' => write!(w, "&amp;"),
            '<' => write!(w, "&lt;"),
            '>' => write!(w, "&gt;"),
            '\'' => write!(w, "&apos;"),
            '"' => write!(w, "&quot;"),
            '\u{9}' | '\u{a}' | '\u{d}' => write!(w, "{ch}"),
            x if x >= '\u{20}' && x != '\u{fffe}' && x != '\u{ffff}' => write!(w, "{x}"),
            _ => return Err("Source metadata contains an invalid XML character".into()),
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn element(w: &mut impl Write, kind: &str, text: &str) -> Result<(), String> {
    write!(w, "<{kind}>").map_err(|e| e.to_string())?;
    xml_text(w, text)?;
    writeln!(w, "</{kind}>").map_err(|e| e.to_string())?;
    Ok(())
}
fn value(w: &mut impl Write, v: &Value) -> Result<(), String> {
    match v {
        Value::String(s) => element(w, "string", s)?,
        Value::Bool(b) => {
            writeln!(w, "<{} />", if *b { "true" } else { "false" }).map_err(|e| e.to_string())?
        }
        Value::Number(n) => element(
            w,
            if n.is_f64() { "real" } else { "integer" },
            &n.to_string(),
        )?,
        Value::Array(a) => {
            writeln!(w, "<array>").map_err(|e| e.to_string())?;
            for v in a {
                value(w, v)?
            }
            writeln!(w, "</array>").map_err(|e| e.to_string())?;
        }
        Value::Object(m) => {
            if let (Some(t), Some(s)) = (
                m.get("$type").and_then(Value::as_str),
                m.get("value")
                    .or_else(|| m.get("base64"))
                    .and_then(Value::as_str),
            ) {
                if matches!(t, "date" | "data") {
                    return element(w, t, s);
                }
            }
            writeln!(w, "<dict>").map_err(|e| e.to_string())?;
            for (k, v) in m {
                element(w, "key", k)?;
                value(w, v)?;
            }
            writeln!(w, "</dict>").map_err(|e| e.to_string())?;
        }
        Value::Null => return Err("XML plist cannot represent null metadata".into()),
    }
    Ok(())
}
pub fn write_xml_new(library: &Value, dest: &Path) -> Result<(), String> {
    let parent = dest.parent().unwrap_or(Path::new("."));
    let name = dest
        .file_name()
        .ok_or("Invalid export path")?
        .to_string_lossy();
    // Temporary sibling; never overwrite an existing destination.
    let mut chosen = None;
    for n in 0..100 {
        let p = parent.join(format!(
            ".{name}.rockdock-export-{}-{n}.tmp",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&p)
        {
            Ok(f) => {
                chosen = Some((p, f));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let (p,f)=chosen.ok_or("Unable to create temporary export")?;
    let m=f.metadata().map_err(|e|e.to_string())?;
    let identity=(m.dev(),m.ino());
    let owned=||fs::symlink_metadata(&p).ok().is_some_and(|m|m.is_file()&&!m.file_type().is_symlink()&&(m.dev(),m.ino())==identity);
    let result = (|| {
        let mut w = BufWriter::new(f);
        writeln!(w,"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">").map_err(|e|e.to_string())?;
        value(&mut w, library)?;
        writeln!(w, "</plist>").map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())?;
        w.get_ref().sync_all().map_err(|e| e.to_string())?;
        drop(w);
        if !owned(){return Err("Temporary export path replaced".into())}
        fs::hard_link(&p, dest)
            .map_err(|e| format!("Cannot create new export (destination must not exist): {e}"))?;
        Ok(())
    })();
    if owned(){let _=fs::remove_file(&p);}
    result
}
