mod common;

use common::{Report, golden, list, text};
use oncebit::js::Json;
use oncebit::mcp::errors::{McpError, redact_absolute_paths};

#[test]
fn a_path_in_quotes_is_hidden_with_its_spaces() {
    for (message, told) in [
        ("open '/Users/ann/My Work/app/a.json' (EACCES)", "open '<redacted>' (EACCES)"),
        ("open `C:/Users/Ann Lee/a.json`", "open `<redacted>`"),
        ("'/a b' or \"/c d\", and it's fine", "'<redacted>' or \"<redacted>\", and it's fine"),
        ("'/first line\nsecond' line", "'<redacted> line\nsecond' line"),
    ] {
        assert_eq!(redact_absolute_paths(message), told);
    }
}

#[test]
fn error_texts_do_not_tell_where_things_lie() {
    let mut report = Report::default();
    for case in list(&golden("mcp"), "paths") {
        let [message, redacted, refused] = case.as_arr().unwrap() else { panic!("{case:?}") };
        let message = text(message);
        report.check(message, redact_absolute_paths(message).as_str(), text(redacted));
        let error = McpError::new("NOT_FOUND", message, Some(Json::Null)).to_json();
        let told = |key: &str| error.get(key).and_then(Json::as_str).unwrap_or_default();
        let want = if refused.as_bool().unwrap() {
            ("IO_ERROR", redact_absolute_paths(&format!("McpError refuses absolute fs path in message: {message}")))
        } else {
            ("NOT_FOUND", message.to_string())
        };
        report.check(message, (told("code"), told("message").to_string()), want);
    }
}
