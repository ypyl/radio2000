#![allow(non_snake_case, unsafe_op_in_unsafe_fn, dead_code)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows::Win32::Networking::WinHttp::*;
use windows::core::PCWSTR;

use crate::appcore::{Station, resolve_stations};

pub const STATION_LIST_URL: &str =
    "https://raw.githubusercontent.com/ypyl/radio2000/main/stations.txt";
pub const MAX_LIST_BYTES: usize = 64 * 1024;
pub const MAX_STATIONS: usize = 200;
const MAX_LIST_REDIRECTS: usize = 3;
const LIST_TIMEOUT_MS: i32 = 5000;

pub fn station_list_url() -> &'static str {
    STATION_LIST_URL
}

pub fn parse_station_list(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    if bytes.len() > MAX_LIST_BYTES {
        return Err("the station list is too large".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the station list is not UTF-8")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<(String, String)> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, url)) = line.split_once('|') else {
            continue;
        };
        let name = crate::appcore::clean_text(name, 80);
        let url = url.trim();
        if name.is_empty() || !valid_station_url(url) {
            continue;
        }
        if out.iter().any(|(_, existing)| existing == url) {
            continue;
        }
        out.push((name, url.to_string()));
        if out.len() > MAX_STATIONS {
            return Err("the station list has too many stations".into());
        }
    }
    if out.is_empty() {
        return Err("the station list has no usable station".into());
    }
    Ok(out)
}

pub fn valid_station_url(url: &str) -> bool {
    if url.is_empty() || url.len() > 512 {
        return false;
    }
    if !url.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return false;
    }
    let rest = if let Some(r) = url.strip_prefix("https://") {
        r
    } else if let Some(r) = url.strip_prefix("http://") {
        r
    } else {
        return false;
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty()
        || authority.contains('?')
        || authority.contains('#')
        || authority.contains('@')
        || authority.contains('[')
        || authority.contains(']')
    {
        return false;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => match p.parse::<u16>() {
            Ok(n) if n > 0 => (h, Some(n)),
            _ => return false,
        },
        None => (authority, None),
    };
    if host.is_empty() || host.len() > 253 || !path.starts_with('/') {
        return false;
    }
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" || lower.ends_with(".localhost") || lower.ends_with(".local") {
        return false;
    }
    if host
        .bytes()
        .any(|b| !(b.is_ascii_alphanumeric() || b == b'.' || b == b'-'))
    {
        return false;
    }
    if !host.contains('.') || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return false;
    }
    let numeric_host = host.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    if numeric_host {
        let Ok(ip) = host.parse::<std::net::Ipv4Addr>() else {
            return false;
        };
        if ip.is_loopback()
            || ip.is_private()
            || ip.is_link_local()
            || ip.is_unspecified()
            || ip.is_multicast()
            || ip.is_broadcast()
        {
            return false;
        }
    } else {
        for label in host.split('.') {
            if label.is_empty() || label.starts_with('-') || label.ends_with('-') {
                return false;
            }
        }
    }
    let _ = port;
    true
}

pub fn resolve_list(entries: &[(String, String)]) -> Vec<Station> {
    resolve_stations(entries)
}

fn split_list_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else {
        let r = url.strip_prefix("http://")?;
        (false, r)
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], rest[i..].to_string()),
        None => (rest, "/".to_string()),
    };
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (authority.to_string(), if secure { 443 } else { 80 }),
    };
    if host.is_empty() || host.contains('[') || host.contains(']') {
        return None;
    }
    Some((secure, host, port, path))
}

fn list_url_allowed(url: &str, test_mode: bool) -> bool {
    let Some((secure, host, port, _)) = split_list_url(url) else {
        return false;
    };
    if test_mode {
        return secure || (host == "127.0.0.1" && port != 0);
    }
    secure && valid_station_url(url)
}

pub fn is_secure_list_url(url: &str) -> bool {
    matches!(split_list_url(url), Some((true, _, _, _)))
}

