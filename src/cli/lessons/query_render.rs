//! What `lessons query` answers, as data and as lines.
use crate::cli::outcome::Line;
use crate::js::{Json, text, to_json_pretty};
use crate::lessons::graph::MAX_RULE_LENGTH;
use crate::lessons::graph::Lesson;
use crate::lessons::text::rule_line::{MAX_RECALL_PAYLOAD_CHARS, cap_rule_payload, safe_rule_line};
use crate::lessons::types::{Query, Ranked};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Plain,
    Markdown,
    Json,
}

/// One rule of the answer.
pub struct Row {
    pub id: String,
    pub lesson: Lesson,
    score: Option<f64>,
    /// Found by its wording, not by a trigger.
    lexical: bool,
}

impl Row {
    pub fn always(id: &str, lesson: &Lesson) -> Self {
        Self { id: id.to_string(), lesson: lesson.clone(), score: None, lexical: false }
    }

    pub fn ranked(found: &Ranked) -> Self {
        let Ranked { id, lesson, score, reason } = found.clone();
        Self { id, lesson, score: Some(score), lexical: reason.lexical }
    }

    fn to_json(&self) -> Json {
        Json::object([
            ("id", Some(Json::from(self.id.as_str()))),
            ("rule", Some(Json::from(self.lesson.rule.as_str()))),
            ("topics", Some(Json::strings(&self.lesson.topics))),
            ("triggers", Some(Json::strings(&self.lesson.triggers))),
            ("evidence", Some(Json::strings(&self.lesson.evidence))),
            ("score", self.score.map(Json::Num)),
            ("lexical", self.lexical.then_some(Json::Bool(true))),
        ])
    }
}

#[derive(Default)]
pub struct Answer {
    pub rows: Vec<Row>,
    /// One for each file, else one.
    pub queries: Vec<Query>,
    /// An old store was imported just before.
    pub migrated: bool,
    pub total_matches: usize,
    /// Left out because this session has them.
    pub suppressed: usize,
    pub show_ids: bool,
    pub warning: Option<String>,
    pub no_graph: bool,
}

impl Answer {
    pub fn to_json(&self) -> Json {
        let term = |value: &Option<String>| value.as_deref().map(Json::from);
        let one = self.queries.first().cloned().unwrap_or_default();
        let files = match &self.queries[..] {
            all @ [_, _, ..] => ("files", Some(Json::strings(all.iter().filter_map(|query| query.file.as_ref())))),
            _ => ("file", term(&one.file)),
        };
        let query = ("query", Some(Json::object([files, ("command", term(&one.command)), ("keyword", term(&one.keyword))])));
        let migrated = ("autoMigrated", Some(Json::Bool(self.migrated)));
        let lessons = ("lessons", Some(Json::Arr(self.rows.iter().map(Row::to_json).collect())));
        let first = if self.no_graph { [query, migrated, lessons] } else { [lessons, query, migrated] };
        Json::object(first.into_iter().chain([
            ("totalMatches", Some(Json::from(self.total_matches))),
            ("suppressed", (self.suppressed > 0).then(|| Json::from(self.suppressed))),
            ("showIds", self.show_ids.then_some(Json::Bool(true))),
            ("warning", self.warning.as_deref().map(Json::from)),
        ]))
    }

    /// The rules for stdout, everything else for stderr.
    pub fn lines(&self, format: Format) -> Vec<Line> {
        let mut lines = Vec::new();
        if self.migrated {
            lines.push(Line::Warn(
                "lessons.json was auto-migrated from index.yaml on first invocation. journal.md, if present, was kept: add \
                 the notes you still need with `oncebit lessons add`."
                    .into(),
            ));
        }
        lines.extend(self.warning.clone().map(Line::Warn));
        if format == Format::Json {
            lines.push(Line::Raw(format!("{}\n", to_json_pretty(&self.to_json()))));
            return lines;
        }
        if self.rows.is_empty() {
            lines.push(Line::Info(match self.suppressed {
                0 => "(no matches)".into(),
                count => format!("(no new matches: {count} already shown this session)"),
            }));
        } else {
            lines.extend(self.rules(format));
        }
        if self.suppressed > 0 {
            let count = self.suppressed;
            lines.push(Line::Warn(format!("({count} already shown this session — deduped; pass --no-dedup to include)")));
        }
        lines
    }

    /// Each rule is one clamped line, because the graph may come from a stranger's repository.
    fn rules(&self, format: Format) -> Vec<Line> {
        let printed = self.rows.iter().enumerate().map(|(at, row)| {
            let number = if format == Format::Markdown { format!("{}. ", at + 1) } else { String::new() };
            let id = if self.show_ids { format!("[{}] ", safe_rule_line(&row.id, 200)) } else { String::new() };
            format!("{number}{id}{}", safe_rule_line(&row.lesson.rule, MAX_RULE_LENGTH))
        });
        let (kept, dropped) = cap_rule_payload(printed.collect(), |line: &String| text::len(line), MAX_RECALL_PAYLOAD_CHARS);
        let mut lines: Vec<Line> = kept.into_iter().map(Line::Info).collect();
        if dropped > 0 {
            lines.push(Line::Warn(format!(
                "({dropped} more rules not shown: output is capped at {MAX_RECALL_PAYLOAD_CHARS} characters — pass --format json \
                 for the full list)"
            )));
        }
        let by_wording = self.rows.iter().filter(|row| row.lexical).count();
        if by_wording > 0 {
            lines.push(Line::Warn(format!("({by_wording} recalled by wording rather than a trigger — see --json)")));
        }
        if self.total_matches > self.rows.len() {
            lines.push(Line::Warn(format!(
                "(showing {} of {} matches — raise --top <n> with --max-tokens <m>, or pass --all; output is capped at \
                 {MAX_RECALL_PAYLOAD_CHARS} characters, --format json is not)",
                self.rows.len(),
                self.total_matches
            )));
        }
        lines
    }
}
