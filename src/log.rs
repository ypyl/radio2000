use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

struct Logger {
    file: Option<File>,
    path: PathBuf,
}
static LOGGER: Mutex<Logger> = Mutex::new(Logger {
    file: None,
    path: PathBuf::new(),
});

pub fn log_path() -> PathBuf {
    LOGGER.lock().unwrap().path.clone()
}

pub fn log_open_at(path: &std::path::Path) -> bool {
    let mut g = LOGGER.lock().unwrap();
    g.file = None;
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .share_mode(0x1 | 0x2) // FILE_SHARE_READ | FILE_SHARE_WRITE
        .open(path)
        .ok();
    if file.is_none() {
        g.path.clear();
        return false;
    }
    g.file = file;
    g.path = path.to_path_buf();
    let mut t = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut t);
    }
    if let Some(f) = g.file.as_mut() {
        let _ = write!(
            f,
            "\u{FEFF}=== radio2000 session {:04}-{:02}-{:02} {:02}:{:02}:{:02} pid={} ===\r\n",
            t.wYear,
            t.wMonth,
            t.wDay,
            t.wHour,
            t.wMinute,
            t.wSecond,
            std::process::id()
        );
        let _ = f.flush();
    }
    true
}

pub fn log_open() {
    let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA"));
    let Some(base) = base else {
        return;
    };
    let dir = PathBuf::from(base).join("radio2000");
    let _ = fs::create_dir_all(&dir);
    log_open_at(&dir.join("radio2000.log"));
}

pub fn log_line(text: &str) {
    let mut g = LOGGER.lock().unwrap();
    let Some(f) = g.file.as_mut() else {
        return;
    };
    let mut t = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut t);
    }
    let clean: String = text
        .chars()
        .map(|c| {
            if c == '\r' || c == '\n' || (c < ' ' && c != '\t') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let _ = write!(
        f,
        "[{:02}:{:02}:{:02}.{:03}] {}\r\n",
        t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, clean
    );
    let _ = f.flush();
}

pub fn log_close() {
    let mut g = LOGGER.lock().unwrap();
    g.file = None;
}
