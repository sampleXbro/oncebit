//! `oncebit validate`: every problem of the graph, and what the logs say about its lessons.
use super::{Call, counted};
use crate::cli::outcome::{Line, Outcome};
use crate::js::Json;
use crate::lessons::error::Result;
use crate::lessons::finding::{Finding, distinct_codes};
use crate::lessons::git::project_files::list_project_files;
use crate::lessons::graph::place::two_places_warning;
use crate::lessons::graph::problem::problem_from_load_and_git;
use crate::lessons::graph::store::{GraphLoad, load_resilient};
use crate::lessons::validate::{health::health_findings, links::link_findings, validate_graph};

pub fn run(call: &Call) -> Result<Outcome> {
    let load = load_resilient(call.root);
    // Say why a graph cannot be used, and the safe next step, instead of a parser message.
    if let Some(problem) = problem_from_load_and_git(call.root, &load) {
        return Ok(report(false, vec![Finding::error(problem.kind.code(), problem.message)]));
    }
    let graph = if let GraphLoad::Ok(graph) = load { graph } else { Default::default() };
    // Without a list of files the check for dead globs is left out, it never says "all dead".
    let files = list_project_files(call.root);
    let mut checked = validate_graph(&graph, files.as_ref());
    checked.findings.extend(health_findings(call.root, &graph));
    checked.findings.extend(link_findings(call.root, &graph, files.as_ref()));
    checked.findings.extend(two_places_warning(call.root).map(|text| Finding::warning("TWO_PLACES", text)));
    Ok(report(checked.ok, checked.findings))
}

/// One line for all errors; scripts get it as the error of the command.
fn summary(findings: &[Finding]) -> Option<String> {
    let errors = || findings.iter().filter(|finding| finding.is_error());
    let number = errors().count();
    (number > 0).then(|| format!("Lessons graph has {} ({}).", counted(number, "error"), distinct_codes(errors()).join(", ")))
}

fn report(ok: bool, findings: Vec<Finding>) -> Outcome {
    let line = |finding: &Finding| {
        let text = format!("{} {}: {}", finding.level.name().to_uppercase(), finding.code, finding.message);
        if finding.is_error() { Line::Error(text) } else { Line::Warn(text) }
    };
    let mut lines: Vec<Line> = findings.iter().map(line).collect();
    let error = summary(&findings);
    lines.extend(if ok { Some(Line::Success("Lessons graph: ok.".into())) } else { error.clone().map(Line::Error) });
    let data = Json::object([
        ("ok", Some(Json::Bool(ok))),
        ("findings", Some(Json::Arr(findings.iter().map(Finding::to_json).collect()))),
    ]);
    Outcome { exit: i32::from(!ok), error, lines, data: Some(data), code: None }
}
