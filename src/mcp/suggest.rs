//! Helps a client to correct an unknown field at once: it is told the known names and the closest of them.
use crate::js::{Json, text};

/// The problems of a refused input, as the client sees them.
pub fn explain(schema: &Json, problems: &[Json]) -> Json {
    let known: Vec<&str> = schema.get("properties").and_then(Json::as_obj).map_or_else(Vec::new, |fields| fields.keys().collect());
    Json::Arr(problems.iter().map(|problem| explain_one(problem, &known)).collect())
}

fn explain_one(problem: &Json, known: &[&str]) -> Json {
    let field = |name: &str| problem.get(name).cloned();
    let first_unknown = problem.get("keys").and_then(Json::as_arr).and_then(|keys| keys.first()?.as_str());
    let Some(bad) = first_unknown.filter(|_| !known.is_empty()) else {
        return Json::object(["code", "path", "message"].map(|name| (name, field(name))));
    };
    let closest = nearest_key(bad, known);
    let hint = closest.map_or_else(String::new, |name| format!(" Did you mean \"{name}\"?"));
    let said = problem.get("message").and_then(Json::as_str).unwrap_or_default();
    Json::object([
        ("code", field("code")),
        ("path", field("path")),
        ("message", Some(format!("{said}. Expected one of: {}.{hint}", known.join(", ")).into())),
        ("expected", Some(Json::strings(known))),
        ("suggestion", closest.map(Json::from)),
    ])
}

/// The known name an unknown one most likely stands for: the same with other capitals, else one with
/// few different letters, else the shortest that contains it or is part of it.
pub fn nearest_key<'k>(bad: &str, known: &[&'k str]) -> Option<&'k str> {
    let lower = text::lower(bad);
    let names: Vec<(&'k str, String)> = known.iter().map(|name| (*name, text::lower(name))).collect();
    if let Some((name, _)) = names.iter().find(|(_, name)| *name == lower) {
        return Some(name);
    }
    let allowed = text::len(bad).div_ceil(3).max(2);
    let (distance, closest) = names.iter().map(|(name, spelled)| (text::edit_distance(&lower, spelled), *name)).min_by_key(|near| near.0)?;
    if distance <= allowed {
        return Some(closest);
    }
    let related = names.iter().filter(|(_, name)| name.contains(&lower) || lower.contains(name.as_str()));
    related.map(|(name, _)| *name).min_by_key(|name| text::len(name))
}
