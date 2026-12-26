//! Which line of a failed command names the error, against AgentsMesh.
mod common;

use common::{Report, golden, list, text};
use oncebit::lessons::text::error_class::error_class;

#[test]
fn the_same_line_names_the_error() {
    let (golden, mut report) = (golden("error-class"), Report::default());
    for case in list(&golden, "outputs") {
        let [output, class, of_command] = case.as_arr().unwrap() else { panic!("{case:?}") };
        report.check((output, "text"), error_class(text(output), false).as_deref(), class.as_str());
        report.check((output, "command"), error_class(text(output), true).as_deref(), of_command.as_str());
    }
}

/// A search that starts anew at every character or line needs minutes for these outputs.
#[test]
fn long_outputs_take_one_pass() {
    let long = |unit: &str, end: &str| format!("Exit code 1\n{}\n{end}", unit.repeat(50_000));
    let class = |text: &str| error_class(text, true);
    let end = "error: at the end";
    for unit in ["-/ ", "- ", "a_", "a ", "error ", "status 404 ", "::", " > ", "\"", "Test::a", "plain words\n", "- a_ b\n"] {
        assert_eq!(class(&long(unit, end)).as_deref(), Some(end), "{unit:?}");
    }
    let quiet = long("error:\n", "abc");
    assert_eq!(class(&quiet).as_deref(), Some("abc"));
}
