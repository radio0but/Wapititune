// SPDX-License-Identifier: AGPL-3.0-only
//! Streaming XML plist reader over the installed libxml2 library.
//! Keep unsafe code in this narrow RAII adapter; do not load DTDs, substitute
//! external entities, or permit network requests.
use serde_json::{Map, Value};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    path::Path,
    ptr::NonNull,
};

#[link(name = "xml2")]
unsafe extern "C" {
    fn xmlReaderForFile(uri: *const c_char, encoding: *const c_char, options: c_int)
    -> *mut c_void;
    fn xmlFreeTextReader(reader: *mut c_void);
    fn xmlTextReaderRead(reader: *mut c_void) -> c_int;
    fn xmlTextReaderNodeType(reader: *mut c_void) -> c_int;
    fn xmlTextReaderConstLocalName(reader: *mut c_void) -> *const u8;
    fn xmlTextReaderConstValue(reader: *mut c_void) -> *const u8;
    fn xmlTextReaderIsEmptyElement(reader: *mut c_void) -> c_int;
}
const XML_PARSE_NONET: c_int = 2048;
const XML_PARSE_NOERROR: c_int = 32;
const XML_PARSE_NOWARNING: c_int = 64;
const MAX_DEPTH: usize = 128;

struct Reader(NonNull<c_void>);
impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: exclusively owns a valid reader, released exactly once.
        unsafe { xmlFreeTextReader(self.0.as_ptr()) }
    }
}

#[derive(Debug, PartialEq)]
enum Node {
    Start(String, bool),
    End(String),
    Text(String),
}

impl Reader {
    fn open(path: &Path) -> Result<Self, String> {
        let path = CString::new(path.as_os_str().as_bytes()).map_err(|_| "Invalid NUL in path")?;
        // No DTD loading, entity substitution, huge-document override, or networking.
        // SAFETY: path is NUL-terminated and libxml2 owns its returned reader.
        let ptr = unsafe {
            xmlReaderForFile(
                path.as_ptr(),
                std::ptr::null(),
                XML_PARSE_NONET | XML_PARSE_NOERROR | XML_PARSE_NOWARNING,
            )
        };
        NonNull::new(ptr)
            .map(Self)
            .ok_or_else(|| "Cannot open XML export".into())
    }
    fn next(&mut self) -> Result<Option<Node>, String> {
        loop {
            // SAFETY: libxml2 owns all node pointers until the next reader movement;
            // copy strings into Rust immediately and retain no borrowed pointer.
            let status = unsafe { xmlTextReaderRead(self.0.as_ptr()) };
            if status == 0 {
                return Ok(None);
            }
            if status < 0 {
                return Err("Malformed XML export".into());
            }
            let typ = unsafe { xmlTextReaderNodeType(self.0.as_ptr()) };
            let copy = |p: *const u8| -> Result<String, String> {
                if p.is_null() {
                    return Ok(String::new());
                }
                unsafe { CStr::from_ptr(p.cast()) }
                    .to_str()
                    .map(str::to_owned)
                    .map_err(|_| "Invalid UTF-8 from XML parser".into())
            };
            match typ {
                1 => {
                    return Ok(Some(Node::Start(
                        copy(unsafe { xmlTextReaderConstLocalName(self.0.as_ptr()) })?,
                        unsafe { xmlTextReaderIsEmptyElement(self.0.as_ptr()) } == 1,
                    )));
                }
                15 => {
                    return Ok(Some(Node::End(copy(unsafe {
                        xmlTextReaderConstLocalName(self.0.as_ptr())
                    })?)));
                }
                3 | 4 | 13 | 14 => {
                    return Ok(Some(Node::Text(copy(unsafe {
                        xmlTextReaderConstValue(self.0.as_ptr())
                    })?)));
                }
                5 | 6 | 16 => return Err("XML entity references are not permitted".into()),
                // XML declaration, comments and Apple's conventional doctype are ignored.
                _ => continue,
            }
        }
    }
    fn significant(&mut self) -> Result<Option<Node>, String> {
        loop {
            match self.next()? {
                Some(Node::Text(t)) if t.trim().is_empty() => continue,
                other => return Ok(other),
            }
        }
    }
    fn scalar(&mut self, element: &str, empty: bool) -> Result<String, String> {
        if empty {
            return Ok(String::new());
        }
        let mut text = String::new();
        loop {
            match self.next()? {
                Some(Node::Text(v)) => text.push_str(&v),
                Some(Node::End(e)) if e == element => return Ok(text),
                _ => return Err(format!("Invalid content in <{element}>")),
            }
        }
    }
    fn value(&mut self, node: Node, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err("Plist nesting limit exceeded".into());
        }
        let Node::Start(tag, empty) = node else {
            return Err("Expected plist value".into());
        };
        match tag.as_str() {
            "dict" => {
                let mut map = Map::new();
                if !empty {
                    loop {
                        match self.significant()? {
                            Some(Node::End(e)) if e == "dict" => break,
                            Some(Node::Start(k, emp)) if k == "key" => {
                                let key = self.scalar("key", emp)?;
                                let value =
                                    self.significant()?.ok_or("Missing dictionary value")?;
                                let value = self.value(value, depth + 1)?;
                                if map.insert(key.clone(), value).is_some() {
                                    return Err(format!("Duplicate plist dictionary key: {key}"));
                                }
                            }
                            _ => return Err("Malformed plist dictionary".into()),
                        }
                    }
                }
                Ok(Value::Object(map))
            }
            "array" => {
                let mut values = Vec::new();
                if !empty {
                    loop {
                        match self.significant()? {
                            Some(Node::End(e)) if e == "array" => break,
                            Some(node) => values.push(self.value(node, depth + 1)?),
                            None => return Err("Unclosed plist array".into()),
                        }
                    }
                }
                Ok(Value::Array(values))
            }
            "true" | "false" => {
                if !self.scalar(&tag, empty)?.trim().is_empty() {
                    return Err("Invalid boolean element".into());
                }
                Ok(Value::Bool(tag == "true"))
            }
            "string" => Ok(Value::String(self.scalar(&tag, empty)?)),
            "integer" => {
                let text = self.scalar(&tag, empty)?;
                let text = text.trim();
                if let Ok(i) = text.parse::<i64>() {
                    return Ok(Value::from(i));
                }
                text.parse::<u64>()
                    .map(Value::from)
                    .map_err(|_| "Invalid plist integer".into())
            }
            "real" => {
                let text = self.scalar(&tag, empty)?;
                let value = text
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "Invalid plist real")?;
                serde_json::Number::from_f64(value)
                    .map(Value::Number)
                    .ok_or_else(|| "Non-finite plist real is unsupported".into())
            }
            "date" => Ok(serde_json::json!({"$type": "date", "value": self.scalar(&tag, empty)?})),
            "data" => {
                let s = self.scalar(&tag, empty)?;
                Ok(
                    serde_json::json!({"$type": "data", "base64": s.split_whitespace().collect::<String>()}),
                )
            }
            _ => Err(format!("Unsupported plist element: {tag}")),
        }
    }
}

pub fn read_xml(path: &Path) -> Result<Value, String> {
    let mut reader = Reader::open(path)?;
    match reader.significant()? {
        Some(Node::Start(e, false)) if e == "plist" => (),
        _ => return Err("Expected XML plist export (not ITL or binary plist)".into()),
    };
    let root = reader.significant()?.ok_or("Empty plist")?;
    let result = reader.value(root, 0)?;
    if reader.significant()? != Some(Node::End("plist".into())) || reader.significant()?.is_some() {
        return Err("Unexpected content after plist".into());
    }
    Ok(result)
}