pub fn resolve_list_location(
    secure: bool,
    host: &str,
    port: u16,
    path: &str,
    location: &str,
) -> Result<String, String> {
    let loc = location.trim();
    if loc.is_empty() {
        return Err("the station list redirected without an address".into());
    }
    let scheme = if secure { "https" } else { "http" };
    let default_port = if secure { 443 } else { 80 };
    let origin = if port != default_port {
        format!("{}://{}:{}", scheme, host, port)
    } else {
        format!("{}://{}", scheme, host)
    };
    let target = if loc.starts_with("http://") || loc.starts_with("https://") {
        loc.to_string()
    } else if loc.starts_with('/') {
        format!("{}{}", origin, loc)
    } else {
        let dir = match path.rfind('/') {
            Some(i) => &path[..=i],
            None => "/",
        };
        format!("{}{}{}", origin, dir, loc)
    };
    if split_list_url(&target).is_none() {
        return Err("the station list redirected to an address that could not be read".into());
    }
    Ok(target)
}

unsafe fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

unsafe fn query_headers(req: *mut c_void) -> String {
    let mut len = 0u32;
    let _ = WinHttpQueryHeaders(
        req,
        WINHTTP_QUERY_RAW_HEADERS_CRLF,
        PCWSTR::null(),
        None,
        &mut len,
        null_mut(),
    );
    if len == 0 || len > 64 * 1024 {
        return String::new();
    }
    let mut buf = vec![0u16; (len as usize) / 2 + 2];
    let mut got = (buf.len() * 2) as u32;
    if WinHttpQueryHeaders(
        req,
        WINHTTP_QUERY_RAW_HEADERS_CRLF,
        PCWSTR::null(),
        Some(buf.as_mut_ptr() as *mut c_void),
        &mut got,
        null_mut(),
    )
    .is_err()
    {
        return String::new();
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

struct Handles {
    session: *mut c_void,
    conn: *mut c_void,
    req: *mut c_void,
}

impl Drop for Handles {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.req);
            let _ = WinHttpCloseHandle(self.conn);
            let _ = WinHttpCloseHandle(self.session);
        }
    }
}

fn fetch_station_list_mode(url: &str, test_mode: bool) -> Result<Vec<(String, String)>, String> {
    if !list_url_allowed(url, test_mode) {
        return Err("the station list must be fetched over HTTPS".into());
    }
    let mut current = url.to_string();
    let mut redirects = 0usize;
    loop {
        let Some((secure, host, port, path)) = split_list_url(&current) else {
            return Err("the station list address could not be read".into());
        };
        if !secure && !(test_mode && host == "127.0.0.1") {
            return Err("the station list must be fetched over HTTPS".into());
        }
        let (status, location, body) = unsafe { http_get(&host, port, &path, secure)? };
        if [301u32, 302, 303, 307, 308].contains(&status) {
            if redirects >= MAX_LIST_REDIRECTS {
                return Err("the station list redirected too many times".into());
            }
            let target = resolve_list_location(secure, &host, port, &path, &location)?;
            if !list_url_allowed(&target, test_mode) {
                return Err("the station list must be fetched over HTTPS".into());
            }
            redirects += 1;
            current = target;
            continue;
        }
        if status != 200 {
            return Err(format!("the station list answered {}", status));
        }
        return parse_station_list(&body);
    }
}

pub fn fetch_station_list(url: &str) -> Result<Vec<(String, String)>, String> {
    fetch_station_list_mode(url, false)
}

#[cfg(test)]
pub fn fetch_station_list_for_test(url: &str) -> Result<Vec<(String, String)>, String> {
    fetch_station_list_mode(url, true)
}

