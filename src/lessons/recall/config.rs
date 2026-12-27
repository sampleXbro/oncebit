//! The project's settings in `config.json`, beside the graph. Reading never fails, because
//! recall runs before every edit; `config_warning` says what is wrong.
use crate::js::{Json, parse_json, text};
use crate::lessons::graph::{paths::lessons_paths, place::Place};
use crate::lessons::ranking::{DEFAULT_RECALL_LIMIT, DEFAULT_RECALL_MAX_TOKENS};
use crate::sys::fs;

/// Settings come with a cloned repository, so they cannot ask for endless recalls.
pub const MAX_RECALL_LIMIT: usize = 50;
pub const MAX_RECALL_MAX_TOKENS: usize = 8000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecallConfig {
    pub limit: usize,
    pub max_tokens: usize,
}

/// Every setting with its default, as setup writes it.
pub fn default_config() -> Json {
    Json::object([
        ("recallLimit", Some(Json::from(DEFAULT_RECALL_LIMIT))),
        ("recallMaxTokens", Some(Json::from(DEFAULT_RECALL_MAX_TOKENS))),
        ("autoPrune", Some(Json::Bool(false))),
        ("telemetry", Some(Json::Bool(false))),
        ("outcomeLog", Some(Json::Bool(true))),
    ])
}

/// The parsed file; `None` when it is missing, `Err` when it is not JSON.
fn read(root: &str) -> Option<Result<Json, ()>> {
    let path = lessons_paths(root).config;
    fs::exists(&path).then(|| {
        let raw = fs::read_text(&path).map_err(|_| ())?;
        parse_json(text::strip_bom(&raw)).map_err(|_| ())
    })
}

/// A switch of the settings file; `None` when it is absent or not true or false.
pub fn config_flag(root: &str, key: &str) -> Option<bool> {
    read(root)?.ok()?.get(key)?.as_bool()
}

fn positive_int(value: Option<&Json>) -> Option<f64> {
    value?.as_num().filter(|n| n.fract() == 0.0 && *n > 0.0)
}

pub fn load_recall_config(root: &str) -> RecallConfig {
    let config = read(root).and_then(Result::ok).unwrap_or_default();
    let capped = |key: &str, ceiling: usize| positive_int(config.get(key)).map(|n| n.min(ceiling as f64) as usize);
    RecallConfig {
        limit: capped("recallLimit", MAX_RECALL_LIMIT).unwrap_or(DEFAULT_RECALL_LIMIT),
        max_tokens: capped("recallMaxTokens", MAX_RECALL_MAX_TOKENS).unwrap_or(DEFAULT_RECALL_MAX_TOKENS),
    }
}

/// What is wrong with a settings file that exists, for the user to fix.
pub fn config_warning(root: &str) -> Option<String> {
    let Ok(config) = read(root)? else {
        let path = Place::of(root).config();
        return Some(format!("lessons config.json is not valid JSON — using built-in recall defaults. Fix or delete {path}."));
    };
    let Some(fields) = config.as_obj() else {
        return Some("lessons config.json is not a JSON object — using built-in recall defaults.".into());
    };
    let wrong = |keys: &[&'static str], right: &dyn Fn(&Json) -> bool| -> Vec<&'static str> {
        keys.iter().copied().filter(|key| fields.get(key).is_some_and(|value| !right(value))).collect()
    };
    let numbers = wrong(&["recallLimit", "recallMaxTokens"], &|value| positive_int(Some(value)).is_some());
    let switches = wrong(&["autoPrune", "telemetry", "outcomeLog"], &|value| value.as_bool().is_some());
    let invalid: Vec<String> = [(numbers, "a positive integer"), (switches, "true or false")]
        .iter()
        .filter(|(keys, _)| !keys.is_empty())
        .map(|(keys, expected)| {
            let them = if keys.len() == 1 { "it" } else { "them" };
            format!("lessons config.json has invalid {} (expected {expected}) — using the default for {them}.", keys.join(" and "))
        })
        .collect();
    if !invalid.is_empty() {
        return Some(invalid.join(" "));
    }
    let over: Vec<String> = [("recallLimit", MAX_RECALL_LIMIT), ("recallMaxTokens", MAX_RECALL_MAX_TOKENS)]
        .iter()
        .filter(|(key, ceiling)| positive_int(fields.get(key)).is_some_and(|n| n > *ceiling as f64))
        .map(|(key, ceiling)| format!("{key} above {ceiling}"))
        .collect();
    (!over.is_empty()).then(|| format!("lessons config.json sets {} — clamped to the ceiling.", over.join(" and ")))
}
