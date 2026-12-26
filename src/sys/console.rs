//! Text for people: results on stdout, notices on stderr, colours only where they are wanted.
use super::env::var;
use super::patient::Patient;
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

/// `FORCE_COLOR` decides first, then `NO_COLOR`, then whether a terminal is listening.
fn colored(terminal: bool) -> bool {
    match (var("FORCE_COLOR"), var("NO_COLOR")) {
        (Some(force), _) => force != "0" && force != "false",
        (None, Some(no)) if !no.is_empty() => false,
        _ => terminal,
    }
}

fn paint(color: &str, text: &str, terminal: bool) -> String {
    if colored(terminal) { format!("{color}{text}{RESET}") } else { text.to_string() }
}

/// Write to stdout as it is. False when nothing more can be written. A reader that went away is not our failure.
pub fn write_out(text: &str) -> bool {
    let mut out = Patient(stdout().lock());
    let Err(e) = out.write_all(text.as_bytes()).and_then(|()| out.flush()) else { return true };
    // Linux says "reset" when the reader left a socket with something unread.
    let left = matches!(e.kind(), ErrorKind::BrokenPipe | ErrorKind::ConnectionReset);
    if !left && !LOST.swap(true, Ordering::Relaxed) {
        write_err(&format!("oncebit: cannot write the output: {e}\n"));
    }
    false
}

/// Whether some output could not be written, although somebody may wait for it.
pub fn output_lost() -> bool {
    LOST.load(Ordering::Relaxed)
}

/// Write to stderr as it is.
pub fn write_err(text: &str) {
    let _ = Patient(stderr().lock()).write_all(text.as_bytes());
}

pub fn info(text: &str) {
    if !muted() {
        write_out(&format!("{}\n", paint(CYAN, text, stdout().is_terminal())));
    }
}

pub fn success(text: &str) {
    if !muted() {
        write_out(&format!("{}{text}\n", paint(GREEN, "✓ ", stdout().is_terminal())));
    }
}

pub fn warn(text: &str) {
    if !muted() {
        write_err(&format!("{}{text}\n", paint(YELLOW, "⚠ ", stderr().is_terminal())));
    }
}

pub fn error(text: &str) {
    if !muted() {
        write_err(&format!("{}{text}\n", paint(RED, "✗ ", stderr().is_terminal())));
    }
}