unsafe fn http_get(
    host: &str,
    port: u16,
    path: &str,
    secure: bool,
) -> Result<(u32, String, Vec<u8>), String> {
    let session = WinHttpOpen(
        windows::core::w!("radio-2000/0.4.0"),
        WINHTTP_ACCESS_TYPE_NO_PROXY,
        PCWSTR::null(),
        PCWSTR::null(),
        0,
    );
    if session.is_null() {
        return Err("the station list service could not be reached".into());
    }
    let _ = WinHttpSetTimeouts(
        session,
        LIST_TIMEOUT_MS,
        LIST_TIMEOUT_MS,
        LIST_TIMEOUT_MS,
        LIST_TIMEOUT_MS,
    );
    let host_w = wide(host);
    let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0);
    if conn.is_null() {
        let _ = WinHttpCloseHandle(session);
        return Err("the station list service could not be reached".into());
    }
    let path_w = wide(path);
    let req = WinHttpOpenRequest(
        conn,
        windows::core::w!("GET"),
        PCWSTR(path_w.as_ptr()),
        PCWSTR::null(),
        PCWSTR::null(),
        null(),
        WINHTTP_OPEN_REQUEST_FLAGS(if secure { WINHTTP_FLAG_SECURE.0 } else { 0 }),
    );
    if req.is_null() {
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
        return Err("the station list service could not be reached".into());
    }
    let guard = Handles { session, conn, req };
    let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_le_bytes();
    let _ = WinHttpSetOption(
        Some(guard.req),
        WINHTTP_OPTION_REDIRECT_POLICY,
        Some(&policy),
    );
    let hdr = wide("Accept: text/plain\r\n");
    let _ = WinHttpAddRequestHeaders(
        guard.req,
        &hdr[..hdr.len() - 1],
        WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
    );
    if WinHttpSendRequest(guard.req, None, None, 0, 0, 0).is_err()
        || WinHttpReceiveResponse(guard.req, null_mut()).is_err()
    {
        return Err("the station list could not be reached".into());
    }
    let mut status = 0u32;
    let mut sl = 4u32;
    let _ = WinHttpQueryHeaders(
        guard.req,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        PCWSTR::null(),
        Some(&mut status as *mut _ as *mut c_void),
        &mut sl,
        null_mut(),
    );
    let headers = query_headers(guard.req);
    let mut location = String::new();
    for line in headers.lines() {
        if let Some((k, v)) = line.split_once(':')
            && k.eq_ignore_ascii_case("location")
        {
            location = v.trim().to_string();
        }
    }
    if [301u32, 302, 303, 307, 308].contains(&status) || status != 200 {
        return Ok((status, location, Vec::new()));
    }
    let mut body = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let mut avail = 0u32;
        if WinHttpQueryDataAvailable(guard.req, &mut avail).is_err() {
            return Err("the station list could not be read".into());
        }
        if avail == 0 {
            break;
        }
        let want = avail.min(buf.len() as u32) as usize;
        let mut got = 0u32;
        if WinHttpReadData(
            guard.req,
            buf.as_mut_ptr() as *mut c_void,
            want as u32,
            &mut got,
        )
        .is_err()
        {
            return Err("the station list could not be read".into());
        }
        if got == 0 {
            break;
        }
        if body.len() + got as usize > MAX_LIST_BYTES {
            return Err("the station list is too large".into());
        }
        body.extend_from_slice(&buf[..got as usize]);
    }
    Ok((status, location, body))
}

pub fn cache_path() -> String {
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.is_empty()
    {
        return format!("{}\\radio2000\\stations.txt", appdata);
    }
    String::new()
}

pub fn load_startup_stations(cache_path: &str) -> Vec<Station> {
    load_cached_station_list(cache_path).unwrap_or_else(crate::appcore::builtin_station_list)
}

pub fn load_cached_station_list(path: &str) -> Option<Vec<Station>> {
    use std::io::Read;
    if path.is_empty() {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take((MAX_LIST_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > MAX_LIST_BYTES {
        return None;
    }
    let entries = parse_station_list(&bytes).ok()?;
    Some(resolve_stations(&entries))
}

pub fn save_cached_station_list(path: &str, entries: &[(String, String)]) -> bool {
    use std::io::Write;
    if path.is_empty() {
        return false;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut text = String::from("# radio2000 stations\n");
    for (name, url) in entries {
        text.push_str(&format!("{} | {}\n", name, url));
    }
    let tmp = format!("{}.tmp", path);
    let Ok(mut file) = std::fs::File::create(&tmp) else {
        return false;
    };
    let ok = file.write_all(text.as_bytes()).is_ok() && file.sync_all().is_ok();
    drop(file);
    if !ok || std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    true
}
