//! Helpers for tests that compare with answers written by AgentsMesh.
#![allow(dead_code)]
pub mod random;

use oncebit::cli::{lessons, outcome::Outcome, parse::{Target, parse}, problem};
use oncebit::js::{Json, parse_json};
use oncebit::lessons::error::LessonsError;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

/// `tests/golden/<name>.json`, or the file named by `ONCEBIT_GOLDEN` for a wider local check.
pub fn golden(name: &str) -> Json {
    let path = std::env::var("ONCEBIT_GOLDEN").unwrap_or_else(|_| format!("tests/golden/{name}.json"));
    parse_json(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap()
}

/// Forgets what the shell of the developer or its agent may export: switches, a session, colours and settings of Git. A Git hook
/// names its repository in the environment, and that must never become the one under test.
pub fn clean_env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy();
            if name.starts_with("AGENTSMESH_") || name.starts_with("GIT_") || matches!(&*name, "ONCEBIT_SESSION_ID" | "ONCEBIT_TELEMETRY" | "ONCEBIT_OUTCOME_LOG" | "ONCEBIT_CONTEXT" | "CLAUDE_PROJECT_DIR" | "CLAUDE_ENV_FILE" | "CLAUDE_CODE_SESSION_ID" | "CODEX_THREAD_ID" | "FORCE_COLOR" | "NO_COLOR") {
                std::env::remove_var(&*name);
            }
        }
        std::env::set_var("GIT_CONFIG_GLOBAL", std::env::temp_dir().join("oncebit-no-such-gitconfig"));
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        std::env::set_var("GIT_EDITOR", "true");
        for person in ["AUTHOR", "COMMITTER"] {
            std::env::set_var(format!("GIT_{person}_NAME"), "t");
            std::env::set_var(format!("GIT_{person}_EMAIL"), "t@localhost");
        }
    });
}

/// Runs a command on the rules without a process of its own.
pub fn run<S: AsRef<str>>(words: &[S], cwd: &str) -> Result<Outcome, LessonsError> {
    let words: Vec<String> = words.iter().map(|word| word.as_ref().to_string()).collect();
    let parsed = parse(&words);
    let Target::Command(command) = parsed.target else { panic!("no command in {words:?}") };
    match problem(command, &parsed) {
        Some(problem) => Ok(Outcome::failed(2, problem, Json::Null)),
        None => lessons::run(command, &parsed, cwd),
    }
}

/// The non-empty list below a key.
pub fn list<'j>(value: &'j Json, key: &str) -> &'j [Json] {
    let items = value.get(key).and_then(Json::as_arr).unwrap_or_else(|| panic!("no list {key}"));
    assert!(!items.is_empty(), "{key} has no cases");
    items
}

pub fn text(value: &Json) -> &str {
    value.as_str().unwrap_or_else(|| panic!("not a text: {value:?}"))
}

/// A text field that may be missing.
pub fn field<'j>(value: &'j Json, key: &str) -> Option<&'j str> {
    value.get(key).and_then(Json::as_str)
}

/// Collects differences, so one run shows many of them.
#[derive(Default)]
pub struct Report {
    checked: usize,
    wrong: Vec<String>,
}

impl Report {
    pub fn check<T: Debug + PartialEq>(&mut self, input: impl Debug, got: T, want: T) {
        self.checked += 1;
        if got != want {
            self.wrong.push(format!("{input:?}\n   got  {got:?}\n   want {want:?}"));
        }
    }
}

impl Drop for Report {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        assert!(self.checked > 0, "nothing was compared");
        let shown = self.wrong[..self.wrong.len().min(12)].join("\n");
        assert!(self.wrong.is_empty(), "{} of {} wrong\n{shown}", self.wrong.len(), self.checked);
    }
}

/// Windows lets only some users make links, and it has no modes. A test about them ends early there.
#[cfg(unix)]
pub fn symlink(to: impl AsRef<Path>, at: impl AsRef<Path>) {
    std::os::unix::fs::symlink(to, at).unwrap();
}

#[cfg(not(unix))]
pub fn symlink(_: impl AsRef<Path>, at: impl AsRef<Path>) {
    panic!("no link for {}", at.as_ref().display());
}

#[cfg(unix)]
pub fn set_mode(path: impl AsRef<Path>, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(not(unix))]
pub fn set_mode(path: impl AsRef<Path>, mode: u32) {
    panic!("no mode {mode:o} for {}", path.as_ref().display());
}

#[cfg(unix)]
pub fn mode(path: impl AsRef<Path>) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[cfg(not(unix))]
pub fn mode(path: impl AsRef<Path>) -> u32 {
    panic!("no mode for {}", path.as_ref().display());
}

/// Root may use any file, and Windows has no modes, so tests about missing rights prove nothing there.
pub fn is_root() -> bool {
    if cfg!(not(unix)) {
        return true;
    }
    let dir = TempDir::new();
    let path = dir.write("closed", "");
    set_mode(&path, 0);
    std::fs::File::open(&path).is_ok()
}

/// Sets the time of the last change to `ms` milliseconds ago. False for a folder on Windows: the standard library
/// cannot open one.
pub fn set_age(path: &str, ms: i64) -> std::io::Result<bool> {
    let is_dir = Path::new(path).is_dir();
    if cfg!(windows) && is_dir {
        return Ok(false);
    }
    let (now, distance) = (SystemTime::now(), Duration::from_millis(ms.unsigned_abs()));
    let changed = if ms < 0 { now + distance } else { now - distance };
    // Unix opens a folder only for reading, Windows changes the time only of what is open for writing.
    let file = std::fs::OpenOptions::new().read(true).write(!is_dir).open(path)?;
    file.set_modified(changed).map(|()| true)
}

/// The pid of a process that has ended.
pub fn dead_pid() -> u32 {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oncebit")).arg("--version").stdout(Stdio::null()).spawn().unwrap();
    child.wait().unwrap();
    child.id()
}

/// `../` for each folder above an absolute path, as far as the top of its drive.
pub fn steps_to_top(path: &str) -> String {
    "../".repeat(path.split('/').filter(|part| !part.is_empty() && !part.ends_with(':')).count())
}

/// A new folder that is removed at the end of the test. Also cleans the environment.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        clean_env();
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("oncebit-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        // The real path in the form of the product: `C:/Users/…`, not `\\?\C:\Users\…`.
        let dir = oncebit::sys::fs::real_path(&oncebit::sys::path::from_system(std::env::temp_dir())).unwrap();
        let dir = PathBuf::from(dir).join(name);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// A project where AgentsMesh looks for the rules, so they belong in `.agentsmesh/lessons`.
    pub fn of_agentsmesh() -> Self {
        let dir = Self::new();
        dir.write("agentsmesh.yaml", "version: 1\n");
        dir
    }

    pub fn path(&self) -> String {
        self.0.to_string_lossy().replace('\\', "/")
    }

    pub fn join(&self, name: &str) -> String {
        format!("{}/{name}", self.path())
    }

    /// Write a file and its folders.
    pub fn write(&self, name: &str, content: &str) -> String {
        let path = self.join(name);
        std::fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        path
    }

    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.join(name)).unwrap()
    }
}

impl Default for TempDir {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What Git lost, from the two lists of the golden files. AgentsMesh does not keep the new names.
pub fn removed(deleted: Vec<String>, renamed: Vec<String>) -> Vec<(String, Option<String>)> {
    let deleted = deleted.into_iter().map(|path| (path, None));
    deleted.chain(renamed.into_iter().map(|path| (path, Some(String::new())))).collect()
}
