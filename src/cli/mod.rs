//! The command line. One table describes all commands; the parser, the checks and the help read it.
pub mod check;
pub mod commands;
pub mod flags;
pub mod help;
pub mod init;
pub mod lessons;
mod host;
mod mcp;
pub mod outcome;
pub mod parse;
pub mod spec;

use crate::host::ME;
use crate::js::Json;
use crate::sys::{console, env};
use flags::is_on;
use outcome::{Line, Outcome};
use parse::{Parsed, Target, parse};
use spec::Command;

pub enum Ran {
    /// The command is done and this is its exit code.
    Done(i32),
    /// A checked command of the exact index. Its store belongs to the binary.
    Index(&'static Command, Parsed),
}

/// Runs a command and prints its answer.
pub fn run(argv: &[String]) -> Ran {
    let parsed = parse(argv);
    if is_on(&parsed.flags, "version") {
        console::write_out(concat!(env!("CARGO_PKG_VERSION"), "\n"));
        return Ran::Done(0);
    }
    let is_driver = matches!(&parsed.target, Target::Command(command) if command.name == "merge-driver");
    let settled = host::settle(&parsed.flags, is_driver);
    let command = match &parsed.target {
        Target::Command(command) => *command,
        other => return Ran::Done(without_command(&parsed, other)),
    };
    if is_on(&parsed.flags, "help") {
        console::info(&help::command_help(command));
        return Ran::Done(0);
    }
    let json = is_on(&parsed.flags, "json");
    if json {
        console::mute();
    }
    let name = if parsed.is_old { "lessons" } else { command.name };
    let wrong_setting = settled.as_ref().err().filter(|_| !is_called(command));
    if let Some(problem) = problem(command, &parsed).or(wrong_setting.cloned()) {
        return Ran::Done(Outcome::failed(2, problem, Json::Null).finish(name, json));
    }
    if command.name.starts_with("index ") {
        return Ran::Index(command, parsed);
    }
    // The rules of another folder would be worse than none.
    if command.name == "hook" && settled.is_err() {
        lessons::hook::skip_payload();
        return Ran::Done(0);
    }
    let cwd = match env::start_dir() {
        Ok(cwd) => cwd,
        Err(e) => return Ran::Done(Outcome::crash(&e.into()).finish(name, json)),
    };
    let result = match command.name {
        "init" => init::run(&parsed.flags, &cwd),
        "mcp" => return Ran::Done(crate::mcp::serve(mcp::served_folder(&parsed.flags, cwd))),
        _ => lessons::run(command, &parsed, &cwd),
    };
    Ran::Done(result.unwrap_or_else(|e| Outcome::crash(&e)).finish(name, json))
}

/// An agent and Git call these two, and a failure there stops their work.
fn is_called(command: &Command) -> bool {
    matches!(command.name, "hook" | "merge-driver")
}

/// Why the line is refused. An option of a later version changes nothing for a hook.
pub fn problem(command: &Command, parsed: &Parsed) -> Option<String> {
    if is_called(command) { None } else { check::problem(parsed, command, cfg!(windows)) }
}

/// The list of commands, or a line that names none we know.
fn without_command(parsed: &Parsed, target: &Target) -> i32 {
    let json = is_on(&parsed.flags, "json");
    let done = match (target, &parsed.unknown) {
        (Target::Unknown(name), _) => Outcome::failed(2, check::unknown_command(name), Json::Null),
        (_, Some(option)) => Outcome::failed(2, format!("Unknown option {option}. Run `{ME} --help` to see all commands."), Json::Null),
        (Target::IndexOverview, _) => Outcome::ok(Json::Null, vec![Line::Info(help::index_overview())]),
        _ => Outcome::ok(Json::Null, vec![Line::Info(help::overview())]),
    };
    done.finish(if parsed.is_old { "lessons" } else { "help" }, json)
}
