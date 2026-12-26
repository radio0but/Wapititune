// SPDX-License-Identifier: AGPL-3.0-only
//! Explicit opt-in laboratory helper. Compiles against tested local public
//! libimobiledevice/libusbmuxd/libplist ABI. NO pairing fallback and no native
//! Music synchronization. Not part of the default application build.
//! Do not invoke against an actual device without separate owner permission.
use rockdock::ios_capture::{self, FileStamp, MusicFile, MusicReadOnlySource};
use sha2::{Digest, Sha256};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    io::Write,
    path::PathBuf,
    ptr,
};
type Handle = *mut c_void;
const USB_ONLY: c_int = 1 << 1;
const RDONLY: c_int = 1;
const OBJECT_NOT_FOUND: c_int = 8;
const END_OF_DATA: c_int = 14;
#[link(name = "imobiledevice-1.0")]
unsafe extern "C" {
    fn idevice_set_debug_level(level: c_int);
    fn idevice_get_device_list(devices: *mut *mut *mut c_char, count: *mut c_int) -> c_int;
    fn idevice_device_list_free(devices: *mut *mut c_char) -> c_int;
    fn idevice_new_with_options(device: *mut Handle, udid: *const c_char, options: c_int) -> c_int;
    fn idevice_free(device: Handle) -> c_int;
    fn lockdownd_client_new(device: Handle, client: *mut Handle, label: *const c_char) -> c_int;
    fn lockdownd_start_session(
        client: Handle,
        host_id: *const c_char,
        session_id: *mut *mut c_char,
        ssl_enabled: *mut c_int,
    ) -> c_int;
    fn lockdownd_client_free(client: Handle) -> c_int;
    fn lockdownd_get_value(
        client: Handle,
        domain: *const c_char,
        key: *const c_char,
        value: *mut Handle,
    ) -> c_int;
    fn lockdownd_start_service(
        client: Handle,
        identifier: *const c_char,
        service: *mut Handle,
    ) -> c_int;
    fn lockdownd_service_descriptor_free(service: Handle) -> c_int;
    fn afc_client_new(device: Handle, service: Handle, client: *mut Handle) -> c_int;
    fn afc_client_free(client: Handle) -> c_int;
    fn afc_get_file_info(
        client: Handle,
        path: *const c_char,
        information: *mut *mut *mut c_char,
    ) -> c_int;
    fn afc_dictionary_free(information: *mut *mut c_char) -> c_int;
    fn afc_file_open(client: Handle, path: *const c_char, mode: c_int, handle: *mut u64) -> c_int;
    fn afc_file_read(
        client: Handle,
        handle: u64,
        data: *mut c_char,
        length: u32,
        read: *mut u32,
    ) -> c_int;
    fn afc_file_close(client: Handle, handle: u64) -> c_int;
}
#[link(name = "usbmuxd-2.0")]
unsafe extern "C" {
    fn libusbmuxd_set_debug_level(level: c_int);
    fn usbmuxd_read_pair_record(id: *const c_char, data: *mut *mut c_char, size: *mut u32)
    -> c_int;
}
#[link(name = "plist-2.0")]
unsafe extern "C" {
    fn plist_from_memory(
        data: *const c_char,
        len: u32,
        plist: *mut Handle,
        format: *mut c_int,
    ) -> c_int;
    fn plist_dict_get_item(plist: Handle, key: *const c_char) -> Handle;
    fn plist_get_string_val(plist: Handle, value: *mut *mut c_char);
    fn plist_free(plist: Handle);
    fn plist_mem_free(data: *mut c_void);
}
fn ok(rc: c_int, operation: &str) -> Result<(), String> {
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "{operation} refused (code {rc}); stop without pairing"
        ))
    }
}
fn fingerprint(id: &CStr) -> String {
    format!("{:x}", Sha256::digest(id.to_bytes().to_ascii_lowercase()))
}
fn select_usb(expected: &str) -> Result<CString, String> {
    // USBMUX-only enumeration; no raw identifiers printed or persisted.
    let mut list = ptr::null_mut();
    let mut count = 0;
    ok(
        unsafe { idevice_get_device_list(&mut list, &mut count) },
        "USB lookup",
    )?;
    let result = (|| {
        if !(0..=64).contains(&count) || list.is_null() {
            return Err("Invalid USB inventory".into());
        }
        let mut chosen = None;
        for i in 0..count as isize {
            let entry = unsafe { *list.offset(i) };
            if entry.is_null() {
                return Err("Incomplete USB inventory".into());
            }
            let id = unsafe { CStr::from_ptr(entry) };
            if fingerprint(id) == expected {
                if chosen.is_some() {
                    return Err("Duplicate selected USB identity".into());
                }
                chosen = Some(id.to_owned());
            }
        }
        chosen.ok_or("Selected USB device not found".into())
    })();
    if !list.is_null() {
        unsafe { idevice_device_list_free(list) };
    }
    result
}
struct Plist(Handle);
impl Drop for Plist {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { plist_free(self.0) }
        }
    }
}
fn plist_string(node: Handle) -> Result<CString, String> {
    if node.is_null() {
        return Err("Missing authorized device field".into());
    }
    let mut value = ptr::null_mut();
    unsafe { plist_get_string_val(node, &mut value) };
    if value.is_null() {
        return Err("Invalid authorized device field".into());
    }
    let result = unsafe { CStr::from_ptr(value) }.to_owned();
    unsafe { plist_mem_free(value.cast()) };
    if result.to_bytes().is_empty() || result.to_bytes().len() > 128 {
        return Err("Invalid authorized field length".into());
    }
    Ok(result)
}
fn host_id_from_existing_record(id: &CStr) -> Result<CString, String> {
    // Read only the already-existing trust record via local usbmuxd.
    // No pair/validate/unpair API is linked. Never log or export record data.
    let mut data = ptr::null_mut();
    let mut size = 0;
    ok(
        unsafe { usbmuxd_read_pair_record(id.as_ptr(), &mut data, &mut size) },
        "Existing host trust lookup",
    )?;
    if data.is_null() || size == 0 || size > 1024 * 1024 {
        if !data.is_null() {
            unsafe { libc::free(data.cast()) };
        }
        return Err("No usable existing host trust record; stop".into());
    }
    let mut node = Plist(ptr::null_mut());
    let rc = unsafe { plist_from_memory(data, size, &mut node.0, ptr::null_mut()) };
    // Pair record buffers may include certificate/private-key bytes.
    // Clear the raw temporary buffer before releasing it, and never persist it.
    for i in 0..size as usize {
        unsafe { ptr::write_volatile(data.add(i), 0) };
    }
    unsafe { libc::free(data.cast()) };
    ok(rc, "Existing trust record parsing")?;
    if node.0.is_null() {
        return Err("Existing trust record invalid".into());
    }
    let host = plist_string(unsafe { plist_dict_get_item(node.0, c"HostID".as_ptr()) })?;
    if !host
        .to_bytes()
        .iter()
        .all(|b| b.is_ascii_hexdigit() || *b == b'-')
    {
        return Err("Unknown HostID format; stop".into());
    }
    Ok(host)
}
struct AfcSource {
    device: Handle,
    lockdown: Handle,
    service: Handle,
    afc: Handle,
    selected: String,
}
impl Drop for AfcSource {
    fn drop(&mut self) {
        unsafe {
            if !self.afc.is_null() {
                afc_client_free(self.afc);
            }
            if !self.service.is_null() {
                lockdownd_service_descriptor_free(self.service);
            }
            if !self.lockdown.is_null() {
                lockdownd_client_free(self.lockdown);
            }
            if !self.device.is_null() {
                idevice_free(self.device);
            }
        }
    }
}
impl AfcSource {
    fn open(selected: &str) -> Result<Self, String> {
        if std::env::var_os("USBMUXD_SOCKET_ADDRESS").is_some() {
            return Err("Alternate USBMUX socket configured; refusing".into());
        }
        let id = select_usb(selected)?;
        let host = host_id_from_existing_record(&id)?;
        let mut s = Self {
            device: ptr::null_mut(),
            lockdown: ptr::null_mut(),
            service: ptr::null_mut(),
            afc: ptr::null_mut(),
            selected: selected.into(),
        };
        ok(
            unsafe { idevice_new_with_options(&mut s.device, id.as_ptr(), USB_ONLY) },
            "Selected USB connection",
        )?;
        if s.device.is_null() {
            return Err("USB connection unavailable".into());
        }
        // This API deliberately does not pair or negotiate trust.
        ok(
            unsafe {
                lockdownd_client_new(
                    s.device,
                    &mut s.lockdown,
                    c"Wapititune-readonly-lab".as_ptr(),
                )
            },
            "Lockdown connection",
        )?;
        if s.lockdown.is_null() {
            return Err("Lockdown unavailable".into());
        }
        // Existing host session only. Any error returns without a fallback.
        ok(
            unsafe {
                lockdownd_start_session(s.lockdown, host.as_ptr(), ptr::null_mut(), ptr::null_mut())
            },
            "Previously trusted session",
        )?;
        let product = s.value(c"ProductType")?;
        let os = s.value(c"ProductVersion")?;
        if !["iPod", "iPad", "iPhone"]
            .into_iter()
            .any(|prefix| product.starts_with(prefix))
            || !product
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b',')
            || !os.split('.').all(|p| p.parse::<u16>().is_ok())
        {
            return Err("Unexpected Apple product or OS; stop".into());
        }
        // The same public AFC service that an authorized user already has.
        // No escrow bag, HouseArrest, AFC2, ATC, mount or root exploration.
        ok(
            unsafe {
                lockdownd_start_service(s.lockdown, c"com.apple.afc".as_ptr(), &mut s.service)
            },
            "Standard AFC service",
        )?;
        if s.service.is_null() {
            return Err("Standard AFC service unavailable".into());
        }
        ok(
            unsafe { afc_client_new(s.device, s.service, &mut s.afc) },
            "AFC connection",
        )?;
        if s.afc.is_null() {
            return Err("AFC connection unavailable".into());
        }
        eprintln!(
            "Selected {product}, iOS/iPadOS {os}: experimental existing-trust Music copy only."
        );
        Ok(s)
    }
    fn value(&self, key: &CStr) -> Result<String, String> {
        let mut p = Plist(ptr::null_mut());
        ok(
            unsafe { lockdownd_get_value(self.lockdown, ptr::null(), key.as_ptr(), &mut p.0) },
            "Selected model/version lookup",
        )?;
        plist_string(p.0)?
            .into_string()
            .map_err(|_| "Invalid model/version".into())
    }
    fn path(kind: MusicFile) -> CString {
        CString::new(format!("/iTunes_Control/iTunes/{}", kind.basename())).unwrap()
    }
}
fn parse_stat(map: &std::collections::BTreeMap<String, String>) -> Result<FileStamp, String> {
    if map.get("st_ifmt").map(String::as_str) != Some("S_IFREG") {
        return Err("Music path not a regular file".into());
    }
    let get = |key: &str| {
        map.get(key)
            .ok_or("Missing Music stat field")?
            .parse::<u64>()
            .map_err(|_| "Invalid Music stat number")
    };
    Ok(FileStamp {
        size: get("st_size")?,
        modified: get("st_mtime")?,
        created: get("st_birthtime")?,
    })
}
impl MusicReadOnlySource for AfcSource {
    fn identity(&mut self) -> Result<String, String> {
        select_usb(&self.selected)?;
        Ok(self.selected.clone())
    }
    fn stat(&mut self, file: MusicFile) -> Result<Option<FileStamp>, String> {
        let path = Self::path(file);
        let mut info = ptr::null_mut();
        let rc = unsafe { afc_get_file_info(self.afc, path.as_ptr(), &mut info) };
        if rc == OBJECT_NOT_FOUND {
            if !info.is_null() {
                unsafe { afc_dictionary_free(info) };
            }
            return Ok(None);
        }
        let result = (|| {
            ok(rc, "Music file stat")?;
            if info.is_null() {
                return Err("Missing Music stat".into());
            }
            let mut map = std::collections::BTreeMap::new();
            for i in (0..128).step_by(2) {
                let key = unsafe { *info.add(i) };
                if key.is_null() {
                    break;
                }
                let val = unsafe { *info.add(i + 1) };
                if val.is_null() {
                    return Err("Incomplete Music stat".into());
                }
                let key = unsafe { CStr::from_ptr(key) }
                    .to_str()
                    .map_err(|_| "Invalid Music stat")?;
                let val = unsafe { CStr::from_ptr(val) }
                    .to_str()
                    .map_err(|_| "Invalid Music stat")?;
                if map.insert(key.to_owned(), val.to_owned()).is_some() {
                    return Err("Duplicate Music stat field".into());
                }
                if i == 126 {
                    return Err("Oversized Music stat".into());
                }
            }
            parse_stat(&map).map(Some)
        })();
        if !info.is_null() {
            unsafe { afc_dictionary_free(info) };
        }
        result
    }
    fn read_music(&mut self, file: MusicFile, output: &mut dyn Write) -> Result<(), String> {
        if file == MusicFile::Shm {
            return Err("Never read SHM content".into());
        }
        let path = Self::path(file);
        let mut handle = 0;
        ok(
            unsafe { afc_file_open(self.afc, path.as_ptr(), RDONLY, &mut handle) },
            "Music file read-only open",
        )?;
        let result = (|| {
            let mut buf = [0u8; 64 * 1024];
            loop {
                let mut read = 0;
                let rc = unsafe {
                    afc_file_read(
                        self.afc,
                        handle,
                        buf.as_mut_ptr().cast(),
                        buf.len() as u32,
                        &mut read,
                    )
                };
                if rc == END_OF_DATA && read == 0 {
                    break;
                }
                ok(rc, "Music file read")?;
                if read == 0 {
                    break;
                }
                if read as usize > buf.len() {
                    return Err("Invalid AFC transfer size".into());
                }
                output
                    .write_all(&buf[..read as usize])
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })();
        let close = ok(
            unsafe { afc_file_close(self.afc, handle) },
            "Music file close",
        );
        result.and(close)
    }
}
fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let expected = args.next().ok_or(
        "Usage: trusted_afc_capture SELECTED_FINGERPRINT --confirm-existing-trust-readonly",
    )?;
    if expected == "--help" {
        println!(
            "Experimental helper: trusted_afc_capture SELECTED_FINGERPRINT --confirm-existing-trust-readonly\nRequires separate owner permission and existing trust; creates only a private temporary DB/WAL copy. No pairing, sync or remote writes."
        );
        return Ok(());
    }
    let flag = args
        .next()
        .ok_or("Explicit existing-trust read-only consent flag required")?;
    if flag != "--confirm-existing-trust-readonly" || args.next().is_some() {
        return Err("Explicit existing-trust read-only consent flag required".into());
    }
    let fingerprint = expected.into_string().map_err(|_| "Invalid selection")?;
    if fingerprint.len() != 64
        || !fingerprint
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(
            "Use the selected lowercase device fingerprint from explicit USB discovery".into(),
        );
    }
    // Do not dump private trust material into logs or a core file. A hard
    // process deadline bounds library calls, even if the transport stalls.
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } != 0 {
        return Err("Unable to disable helper core dumps; refusing".into());
    }
    unsafe {
        idevice_set_debug_level(0);
        libusbmuxd_set_debug_level(0);
        libc::alarm(180);
    }
    let mut source = AfcSource::open(&fingerprint)?;
    let output = PathBuf::from(std::env::temp_dir())
        .join(format!("wapititune-music-copy-{}", std::process::id()));
    let report = ios_capture::capture_new(&mut source, &fingerprint, true, &output)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
    );
    eprintln!("Private local capture: {}", output.display());
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_native_music_paths_and_regular_bounded_stamps() {
        assert_eq!(
            AfcSource::path(MusicFile::Database).to_bytes(),
            b"/iTunes_Control/iTunes/MediaLibrary.sqlitedb"
        );
        assert_eq!(
            AfcSource::path(MusicFile::Wal).to_bytes(),
            b"/iTunes_Control/iTunes/MediaLibrary.sqlitedb-wal"
        );
        assert_eq!(
            AfcSource::path(MusicFile::Shm).to_bytes(),
            b"/iTunes_Control/iTunes/MediaLibrary.sqlitedb-shm"
        );
        let mut map = std::collections::BTreeMap::from([
            ("st_ifmt".into(), "S_IFREG".into()),
            ("st_size".into(), "4096".into()),
            ("st_mtime".into(), "42".into()),
            ("st_birthtime".into(), "21".into()),
        ]);
        assert_eq!(
            parse_stat(&map).unwrap(),
            FileStamp {
                size: 4096,
                modified: 42,
                created: 21
            }
        );
        map.insert("st_ifmt".into(), "S_IFLNK".into());
        assert!(parse_stat(&map).is_err());
        map.insert("st_ifmt".into(), "S_IFREG".into());
        map.remove("st_birthtime");
        assert!(parse_stat(&map).is_err());
        assert_eq!(
            fingerprint(c"0123456789ABCDEF"),
            fingerprint(c"0123456789abcdef")
        );
    }
}
