//! `oncebit hook`: reads the payload of an agent host from stdin and prints the answer for the agent.
use super::Call;
use crate::cli::flags::string;
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, stringify::ascii_json};
use crate::lessons::error::Result;
use crate::lessons::hook::{HookOptions, hook_output};
use crate::sys::patient::Patient;
use std::io::{IsTerminal, Read, copy, sink, stdin};
use std::panic::{catch_unwind, set_hook};

/// A payload is small. This stops a sender that never ends from filling the memory.
const MAX_STDIN_BYTES: u64 = 1_000_000;

/// Whatever goes wrong, the host gets an empty answer and no error.
pub fn run(call: &Call) -> Result<Outcome> {
    let options = HookOptions { is_fixed: string(call.flags, "root").is_some(), notice: string(call.flags, "notice") };
    set_hook(Box::new(|_| {}));
    let answer = catch_unwind(|| hook_output(&read_payload(), call.cwd, options)).unwrap_or_default();
    // PowerShell can read the output of a program in an old code page.
    let shown = if cfg!(windows) { ascii_json(&answer.output) } else { answer.output.clone() };
    let line = (!shown.is_empty()).then(|| Line::Raw(format!("{shown}\n")));
    let data = Json::object([("output", Some(Json::Str(answer.output)))]);
    Ok(Outcome { exit: answer.exit, ..Outcome::ok(data, line.into_iter().collect()) })
}

/// For a hook that has nothing to say. It still reads its input, or the sender would fail with a broken pipe.
pub fn skip_payload() {
    read_payload();
}

/// The text on stdin, or none when a person is typing there, when it cannot be read or is too long. The
/// rest of a long text is read too, or the sender would fail with a broken pipe.
fn read_payload() -> String {
    if stdin().is_terminal() {
        return String::new();
    }
    let mut input = Patient(stdin().lock());
    let mut bytes = Vec::new();
    let read = input.by_ref().take(MAX_STDIN_BYTES + 1).read_to_end(&mut bytes);
    if read.is_ok_and(|length| length as u64 <= MAX_STDIN_BYTES) {
        return String::from_utf8_lossy(&bytes).into_owned();
    }
    let _ = copy(&mut input, &mut sink());
    String::new()
}
