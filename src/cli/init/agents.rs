//! The answer for a project whose agents Oncebit connects itself.
use super::{first_steps, paths};
use crate::cli::outcome::Line;
use crate::js::Json;
use crate::lessons::graph::place::Place;
use crate::lessons::init::{FileChange, InitReport, agents::Agent};
use crate::lessons::union::driver::DriverStatus;
use crate::sys::{launcher::shell_finds, path::relative};

const INSTALL: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "#install");
const OTHER_AGENTS: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/lessons.md#use-the-mcp-server");

pub(super) fn data(report: &InitReport, agents: &[&Agent]) -> Json {
    let flag = |on: bool| Some(Json::Bool(on));
    let lessons = Json::object([
        ("created", paths(report, FileChange::Created)),
        ("updated", paths(report, FileChange::Updated)),
        ("skipped", paths(report, FileChange::Kept)),
        ("gitignoreUpdated", flag(report.gitignore_updated)),
        ("gitattributesUpdated", flag(report.gitattributes_updated)),
        ("mergeDriver", Some(report.merge_driver.to_json())),
    ]);
    Json::object([
        ("scope", Some(Json::from("project"))),
        ("agents", Some(Json::strings(agents.iter().map(|agent| agent.name)))),
        ("lessons", Some(lessons)),
        ("warnings", Some(Json::strings(&report.warnings))),
    ])
}

pub(super) fn lines(report: &InitReport, agents: &[&Agent], cwd: &str) -> Vec<Line> {
    let each = |change, word: &'static str| report.files(change).map(move |path| Line::Success(format!("{word} {}", relative(cwd, path))));
    let mut lines: Vec<Line> = each(FileChange::Created, "Created").chain(each(FileChange::Updated, "Updated")).collect();
    let is_same = lines.is_empty() && report.warnings.is_empty();
    lines.extend(driver_line(report));
    lines.extend(report.warnings.iter().cloned().map(Line::Warn));
    let names: Vec<&str> = agents.iter().map(|agent| agent.title).collect();
    let graph = Place::of(cwd).graph();
    lines.push(match names.split_last() {
        None => Line::Warn(format!(
            "No agent is connected. Name yours, for example `oncebit init --agent claude`. It knows claude, codex, cursor, gemini and \
             copilot. For other agents there is the MCP server: {OTHER_AGENTS}"
        )),
        Some(_) if is_same => Line::Success(format!("Everything is up to date for {}. The rules are in {graph}.", listed(&names))),
        Some(_) => Line::Success(format!("Oncebit is ready for {}. The rules are in {graph}.", listed(&names))),
    });
    lines.push(Line::Info(String::new()));
    if !is_same {
        lines.extend(agents.iter().filter_map(|agent| agent.next).map(|next| Line::Info(next.into())));
        lines.push(Line::Info("Commit these files. Each teammate installs Oncebit and runs `oncebit init` once, for the merge driver.".into()));
    }
    lines.extend(first_steps());
    lines
}

/// `A`, `A and B`, `A, B and C`.
fn listed(names: &[&str]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

fn driver_line(report: &InitReport) -> Option<Line> {
    let setup = &report.merge_driver;
    match &setup.status {
        _ if !shell_finds("oncebit") => Some(Line::Warn(format!(
            "`oncebit` is not on your PATH (npx and package scripts do not count), so neither your agent nor Git can start it. \
             Install it for your whole computer, then run `oncebit init` again: {INSTALL}"
        ))),
        DriverStatus::Unchanged => None,
        DriverStatus::Configured | DriverStatus::Updated => Some(Line::Success("Git joins the rules of two branches in this clone from now on".into())),
        DriverStatus::Skipped => Some(Line::Info("This is no Git repository yet. Run `oncebit init` again after `git init`, then Git can join the rules of two branches.".into())),
        DriverStatus::Custom { .. } | DriverStatus::Failed { .. } => setup.line().map(Line::Warn),
    }
}
