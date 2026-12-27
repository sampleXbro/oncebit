//! The answer for a project with `agentsmesh.yaml`: the files in `.agentsmesh/`, and what `agentsmesh generate` does next.
use super::{first_steps, paths};
use crate::cli::outcome::Line;
use crate::js::Json;
use crate::lessons::graph::place::Place;
use crate::lessons::init::{FileChange, HostSetup, InitReport, hook_scaffold::HookOutcome, ignores::ignore_file};
use crate::lessons::union::driver::{DriverSetup, DriverStatus, attributes};
use crate::sys::path::relative;
use std::fmt::Display;

/// The answer of AgentsMesh for a whole project. Only `lessons` changes here.
pub(super) fn data(report: &InitReport, host: &HostSetup) -> Json {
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
        ("lessons", Some(lessons_data(report, host))),
        ("lessonsOnly", flag(true)),
    ])
}

fn lessons_data(report: &InitReport, host: &HostSetup) -> Json {
    let flag = |on: bool| Some(Json::Bool(on));
    let maybe = |text: &Option<String>| Some(text.as_deref().map_or(Json::Null, Json::from));
    let (status, reason) = match &host.recall_hook {
        HookOutcome::Created => ("created", None),
        HookOutcome::Wired => ("wired", None),
        HookOutcome::Current => ("current", None),
        HookOutcome::Skipped { reason } => ("skipped", Some(Json::from(reason.as_str()))),
    };
    Json::object([
        ("created", paths(report, FileChange::Created)),
        ("updated", paths(report, FileChange::Updated)),
        ("skipped", paths(report, FileChange::Kept)),
        ("rootRuleUpdated", flag(host.root_rule_updated)),
        ("gitignoreUpdated", flag(report.gitignore_updated)),
        ("gitattributesUpdated", flag(report.gitattributes_updated)),
        ("recallHookInjected", flag(matches!(status, "created" | "wired"))),
        ("recallHook", Some(Json::object([("status", Some(Json::from(status))), ("reason", reason)]))),
        ("hooksFeatureWarning", maybe(&host.hooks_feature_warning)),
        ("mergeDriver", Some(report.merge_driver.to_json())),
        ("recallHookTeamHint", maybe(&host.recall_hook_team_hint)),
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

/// With `named` agents, which count nothing here.
pub(super) fn lines(report: &InitReport, host: &HostSetup, cwd: &str, named: bool) -> Vec<Line> {
    let each = |change, say: fn(String) -> Line| report.files(change).map(move |path| say(relative(cwd, path)));
    let created = each(FileChange::Created, |path| done(format!("Created {path}")));
    let updated = each(FileChange::Updated, |path| done(format!("Refreshed {path} (managed — synced to the current manual)")));
    let kept = each(FileChange::Kept, |path| note(format!("Kept {path} (already current)")));
    let mut lines: Vec<Line> = created.chain(updated).chain(kept).collect();
    lines.push(if host.root_rule_updated {
        done("Injected the Lessons ritual block into .agentsmesh/rules/_root.md")
    } else {
        note(".agentsmesh/rules/_root.md already carries the current Lessons block")
    });
    let place = Place::of(cwd);
    if report.gitignore_updated {
        lines.push(done(format!("Added the lessons runtime files (logs, lock, temp files) to {}", ignore_file(place))));
    }
    lines.push(hook_line(&host.recall_hook));
    lines.extend([&host.recall_hook_team_hint, &host.hooks_feature_warning].into_iter().flatten().map(warning));
    if report.gitattributes_updated {
        let (file, _) = attributes(place);
        lines.push(done(format!("Bound {} to the merge driver in {file} (commit it so concurrent captures union-merge)", place.graph())));
    }
    lines.extend(driver_lines(&report.merge_driver));
    lines.extend(report.warnings.iter().map(warning));
    if named {
        lines.push(warning("`--agent` changes nothing here: agentsmesh.yaml names the agents, and `agentsmesh generate` connects them."));
    }
    lines.push(Line::Success(format!("Lessons are ready ({}).", place.graph())));
    lines.push(note("Next: run `agentsmesh generate` to bring them to every target."));
    lines.push(Line::Info(String::new()));
    lines.extend(first_steps());
    lines
}

fn hook_line(outcome: &HookOutcome) -> Line {
    let reach = "deterministic recall on targets whose hooks can inject context";
    match outcome {
        HookOutcome::Created => done(format!("Created .agentsmesh/hooks.yaml and wired the lessons recall hook into it ({reach})")),
        HookOutcome::Wired => done(format!("Wired the lessons recall hook into .agentsmesh/hooks.yaml ({reach})")),
        HookOutcome::Current => note("Lessons recall hook in .agentsmesh/hooks.yaml is already current"),
        HookOutcome::Skipped { reason } => {
            warning(format!("Skipped the lessons recall hook: {reason}. Fix this, then re-run 'oncebit init'."))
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
