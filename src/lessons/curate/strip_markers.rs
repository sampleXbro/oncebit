//! Removes line numbers of the old Markdown store from rules: they point to nothing now.
use crate::js::{Regex, text::{trim, trim_end, trim_start}};
use crate::lessons::error::Result;
use crate::lessons::graph::{Graph, mutate::mutate_graph, store::try_load_graph};
use crate::lessons::legacy::auto_migrate::maybe_auto_migrate;
use std::sync::LazyLock;

/// `See L128.`, `(L92, L163)` and `[L161]`. Only the first one owns its period: the others stand
/// inside a sentence.
static LINE_REFS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    let refs = r"L\d+(?:\s*,\s*L\d+)*";
    let shapes = [format!(r"\bSee\s+{refs}\.?"), format!(r"\({refs}\)"), format!(r"\[{refs}\]")];
    shapes.map(|shape| Regex::new(&shape, ""))
});

/// Cleans the rules of all lessons and returns the ids of the changed ones. A dry run changes nothing.
pub fn strip_markers(root: &str, dry_run: bool) -> Result<Vec<String>> {
    maybe_auto_migrate(root)?;
    match try_load_graph(root)? {
        None => Ok(Vec::new()),
        Some(mut graph) if dry_run => Ok(strip_all(&mut graph)),
        Some(_) => mutate_graph(root, None, |graph| Ok(strip_all(graph))),
    }
}

fn strip_all(graph: &mut Graph) -> Vec<String> {
    let mut changed = Vec::new();
    for (id, lesson) in graph.lessons.iter_mut() {
        let rule = strip_legacy_markers(&lesson.rule);
        // Only markers: the rule stays, because it must not be empty.
        if rule != lesson.rule && !rule.is_empty() {
            lesson.rule = rule;
            changed.push(id.to_string());
        }
    }
    changed.sort_unstable();
    changed
}

/// Removes only these shapes and `(also relevant …)`. Any other text, such as `(CWE-78)` or code,
/// stays as it is.
pub fn strip_legacy_markers(rule: &str) -> String {
    let rule = LINE_REFS.iter().fold(rule.to_string(), |rule, refs| cut(&rule, refs));
    trim(&cut_also_relevant(&rule)).to_string()
}

/// Removes each match and the white space in front of it. The pattern leaves that space to this
/// function: with `\s*` in front, a long run of spaces would take quadratic time.
fn cut(rule: &str, marker: &Regex) -> String {
    let mut out = String::with_capacity(rule.len());
    let mut kept = 0;
    for groups in marker.find_all(rule) {
        let (from, to) = groups[0].unwrap_or((kept, kept));
        out.push_str(trim_end(&rule[kept..from]));
        kept = to;
    }
    out + &rule[kept..]
}

/// Each `(also relevant …)` becomes a space, so its neighbours stay apart.
fn cut_also_relevant(rule: &str) -> String {
    let mut out = String::with_capacity(rule.len());
    let mut rest = rule;
    while let Some((before, note)) = rest.split_once("(also relevant") {
        let Some((_, after)) = note.split_once(')') else { break };
        out.push_str(trim_end(before));
        out.push(' ');
        rest = trim_start(after);
    }
    out + rest
}
