//! `oncebit init --lessons`: sets lessons up in the current folder and tells what was done.
use super::flags::{Flags, is_on};
use super::known_flags::unknown_flag;
use super::outcome::{Line, Outcome};
use crate::js::Json;
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::init::{FileChange, InitReport, hook_scaffold::HookOutcome, init_lessons};
use crate::lessons::union::driver::{DriverSetup, DriverStatus};
use crate::sys::{fs, path::{join, relative}};
use std::fmt::Display;

const LESSONS_ONLY: &str = "`oncebit init` sets up lessons only: run `oncebit init --lessons`. \
    To create a full AgentsMesh project, run `agentsmesh init`.";

const NO_PROJECT: &str = "No agentsmesh.yaml here, so `agentsmesh generate` cannot run yet. Run `agentsmesh init` first, \
    or connect your agent by hand: see the lessons guide.";

const NEXT_STEPS: [&str; 5] = [
    "    capture:  oncebit lessons add \"<rule>\" --topic <id> --new-topic --topic-summary \"<line>\" --trigger-file \"<glob>\"",
    "    recall:   oncebit lessons query --file <path> --cmd <command>",
    "    inspect:  oncebit lessons journal   |   lessons show <id>   |   lessons validate",
    "  Optional: set \"telemetry\": true in .agentsmesh/lessons/config.json to measure recall cost via `lessons stats`.",
    "Run 'agentsmesh generate' to project the new lessons rule to every target.",
];

pub fn run(flags: &Flags, cwd: &str) -> Result<Outcome> {
    let problem = if is_on(flags, "lessons") { unknown_flag("init", flags) } else { Some(LESSONS_ONLY.into()) };
    if problem.is_some() {
        return Ok(Outcome { exit: 2, error: problem, ..Outcome::default() });
    }
    if is_on(flags, "global") {
        return Err(LessonsError::other("--lessons is project-mode only. Lessons live in the project tree."));
    }
    let mut outcome = present(&init_lessons(cwd)?, cwd);
    if !fs::exists(&join(cwd, "agentsmesh.yaml")) {
        outcome.lines.push(Line::Warn(NO_PROJECT.into()));
    }
    Ok(outcome)
}

/// The report as data, and as lines with paths from the folder `cwd`.
pub fn present(report: &InitReport, cwd: &str) -> Outcome {
    Outcome::ok(data(report), lines(report, cwd))
}

/// The answer of AgentsMesh for a whole project. Only `lessons` changes here.
fn data(report: &InitReport) -> Json {
    let flag = |on: bool| Some(Json::Bool(on));
    let text = |text: &str| Some(Json::from(text));
    let none = || Some(Json::Arr(Vec::new()));
    Json::object([
        ("scope", text("project")),
        ("configFile", text("agentsmesh.yaml")),
        ("localConfigFile", text("agentsmesh.local.yaml")),
        ("detectedConfigs", none()),
        ("imported", none()),
        ("importedToolCount", Some(Json::from(0.0))),
        ("rootRuleMerged", flag(false)),
        ("sameNameCopies", none()),
        ("targets", none()),
        ("targetSource", text("explicit")),
        ("scaffoldType", text("none")),
        ("gitignoreUpdated", flag(false)),
        ("lessons", Some(lessons_data(report))),
        ("lessonsOnly", flag(true)),
    ])
}

fn lessons_data(report: &InitReport) -> Json {
    let files = |change| Some(Json::strings(report.files(change)));
    let flag = |on: bool| Some(Json::Bool(on));
    let maybe = |text: &Option<String>| Some(text.as_deref().map_or(Json::Null, Json::from));
    let (status, reason) = match &report.recall_hook {
        HookOutcome::Created => ("created", None),
        HookOutcome::Wired => ("wired", None),
        HookOutcome::Current => ("current", None),
        HookOutcome::Skipped { reason } => ("skipped", Some(Json::from(reason.as_str()))),
    };
    Json::object([
        ("created", files(FileChange::Created)),
        ("updated", files(FileChange::Updated)),
        ("skipped", files(FileChange::Kept)),
        ("rootRuleUpdated", flag(report.root_rule_updated)),
        ("gitignoreUpdated", flag(report.gitignore_updated)),
        ("gitattributesUpdated", flag(report.gitattributes_updated)),
        ("recallHookInjected", flag(matches!(status, "created" | "wired"))),
        ("recallHook", Some(Json::object([("status", Some(Json::from(status))), ("reason", reason)]))),
        ("hooksFeatureWarning", maybe(&report.hooks_feature_warning)),
        ("mergeDriver", Some(report.merge_driver.to_json())),
        ("recallHookTeamHint", maybe(&report.recall_hook_team_hint)),
    ])
}

