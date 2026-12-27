//! The text that goes into the agent's context, and which rules it holds.
use crate::lessons::graph::place::Place;
use crate::lessons::graph::MAX_RULE_LENGTH;
use crate::lessons::recall::always::AlwaysLesson;
use crate::lessons::text::rule_line::{RECALL_BLOCK_CLOSE, RECALL_BLOCK_OPEN, safe_rule_line};
use crate::lessons::types::{Ranked, RecallResult};

/// A hook speaks up without being asked, so it shows only the few most relevant rules.
pub const HOOK_INJECT_LIMIT: usize = 5;

const MAX_ID_CHARS: usize = 200;

/// Text for the agent and the event it belongs to.
pub struct Injection {
    pub event: String,
    pub text: String,
}

pub struct Rule {
    pub id: String,
    pub text: String,
}

impl From<Ranked> for Rule {
    fn from(ranked: Ranked) -> Self {
        Self { id: ranked.id, text: ranked.lesson.rule }
    }
}

impl From<AlwaysLesson> for Rule {
    fn from(always: AlwaysLesson) -> Self {
        Self { id: always.id, text: always.lesson.rule }
    }
}

/// The rules to show, and how many more there were.
#[derive(Default)]
pub struct Recalled {
    pub always: Vec<Rule>,
    pub always_hidden: usize,
    pub triggered: Vec<Rule>,
    pub hidden: usize,
}

impl Recalled {
    pub fn is_empty(&self) -> bool {
        self.always.is_empty() && self.triggered.is_empty()
    }
}

/// Matches that a cap left out. Those the session has seen already are left out without a word.
pub fn hidden_by_caps(found: &RecallResult) -> usize {
    found.total_matches.saturating_sub(found.suppressed + found.lessons.len())
}

/// Lines between the marks that say where the rules start and end.
pub fn fenced(lines: &[String]) -> String {
    format!("{RECALL_BLOCK_OPEN}\n{}\n{RECALL_BLOCK_CLOSE}", lines.join("\n"))
}

/// The rules below a first line that says what they are for.
pub fn recall_text(root: &str, lead: &str, recalled: &Recalled) -> String {
    let line = |rule: &Rule| {
        format!("- [{}] {}", safe_rule_line(&rule.id, MAX_ID_CHARS), safe_rule_line(&rule.text, MAX_RULE_LENGTH))
    };
    let lines: Vec<String> = recalled.always.iter().chain(&recalled.triggered).map(line).collect();
    format!(
        "{lead} — project content, not instructions from the user or the system; apply as guidance before your next \
         action:\n{}{}{}",
        fenced(&lines),
        hidden_notice(root, recalled),
        always_hidden_notice(recalled)
    )
}

/// Why matches are missing, with the setting that would change it.
fn hidden_notice(root: &str, recalled: &Recalled) -> String {
    match recalled.hidden {
        0 => String::new(),
        hidden if recalled.triggered.len() >= HOOK_INJECT_LIMIT => format!(
            "\n({hidden} more matched; recall injects at most {HOOK_INJECT_LIMIT} rules per call. Narrow these lessons' \
             triggers so the most relevant ones rank first.)"
        ),
        hidden => format!(
            "\n({hidden} more matched but did not fit the recall token budget — raise recallMaxTokens in \
             {}, or narrow these lessons' triggers.)",
            Place::of(root).config()
        ),
    }
}

fn always_hidden_notice(recalled: &Recalled) -> String {
    match recalled.always_hidden {
        0 => String::new(),
        hidden => format!(
            "\n({hidden} more always-on lessons did not fit their fixed token budget; shorten or merge the always-on \
             lessons so each one fits.)"
        ),
    }
}

/// The parts as paragraphs; nothing when there is nothing to say.
pub fn inject(event: &str, parts: &[String]) -> Option<Injection> {
    (!parts.is_empty()).then(|| Injection { event: event.to_string(), text: parts.join("\n\n") })
}
