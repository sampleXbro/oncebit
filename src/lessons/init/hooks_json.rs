//! Puts the hooks into the settings of an agent, a JSON file. Only the text of `hooks` is written new.
use super::agents::{Agent, Event};
use super::entry::{Scope, is_only_ours, refresh};
use super::json_text::with_member;
use crate::js::text::{strip_bom, trim};
use crate::js::{Json, Map, parse_json_checked};

/// The file with an entry of ours for each event; `None` when it has them. Fails with the reason to leave it alone.
pub fn with_hooks(text: &str, agent: &Agent, apart: bool) -> Result<Option<String>, String> {
    let is_new = trim(strip_bom(text)).is_empty();
    let body = if is_new { "{}\n" } else { strip_bom(text) };
    let (settings, is_lossy) = parse_json_checked(body).map_err(|_| "it is not plain JSON")?;
    let Json::Obj(settings) = settings else { return Err("it does not hold an object".into()) };
    if is_lossy {
        return Err("a text in it holds half of a letter".into());
    }
    let mut hooks = match settings.get("hooks") {
        None => Map::new(),
        Some(Json::Obj(hooks)) => hooks.clone(),
        Some(_) => return Err("its `hooks` is not a map of events".into()),
    };
    for event in agent.events {
        sync_event(&mut hooks, agent, event, apart)?;
    }
    let mut changed = body.to_string();
    if agent.wants_version() && !settings.contains_key("version") {
        changed = with_member(&changed, "version", &Json::from(1.0))?;
    }
    if settings.get("hooks").and_then(Json::as_obj) != Some(&hooks) {
        changed = with_member(&changed, "hooks", &Json::Obj(hooks))?;
    }
    let bom = &text[..text.len() - strip_bom(text).len()];
    Ok((changed != body).then(|| format!("{bom}{changed}")))
}

fn sync_event(hooks: &mut Map<Json>, agent: &Agent, event: &Event, apart: bool) -> Result<(), String> {
    if !hooks.contains_key(event.name) {
        hooks.insert(event.name, Json::Arr(Vec::new()));
    }
    let Some(Json::Arr(items)) = hooks.get_mut(event.name) else { return Err(format!("its `{}` is not a list", event.name)) };
    let mut kept = Vec::new();
    sync_items(items, None, agent, apart, &mut kept);
    if kept.is_empty() {
        items.push(agent.item(event, apart));
    }
    Ok(())
}

/// Brings the entries of ours up to date. One goes when another before it runs for the same calls, with a group that held
/// nothing else.
fn sync_items(items: &mut Vec<Json>, matcher: Option<&Json>, agent: &Agent, apart: bool, kept: &mut Vec<Scope>) {
    items.retain_mut(|item| {
        let Json::Obj(entry) = item else { return true };
        let own_matcher = entry.get("matcher").cloned();
        if let Some(Json::Arr(inner)) = entry.get_mut("hooks") {
            let was_empty = inner.is_empty();
            sync_items(inner, own_matcher.as_ref(), agent, apart, kept);
            return was_empty || !inner.is_empty();
        }
        if !refresh(entry, agent, apart) {
            return true;
        }
        let scope = Scope::of(matcher, entry);
        if is_only_ours(entry) && kept.iter().any(|kept| kept.covers(&scope)) {
            return false;
        }
        kept.push(scope);
        true
    });
}