fn done(text: impl Display) -> Line {
    Line::Success(format!("  {text}"))
}

fn note(text: impl Display) -> Line {
    Line::Info(format!("  {text}"))
}

fn warning(text: impl Display) -> Line {
    Line::Warn(format!("  {text}"))
}

fn lines(report: &InitReport, cwd: &str) -> Vec<Line> {
    let each = |change, say: fn(String) -> Line| report.files(change).map(move |path| say(relative(cwd, path)));
    let created = each(FileChange::Created, |path| done(format!("Created {path}")));
    let updated = each(FileChange::Updated, |path| done(format!("Refreshed {path} (managed — synced to the current manual)")));
    let kept = each(FileChange::Kept, |path| note(format!("Kept {path} (already current)")));
    let mut lines: Vec<Line> = created.chain(updated).chain(kept).collect();
    lines.push(if report.root_rule_updated {
        done("Injected the Lessons ritual block into .agentsmesh/rules/_root.md")
    } else {
        note(".agentsmesh/rules/_root.md already carries the current Lessons block")
    });
    if report.gitignore_updated {
        lines.push(done("Added the lessons runtime files (logs, lock, temp files) to .gitignore"));
    }
    lines.push(hook_line(&report.recall_hook));
    lines.extend([&report.recall_hook_team_hint, &report.hooks_feature_warning].into_iter().flatten().map(warning));
    if report.gitattributes_updated {
        lines.push(done(
            "Bound .agentsmesh/lessons/lessons.json to the merge driver in .gitattributes \
             (commit it so concurrent captures union-merge)",
        ));
    }
    lines.extend(driver_lines(&report.merge_driver));
    lines.push(Line::Success("Lessons subsystem ready (.agentsmesh/lessons/).".into()));
    lines.push(note("Run 'agentsmesh generate' to sync the ritual into every target."));
    lines.push(Line::Info(String::new()));
    let is_new = report.files(FileChange::Created).any(|path| path.ends_with("lessons.json"));
    lines.push(note(if is_new {
        "The graph starts empty and grows as agents capture failures. Try the loop:"
    } else {
        "Recall + capture loop:"
    }));
    lines.extend(NEXT_STEPS.map(|step| Line::Info(step.into())));
    lines
}

fn hook_line(outcome: &HookOutcome) -> Line {
    let reach = "deterministic recall on targets whose hooks can inject context";
    match outcome {
        HookOutcome::Created => done(format!("Created .agentsmesh/hooks.yaml and wired the lessons recall hook into it ({reach})")),
        HookOutcome::Wired => done(format!("Wired the lessons recall hook into .agentsmesh/hooks.yaml ({reach})")),
        HookOutcome::Current => note("Lessons recall hook in .agentsmesh/hooks.yaml is already current"),
        HookOutcome::Skipped { reason } => {
            warning(format!("Skipped the lessons recall hook: {reason}. Fix this, then re-run 'oncebit init --lessons'."))
        }
    }
}

fn driver_lines(setup: &DriverSetup) -> Vec<Line> {
    match (setup.line(), &setup.status) {
        (None, _) => Vec::new(),
        (Some(line), DriverStatus::Failed { .. } | DriverStatus::Custom { .. }) => vec![warning(line)],
        (Some(line), _) => vec![
            done(line),
            note("Each teammate's clone gets the same setup the next time they run 'agentsmesh generate'."),
        ],
    }
}
