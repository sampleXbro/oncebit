//! `lessons import-md`: turns the old YAML and Markdown store into the graph.
use super::{Call, counted};
use crate::cli::flags::{is_on, string};
use crate::cli::outcome::{Line, Outcome};
use crate::js::{Json, Regex, date, quote};
use crate::lessons::error::Result;
use crate::lessons::graph::paths::lessons_paths;
use crate::lessons::legacy::{Existing, ImportOptions, ImportReport, Imported, import_legacy};
use crate::sys::{env::today_iso, fs};
use std::sync::LazyLock;

static ISO_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{4}-\d{2}-\d{2})(?:T(\d{2}):(\d{2}):(\d{2})(?:\.\d{1,3})?Z?)?$", ""));

pub fn run(call: &Call) -> Result<Outcome> {
    let date = string(call.flags, "migrated-at");
    if let Some(wrong) = date.filter(|date| !is_real_date(date)) {
        let example = "--migrated-at must be a real date, like 2026-06-05 or 2026-06-05T10:30:00Z";
        return Ok(refused(2, format!("{example} (got {}).", quote(wrong))));
    }
    let existing = match (is_on(call.flags, "merge"), is_on(call.flags, "force")) {
        (true, _) => Existing::Merge,
        (false, true) => Existing::Replace,
        (false, false) => Existing::RefuseFilled,
    };
    let paths = lessons_paths(call.root);
    if existing == Existing::RefuseFilled && fs::exists(&paths.graph) {
        return Ok(refused(1, "lessons.json already exists. Pass --merge to fold legacy lessons into it (recommended — recovers \
            stranded lessons without data loss), or --force to overwrite."));
    }
    if !fs::exists(&paths.index) {
        return Ok(refused(1, "No legacy lessons store found (.agentsmesh/lessons/index.yaml) — nothing to migrate."));
    }
    let migrated_at = date.map_or_else(today_iso, str::to_string);
    let report = import_legacy(call.root, &ImportOptions { migrated_at: &migrated_at, existing, keep_old_store: false })?;
    Ok(Outcome::ok(data(&report), lines(&report)))
}

fn refused(exit: i32, message: impl Into<String>) -> Outcome {
    let nothing = ImportReport { graph_path: String::new(), deleted_paths: Vec::new(), imported: Imported { topics: 0, lessons: 0, triggers: 0 } };
    Outcome::failed(exit, message, data(&nothing))
}

fn data(report: &ImportReport) -> Json {
    Json::object([
        ("topicCount", Some(Json::from(report.imported.topics))),
        ("lessonCount", Some(Json::from(report.imported.lessons))),
        ("triggerCount", Some(Json::from(report.imported.triggers))),
        ("wroteGraphPath", Some(Json::from(report.graph_path.as_str()))),
        ("deletedPaths", Some(Json::strings(&report.deleted_paths))),
    ])
}

fn lines(report: &ImportReport) -> Vec<Line> {
    let Imported { topics, lessons, triggers } = report.imported;
    let mut lines = vec![
        Line::Success(format!("Imported lessons: topics={topics} lessons={lessons} triggers={triggers}")),
        Line::Info(format!("  graph: {}", report.graph_path)),
    ];
    if !report.deleted_paths.is_empty() {
        lines.push(Line::Info(format!("  removed legacy: {}", counted(report.deleted_paths.len(), "path"))));
    }
    lines
}

/// Whether the day and the time exist.
fn is_real_date(text: &str) -> bool {
    let Some(parts) = ISO_DATE.captures(text) else { return false };
    let [_, Some(day), time @ ..] = &parts[..] else { return false };
    let in_range = |(part, max): (&Option<&str>, u32)| part.is_none_or(|digits| digits.parse::<u32>().is_ok_and(|n| n <= max));
    // JavaScript counts the years 0 to 99 from 1900.
    let day = day.strip_prefix("00").map_or_else(|| day.to_string(), |rest| format!("19{rest}"));
    date::parse(&day).is_some_and(|ms| date::iso(ms).starts_with(&day)) && time.iter().zip([23, 59, 59]).all(in_range)
}
