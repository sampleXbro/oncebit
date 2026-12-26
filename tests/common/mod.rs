//! Helpers for tests that compare with answers written by AgentsMesh.
#![allow(dead_code)]
use oncebit::js::{Json, parse_json};
use std::fmt::Debug;
use std::path::PathBuf;
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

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
            if name.starts_with("AGENTSMESH_") || name.starts_with("GIT_") || matches!(&*name, "CLAUDE_PROJECT_DIR" | "CLAUDE_ENV_FILE" | "CLAUDE_CODE_SESSION_ID" | "CODEX_THREAD_ID" | "FORCE_COLOR" | "NO_COLOR") {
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

/// Root may use any file, so tests about missing rights prove nothing there.
#[cfg(unix)]
pub fn is_root() -> bool {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    let path = dir.write("closed", "");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0)).unwrap();
    std::fs::File::open(&path).is_ok()
}

/// A new folder that is removed at the end of the test. Also cleans the environment.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        clean_env();
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("oncebit-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let dir = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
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
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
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
