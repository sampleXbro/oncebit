//! What a client is told when a tool fails: a code, a text and details, but never where things lie on this machine.
use crate::js::{Json, Regex};
use crate::lessons::error::LessonsError;
use std::sync::LazyLock;

pub type Result<T> = std::result::Result<T, McpError>;

static ABSOLUTE_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|\s)\/[A-Za-z]|^[A-Z]:[\\/]", ""));
static QUOTED_POSIX: LazyLock<Regex> = LazyLock::new(|| quoted(r"\/"));
static QUOTED_WINDOWS: LazyLock<Regex> = LazyLock::new(|| quoted(r"[A-Z]:[\\/]"));
/// A slash that starts a word; `origin/main` and `src/cli` stay.
static POSIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(^|[^\w.-])\/[A-Za-z][^\s'"`<>()]*"#, "u"));
static WINDOWS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[A-Z]:[\\/][^\s'"`<>()]*"#, "u"));

/// A path between two equal quotes, which may hold spaces.
fn quoted(start: &str) -> Regex {
    Regex::new(&["'", "\"", "`"].map(|quote| format!(r#"({quote}){start}[^'"`\r\n]+{quote}"#)).join("|"), "u")
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpError {
    code: &'static str,
    message: String,
    details: Option<Json>,
}

impl McpError {
    /// A message that names an absolute path is refused: the client gets a plain failure instead.
    pub fn new(code: &'static str, message: impl Into<String>, details: Option<Json>) -> Self {
        let message = message.into();
        if ABSOLUTE_PATH.is_match(&message) {
            return Self::failure(&format!("McpError refuses absolute fs path in message: {message}"));
        }
        Self { code, message, details }
    }

    /// A failure without a code of its own, such as a file that cannot be written.
    pub fn failure(message: &str) -> Self {
        Self { code: "IO_ERROR", message: redact_absolute_paths(message), details: None }
    }

    pub fn to_json(&self) -> Json {
        Json::object([
            ("code", Some(Json::from(self.code))),
            ("message", Some(Json::from(self.message.as_str()))),
            ("details", self.details.clone()),
        ])
    }
}

impl From<LessonsError> for McpError {
    fn from(error: LessonsError) -> Self {
        Self::failure(&error.message)
    }
}

/// Replace every absolute path in a text by `<redacted>`.
pub fn redact_absolute_paths(message: &str) -> String {
    let message = QUOTED_POSIX.replace_all(message, "$1$2$3<redacted>$1$2$3");
    let message = QUOTED_WINDOWS.replace_all(&message, "$1$2$3<redacted>$1$2$3");
    WINDOWS.replace_all(&POSIX.replace_all(&message, "$1<redacted>"), "<redacted>")
}
