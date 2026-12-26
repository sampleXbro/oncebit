//! `lessons query`: the rules for what is about to happen. The rules go to stdout, ready to paste; every
//! remark goes to stderr. A graph that cannot be read gives no rules and a warning, never a failure.
use super::Call;
use super::query_render::{Answer, Format, Row};
use crate::cli::flags::{Flag, is_on, positive, repeated, string};
use crate::cli::outcome::Outcome;
use crate::js::text;
use crate::lessons::graph::MAX_RULE_LENGTH;
use crate::lessons::error::Result;
use crate::lessons::graph::paths::lessons_setup_hint;
use crate::lessons::graph::problem::problem_from_load;
use crate::lessons::graph::store::{GraphLoad, load_resilient};
use crate::lessons::matching::normalize::normalize_recall_file;
use crate::lessons::recall::always::{AlwaysOptions, select_always};
use crate::lessons::recall::{config::config_warning, core::recall_from_graph, import_warning};
use crate::lessons::session::{fastpath::current_stamp, window::{AUTO_SESSION_TTL_MS, auto_session_id}};
use crate::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, cap_rule_payload, safe_rule_line};
use crate::lessons::types::{Query, Ranked, RecallOptions, SessionOptions, TokenBudget};

const NO_PREDICATE: &str = "Recall needs a predicate: pass at least one of --file <path-about-to-edit>, --cmd \
    <command-about-to-run>, --keyword <text>, or --always.";
const KEYWORD_ONLY: &str = "keyword-only recall misses file_glob and command_pattern lessons — pass --file \
    <path-about-to-edit> and/or --cmd <command-about-to-run> for complete recall.";

fn refused(message: impl Into<String>) -> Outcome {
    Outcome::failed(2, message, Answer::default().to_json())
}

/// The caps and the format, or why they are refused.
fn options(call: &Call) -> std::result::Result<(Option<usize>, Option<usize>, Format), String> {
    let number = |name: &str| Ok::<_, String>(positive(call.flags, name)?.map(|number| number as usize));
    let (top, max_tokens) = (number("top")?, number("max-tokens")?);
    let format = match call.flags.get("format") {
        None => Format::Plain,
        Some(Flag::Text(name)) if name == "plain" => Format::Plain,
        Some(Flag::Text(name)) if name == "md" => Format::Markdown,
        Some(Flag::Text(name)) if name == "json" => Format::Json,
        Some(_) => Err("Invalid --format: expected plain|md|json.")?,
    };
    Ok((top, max_tokens, format))
}

fn join(parts: [Option<String>; 2]) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().filter(|part| !part.is_empty()).collect();
    (!parts.is_empty()).then(|| parts.join("\n"))
}

/// Why there are no rules, and what helps.
fn degraded(call: &Call, load: &GraphLoad, remark: Option<String>) -> Option<String> {
    if let Some(problem) = problem_from_load(call.root, load) {
        return Some(format!("recall returned no lessons: {}", problem.message));
    }
    match &call.migration_error {
        Some(error) => Some(import_warning(error)),
        None => join([Some(lessons_setup_hint().to_string()), remark]),
    }
}

pub fn run(call: &Call) -> Result<Outcome> {
    let (top, max_tokens, format) = match options(call) {
        Ok(options) => options,
        Err(message) => return Ok(refused(message)),
    };
    let value = |name: &str| string(call.flags, name).map(str::to_string);
    let rest = Query { file: None, command: value("cmd").or_else(|| value("command")), keyword: value("keyword") };
    let mut files: Vec<String> = Vec::new();
    for typed in repeated(call.flags, "file") {
        // A path typed in a sub-folder is read from there.
        let file = normalize_recall_file(&typed, call.root, Some(call.cwd));
        if !files.contains(&file) {
            files.push(file);
        }
    }
    let wants_always = is_on(call.flags, "always");
    if !wants_always && files.is_empty() && rest == Query::default() {
        return Ok(refused(NO_PREDICATE));
    }
    let keyword_only = rest.keyword.is_some() && files.is_empty() && rest.command.is_none();
    let remark = keyword_only.then(|| KEYWORD_ONLY.to_string());
    let queries = match files.len() {
        0 => vec![rest],
        _ => files.into_iter().map(|file| Query { file: Some(file), ..rest.clone() }).collect(),
    };
    let settings = config_warning(call.root);
    let before = current_stamp(call.root);
    let graph = match load_resilient(call.root) {
        GraphLoad::Ok(graph) => graph,
        load => {
            let warning = join([degraded(call, &load, remark), settings]);
            let answer = Answer { queries, migrated: call.migrated, warning, no_graph: true, ..Answer::default() };
            return Ok(Outcome::ok(answer.to_json(), answer.lines(format)));
        }
    };

    let named = string(call.flags, "session");
    let auto = named == Some("auto");
    let auto_id = auto_session_id();
    let session = SessionOptions {
        id: if auto { Some(&auto_id) } else { named },
        no_dedup: is_on(call.flags, "no-dedup"),
        ttl_ms: auto.then_some(AUTO_SESSION_TTL_MS),
    };
    let always = if wants_always {
        select_always(call.root, &graph, &AlwaysOptions { session, ..AlwaysOptions::default() })
    } else {
        Default::default()
    };
    let mut rows: Vec<Row> = always.lessons.iter().map(|found| Row::always(&found.id, &found.lesson)).collect();
    // Printed text has a size limit. Cut before the session remembers, so a rule that was not printed is
    // not called shown. JSON is never cut.
    let fit = |ranked: Vec<Ranked>| fit_printed(&rows, ranked);
    let recall = recall_from_graph(call.root, &graph, queries.clone(), &RecallOptions {
        limit: top,
        max_tokens: max_tokens.map_or(TokenBudget::Default, TokenBudget::Max),
        session,
        all: is_on(call.flags, "all"),
        trim: if format == Format::Json { None } else { Some(&fit) },
        skip_migration: true,
    }, before);
    rows.extend(recall.lessons.iter().map(Row::ranked));
    let answer = Answer {
        rows,
        queries,
        migrated: call.migrated,
        total_matches: recall.total_matches,
        suppressed: recall.suppressed + always.suppressed,
        show_ids: is_on(call.flags, "ids"),
        warning: join([remark, settings]),
        no_graph: false,
    };
    Ok(Outcome::ok(answer.to_json(), answer.lines(format)))
}

/// The ranked lessons that still fit after the rows printed before them.
fn fit_printed(before: &[Row], mut ranked: Vec<Ranked>) -> Vec<Ranked> {
    // Room for the `[id] ` and `NN. ` a line may start with.
    let size = |id: &str, rule: &str| text::len(&safe_rule_line(rule, MAX_RULE_LENGTH)) + text::len(id) + 8;
    let sizes = before.iter().map(|row| size(&row.id, &row.lesson.rule));
    let sizes: Vec<usize> = sizes.chain(ranked.iter().map(|r| size(&r.id, &r.lesson.rule))).collect();
    let (kept, _) = cap_rule_payload(sizes, |size| *size, MAX_RECALL_PAYLOAD_CHARS);
    ranked.truncate(kept.len().saturating_sub(before.len()));
    ranked
}
