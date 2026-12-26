//! Warnings about the triggers of a lesson that was just saved. A lesson that comes too often is still
//! better than a lost one, so nothing here refuses it.
use super::add::Warning;
use crate::js::text::trim;
use crate::lessons::git::project_files::ProjectFiles;
use crate::lessons::glob::breadth::is_negated_glob;
use crate::lessons::graph::{Graph, Trigger, TriggerKind};
use crate::lessons::matching::signal::{MAX_RECOMMENDED_KEYWORD_TOKENS, is_low_signal_keyword, keyword_needle_loses_tokens};
use crate::lessons::validate::liveness::{file_glob_liveness, file_glob_match_count};

/// A glob that matches more files than this is too wide for one lesson, even if it looks narrow.
pub const WIDE_GLOB_MATCH_COUNT: usize = 40;

/// With more triggers a lesson fires on too much.
pub const MAX_RECOMMENDED_TRIGGERS: usize = 8;

/// A code, and the text that follows `Lesson "<id>" has `.
type Remark = (&'static str, String);

/// Whether the glob is written for a large part of the tree: `*`, `**`, a negation, or a `**` with a
/// wildcard at the start of the file name.
pub fn is_broad_glob(pattern: &str) -> bool {
    let pattern = trim(pattern);
    if pattern == "*" || is_negated_glob(pattern) {
        return true;
    }
    pattern.contains("**") && pattern.rsplit('/').next().is_some_and(|name| name.starts_with('*'))
}

/// Looks at all triggers that the lesson has now, not only at the new ones. With the files on disk it
/// also tells what the globs match.
pub fn inspect_captured_lesson(graph: &Graph, lesson_id: &str, files: Option<&ProjectFiles>) -> Vec<Warning> {
    let Some(lesson) = graph.lessons.get(lesson_id) else { return Vec::new() };
    let triggers: Vec<(&str, &Trigger)> =
        lesson.triggers.iter().filter_map(|id| Some((id.as_str(), graph.triggers.get(id)?))).collect();
    let mut remarks = pattern_remarks(lesson.triggers.len(), &triggers);
    if let Some(files) = files {
        remarks.extend(file_remarks(graph, &lesson.triggers, &triggers, files));
    }
    let warning = |(code, text): Remark| Warning { code, message: format!("Lesson \"{lesson_id}\" has {text}") };
    remarks.into_iter().map(warning).collect()
}

fn pattern_remarks(count: usize, triggers: &[(&str, &Trigger)]) -> Vec<Remark> {
    let is_keyword = |trigger: &Trigger| trigger.kind == TriggerKind::Keyword;
    let only_keywords = !triggers.is_empty() && triggers.iter().all(|(_, trigger)| is_keyword(trigger));
    let remarks = [
        (count > MAX_RECOMMENDED_TRIGGERS).then(|| ("OVERSIZED_LESSON_TRIGGERS", format!(
            "{count} triggers (recommended ≤ {MAX_RECOMMENDED_TRIGGERS}); broad trigger sets fire on too many edits and dilute \
             recall — prefer a few specific triggers."
        ))),
        list(triggers, |_, t| t.kind == TriggerKind::FileGlob && is_broad_glob(&t.pattern)).map(|globs| ("BROAD_GLOB_TRIGGER", format!(
            "broad file glob(s) ({globs}) that match large swaths of the tree; prefer a path specific to the lesson."
        ))),
        only_keywords.then(|| ("KEYWORD_ONLY_LESSON", "only keyword triggers; mandatory --file/--cmd recall surfaces these only \
             when the keyword appears as a path/command token, so it fires less reliably — add a file_glob or command_pattern \
             trigger for precise recall.".to_string())),
        list(triggers, |_, t| is_keyword(t) && is_low_signal_keyword(&t.pattern)).map(|phrases| ("LOW_SIGNAL_KEYWORD", format!(
            "long keyword trigger(s) ({phrases}); recall matches a keyword only as a contiguous token-run in --keyword or the \
             file/command, so a pattern past {MAX_RECOMMENDED_KEYWORD_TOKENS} tokens rarely fires — use a short distinctive phrase."
        ))),
        list(triggers, |_, t| is_keyword(t) && keyword_needle_loses_tokens(&t.pattern)).map(|phrases| ("STOPWORD_KEYWORD", format!(
            "keyword trigger(s) containing stopwords/short words ({phrases}); recall filters them from the pattern but NOT from \
             the file/command text, so the phrase can never match contiguously on the --file/--cmd path — drop the stopwords \
             (e.g. \"state art\" instead of \"state of the art\")."
        ))),
    ];
    remarks.into_iter().flatten().collect()
}

fn file_remarks(graph: &Graph, ids: &[String], triggers: &[(&str, &Trigger)], files: &ProjectFiles) -> Vec<Remark> {
    let missing = file_glob_liveness(graph, files, Some(ids));
    let is_wide = |trigger: &Trigger| {
        let is_narrow_glob = trigger.kind == TriggerKind::FileGlob && !is_broad_glob(&trigger.pattern);
        is_narrow_glob && file_glob_match_count(&trigger.pattern, files) > WIDE_GLOB_MATCH_COUNT
    };
    let remarks = [
        list(triggers, |id, _| missing.dead.contains(id)).map(|globs| ("DEAD_GLOB", format!(
            "file_glob trigger(s) ({globs}) that match no file, and git history shows the path was renamed or deleted — likely \
             a rename. Re-point them at the current path, or the lesson is unreachable via those globs."
        ))),
        list(triggers, |id, _| missing.pending.contains(id)).map(|globs| ("PENDING_GLOB", format!(
            "file_glob trigger(s) ({globs}) whose path does not exist yet — the trigger will fire once it does, so it is kept. \
             If the path is a typo, re-point it."
        ))),
        list(triggers, |_, t| is_wide(t)).map(|globs| ("WIDE_GLOB_MATCH", format!(
            "file glob(s) ({globs}) matching more than {WIDE_GLOB_MATCH_COUNT} files in the working tree; narrow to the \
             file-CLASS where the rule actually applies so it does not fire on unrelated edits."
        ))),
    ];
    remarks.into_iter().flatten().collect()
}

/// The patterns of the triggers that fit, or `None` when there are none.
fn list(triggers: &[(&str, &Trigger)], fits: impl Fn(&str, &Trigger) -> bool) -> Option<String> {
    let fitting = triggers.iter().filter(|(id, trigger)| fits(id, trigger));
    let patterns: Vec<&str> = fitting.map(|(_, trigger)| trigger.pattern.as_str()).collect();
    (!patterns.is_empty()).then(|| patterns.join(", "))
}
