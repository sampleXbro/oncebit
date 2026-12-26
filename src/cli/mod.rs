//! The commands that work on the AgentsMesh lessons graph: `lessons`, `init` and `mcp`.
pub mod args;
pub mod flags;
pub mod help;
pub mod init;
mod known_flags;
pub mod lessons;
pub mod outcome;
pub mod usage;

use crate::sys::{console, env};
use outcome::Outcome;

/// Run one of our commands and return its exit code; `None` for a command that is not ours.
///
/// `oncebit agentsmesh lessons hook` is `oncebit lessons hook`: AgentsMesh finds the recall hook in
/// hooks.yaml by the words `agentsmesh lessons hook`, and wires it only where an agent reads its answer.
pub fn run(argv: &[String]) -> Option<i32> {
    let argv = argv.strip_prefix(&["agentsmesh".to_string()]).unwrap_or(argv);
    let parsed = args::parse(argv);
    let command = parsed.command.as_str();
    if !matches!(command, "lessons" | "init" | "mcp") {
        return None;
    }
    if flags::is_on(&parsed.flags, "help") {
        console::info(&help::command_help(command, parsed.args.first().map(String::as_str)));
        return Some(0);
    }
    let json = flags::is_on(&parsed.flags, "json");
    if json {
        console::mute();
    }
    let cwd = match env::start_dir() {
        Ok(cwd) => cwd,
        Err(e) => return Some(Outcome::crash(&e.into()).finish(command, json)),
    };
    let result = match command {
        "init" => init::run(&parsed.flags, &cwd),
        "mcp" => return Some(crate::mcp::serve(cwd)),
        _ => lessons::run(&parsed.flags, &parsed.args, &cwd),
    };
    Some(result.unwrap_or_else(|e| Outcome::crash(&e)).finish(command, json))
}
