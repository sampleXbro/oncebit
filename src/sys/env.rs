//! The process environment.
use super::{command, fs, path::{from_system, resolve}};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::process::Command;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// An environment variable; unreadable text counts as missing.
pub fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// `process.cwd()`: the folder a command works in. It fails when that folder is gone.
pub fn start_dir() -> fs::IoResult<String> {
    std::env::current_dir().map(from_system).map_err(|e| {
        let (code, text) = fs::describe(&e);
        let hint = if code == "ENOENT" {
            ", the current working directory was likely removed without changing the working directory"
        } else {
            ""
        };
        fs::IoFail { code, message: format!("{code}: process.cwd failed with error {text}{hint}, uv_cwd") }
    })
}

/// The base for a relative path. Never the folder to work in: without one it is `/`.
pub fn cwd() -> String {
    start_dir().unwrap_or_else(|_| "/".into())
}

/// `os.homedir()`; empty when unknown.
pub fn home_dir() -> String {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = var(name).filter(|home| !home.is_empty()).map(Into::into);
    #[allow(deprecated)]
    let home: Option<std::path::PathBuf> = home.or_else(std::env::home_dir);
    home.map_or_else(String::new, from_system)
}

/// The home folder and its real path; none when unknown.
pub fn home_dirs() -> Vec<String> {
    let home = home_dir();
    if home.is_empty() {
        return Vec::new();
    }
    let mut dirs = vec![resolve(&cwd(), &home)];
    dirs.extend(fs::real_path(&home).ok());
    dirs
}

/// `os.tmpdir()`: no trailing slash.
pub fn temp_dir() -> String {
    let names: &[&str] = if cfg!(windows) { &["TEMP", "TMP"] } else { &["TMPDIR", "TMP", "TEMP"] };
    let dir = names.iter().find_map(|name| var(name).filter(|dir| !dir.is_empty()));
    let dir = dir.map_or_else(|| if cfg!(windows) { "C:/Windows/Temp".into() } else { "/tmp".into() }, from_system);
    if dir.len() > 1 { dir.strip_suffix('/').unwrap_or(&dir).to_string() } else { dir }
}

/// Milliseconds since 1970.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

/// `new Date().toISOString()`
pub fn now_iso() -> String {
    crate::js::date::iso(now_ms())
}

/// `YYYY-MM-DD` in UTC.
pub fn today_iso() -> String {
    crate::js::text::slice(&now_iso(), 0, 10)
}

pub fn pid() -> u32 {
    std::process::id()
}

/// `os.hostname()`, asked once; empty when unknown.
pub fn host_name() -> &'static str {
    static NAME: LazyLock<String> = LazyLock::new(|| {
        let known = if cfg!(target_os = "linux") { fs::read_text("/proc/sys/kernel/hostname").ok() } else { None };
        let ask = || command::run(&mut Command::new("hostname"), Some(Duration::from_secs(2))).stdout;
        known.unwrap_or_else(ask).trim().to_string()
    });
    &NAME
}

/// Random bits: the standard library seeds every hasher from the random source of the system.
pub fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// `crypto.randomUUID()`
pub fn random_id() -> String {
    let (a, b) = (random(), random());
    let (version, variant) = (a & 0xfff | 0x4000, b >> 48 & 0x3fff | 0x8000);
    format!("{:08x}-{:04x}-{version:04x}-{variant:04x}-{:012x}", a >> 32, a >> 16 & 0xffff, b & 0xffff_ffff_ffff)
}
