//! Text for people: results on stdout, notices on stderr, colours only where they are wanted.
use crate::host::NAME;
use super::env::var;
use super::patient::Patient;
use std::borrow::Cow;
use std::io::{ErrorKind, IsTerminal, Write, stderr, stdout};
use std::sync::atomic::{AtomicBool, Ordering};

/// Set by `--json`: stdout then holds one JSON document and stderr stays empty.
static MUTED: AtomicBool = AtomicBool::new(false);
/// Set when a part of the output is lost.
static LOST: AtomicBool = AtomicBool::new(false);

const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";

pub fn mute() {
    MUTED.store(true, Ordering::Relaxed);
}

fn muted() -> bool {
    MUTED.load(Ordering::Relaxed)
}

/// `FORCE_COLOR` decides first, then `NO_COLOR`, then whether a terminal is listening. The old console of Windows shows the
/// codes as text, and to switch them on needs unsafe code. So there a colour needs a sign of a newer terminal.
pub fn wants_colors(terminal: bool, windows: bool, var: impl Fn(&str) -> Option<String>) -> bool {
    let is_newer = || {
        let is_set = |name: &&str| var(name).is_some();
        ["WT_SESSION", "TERM", "TERM_PROGRAM", "ANSICON"].iter().any(is_set) || var("ConEmuANSI").as_deref() == Some("ON")
    };
    match (var("FORCE_COLOR"), var("NO_COLOR")) {
        (Some(force), _) => force != "0" && force != "false",
        (None, Some(no)) if !no.is_empty() => false,
        _ => terminal && (!windows || is_newer()),
    }
}

fn paint(color: &str, text: &str, terminal: bool) -> String {
    if wants_colors(terminal, cfg!(windows), var) { format!("{color}{text}{RESET}") } else { text.to_string() }
}

/// Texts from a project can hold codes for the terminal. A terminal gets none of them, a program gets every byte.
pub fn harmless(text: &str, terminal: bool) -> Cow<'_, str> {
    let is_code = |c: char| c.is_control() && !matches!(c, '\n' | '\t');
    if terminal && text.contains(is_code) { text.replace(is_code, "").into() } else { text.into() }
}

fn for_out(text: &str) -> Cow<'_, str> {
    harmless(text, stdout().is_terminal())
}

fn for_err(text: &str) -> Cow<'_, str> {
    harmless(text, stderr().is_terminal())
}

/// Write to stdout as it is. False when nothing more can be written. A reader that went away is not our failure.
pub fn write_out(text: &str) -> bool {
    let mut out = Patient(stdout().lock());
    let Err(e) = out.write_all(text.as_bytes()).and_then(|()| out.flush()) else { return true };
    // Linux says "reset" when the reader left a socket with something unread.
    let left = matches!(e.kind(), ErrorKind::BrokenPipe | ErrorKind::ConnectionReset);
    if !left && !LOST.swap(true, Ordering::Relaxed) {
        notice(&format!("cannot write the output: {e}"));
    }
    false
}

/// Whether some output could not be written, although somebody may wait for it.
pub fn output_lost() -> bool {
    LOST.load(Ordering::Relaxed)
}

/// Write to stderr as it is.
fn write_err(text: &str) {
    let _ = Patient(stderr().lock()).write_all(text.as_bytes());
}

/// A text without a mark or a line end.
pub fn raw(text: &str) {
    write_out(&for_out(text));
}

/// A line on stderr, also with `--json`.
pub fn notice(text: &str) {
    write_err(&format!("{NAME}: {}\n", for_err(text)));
}

pub fn info(text: &str) {
    if !muted() {
        write_out(&format!("{}\n", paint(CYAN, &for_out(text), stdout().is_terminal())));
    }
}

pub fn success(text: &str) {
    if !muted() {
        write_out(&format!("{}{}\n", paint(GREEN, "✓ ", stdout().is_terminal()), for_out(text)));
    }
}

pub fn warn(text: &str) {
    if !muted() {
        write_err(&format!("{}{}\n", paint(YELLOW, "⚠ ", stderr().is_terminal()), for_err(text)));
    }
}

pub fn error(text: &str) {
    if !muted() {
        write_err(&format!("{}{}\n", paint(RED, "✗ ", stderr().is_terminal()), for_err(text)));
    }
}
