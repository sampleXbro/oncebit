//! The process environment.
use super::{command, fs, path::{from_system, from_windows, resolve, same_path}};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::process::Command;
use std::sync::{LazyLock, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// An environment variable; unreadable text counts as missing.
pub fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// The folder that `start_in` chose, as it was named: a link in it stays.
static CHOSEN: OnceLock<String> = OnceLock::new();

/// Goes on in another folder, as if the program had been started there. A relative one begins where we are.
pub fn start_in(folder: &str) -> Result<(), String> {
    let folder = absolute(&from_system(folder));
    std::env::set_current_dir(&folder).map_err(|_| format!("--root: {folder} is not a folder"))?;
    let _ = CHOSEN.set(folder);
    Ok(())
}

/// `process.cwd()`: the folder a command works in. It fails when that folder is gone.
pub fn start_dir() -> fs::IoResult<String> {
    if let Some(folder) = CHOSEN.get() {
        return Ok(folder.clone());
    }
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

/// `path.resolve(path)`. The working folder is asked for only when the path needs it: macOS opens folders to find it.
/// On Windows `/x` needs its drive.
pub fn absolute(path: &str) -> String {
    let complete = cfg!(unix) && path.starts_with('/');
    resolve(&if complete { String::new() } else { cwd() }, path)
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
    let mut dirs = vec![absolute(&home)];
    dirs.extend(fs::real_path(&home).ok());
    dirs
}

/// Whether `dir` is one of the folders in `homes`.
pub fn is_home(homes: &[String], dir: &str) -> bool {
    homes.iter().any(|home| same_path(home, dir, cfg!(windows)))
}

/// `os.tmpdir()`: no trailing slash.
pub fn temp_dir() -> String {
    temp_dir_of(cfg!(windows), var)
}

/// The temp folder that these variables name.
pub fn temp_dir_of(windows: bool, var: impl Fn(&str) -> Option<String>) -> String {
    let named = |names: &[&str]| names.iter().find_map(|name| var(name).filter(|dir| !dir.is_empty()));
    let dir = if windows {
        let system = || format!("{}/temp", named(&["SystemRoot", "windir"]).unwrap_or_else(|| "C:/Windows".into()));
        from_windows(&named(&["TEMP", "TMP"]).unwrap_or_else(system))
    } else {
        named(&["TMPDIR", "TMP", "TEMP"]).unwrap_or_else(|| "/tmp".into())
    };
    // `C:` alone is the current folder of that drive.
    let is_top = dir == "/" || windows && dir.ends_with(":/");
    dir.strip_suffix('/').filter(|_| !is_top).map_or_else(|| dir.clone(), str::to_string)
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

/// Whether this Linux runs inside Windows.
pub fn is_wsl() -> bool {
    let kernel = || fs::read_text("/proc/sys/kernel/osrelease").unwrap_or_default();
    cfg!(target_os = "linux") && kernel().to_ascii_lowercase().contains("microsoft")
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
