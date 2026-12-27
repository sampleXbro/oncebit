//! The program. It consumes the same library as embedders.
#![forbid(unsafe_code)]

#[cfg(panic = "abort")]
compile_error!("The hook and the MCP server catch panics: build this program with panic = \"unwind\".");

mod exact;
mod output;
mod project_index;
mod projection;
mod storage;

use oncebit::cli::{self, Ran};
use oncebit::sys::console::{notice, output_lost};
use std::env;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Windows gives the first thread 1 MB. Deep JSON needs more than that in a debug build.
const STACK_BYTES: usize = 8 * 1024 * 1024;

fn main() {
    if cfg!(windows) {
        if let Ok(thread) = std::thread::Builder::new().stack_size(STACK_BYTES).spawn(start) {
            // A panic has printed its message by now.
            return thread.join().unwrap_or_else(|_| std::process::exit(101));
        }
    }
    start();
}

fn start() {
    let words: Vec<String> = env::args_os().skip(1).map(|word| word.to_string_lossy().into_owned()).collect();
    let (code, is_index) = match cli::run(&words) {
        Ran::Done(code) => (code, false),
        Ran::Index(command, parsed) => {
            let done = exact::run(command.name, &parsed).inspect_err(|error| notice(&error.to_string()));
            (if done.is_ok() { 0 } else { 2 }, true)
        }
    };
    // Whoever reads the answer must not take a cut one for a whole one.
    let lost = if output_lost() { if is_index { 2 } else { 1 } } else { 0 };
    std::process::exit(code.max(lost));
}
