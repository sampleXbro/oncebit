//! What a session remembers, step by step, against answers of AgentsMesh.
mod common;

use common::{Report, TempDir, golden, is_root, list, set_mode, text};
use oncebit::js::number::{num, round};
use oncebit::js::{Json, to_json};
use oncebit::lessons::session::cache::{clear_seen_for_session_start, commit_seen, open_session_dedup};
use oncebit::lessons::session::store::seen_store_path;
use oncebit::lessons::session::window::{AUTO_SESSION_TTL_MS, day_bucket_id};
use oncebit::lessons::types::SessionOptions;
use oncebit::sys::{env::now_ms, fs};

fn words(value: Option<&Json>) -> Vec<String> {
    value.and_then(Json::as_arr).unwrap_or_default().iter().map(|word| text(word).to_string()).collect()
}

fn options(step: &Json) -> SessionOptions<'_> {
    let ttl = step.get("ttl").and_then(Json::as_bool) == Some(true);
    SessionOptions { id: Some(session(step)), no_dedup: false, ttl_ms: ttl.then_some(AUTO_SESSION_TTL_MS) }
}

fn session(step: &Json) -> &str {
    step.get("session").and_then(Json::as_str).unwrap_or("s1")
}

fn ago(minutes: &Json) -> Json {
    Json::Num(now_ms() as f64 - minutes.as_num().unwrap() * 60_000.0)
}

/// The text of a stored file; times are minutes before now.
fn content(put: &Json) -> String {
    let Some(seen) = put.get("seen").and_then(Json::as_obj) else {
        return put.as_str().map_or_else(|| to_json(put), str::to_string);
    };
    let seen = Json::object(seen.iter().map(|(id, minutes)| (id, Some(ago(minutes)))));
    to_json(&Json::object([("v", Some(Json::Num(2.0))), ("lastAt", put.get("last").map(ago)), ("seen", Some(seen))]))
}

fn show(root: &str, step: &Json) {
    let dedup = open_session_dedup(root, options(step)).unwrap();
    if let Some(between) = step.get("between") {
        // The same millisecond would count as earlier.
        std::thread::sleep(std::time::Duration::from_millis(2));
        show(root, between);
    }
    commit_seen(&dedup, &words(step.get("show")));
}

/// Times as whole minutes before now, as the exporter writes them.
fn relative(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit()) {
        let end = rest[at..].find(|c: char| !c.is_ascii_digit() && c != '.').map_or(rest.len(), |n| at + n);
        let (before, number) = (&rest[..at], &rest[at..end]);
        out.push_str(before);
        match number.parse::<f64>() {
            Ok(ms) if ms > 1e12 => out.push_str(&format!("<{}>", num(round((now_ms() as f64 - ms) / 60_000.0)))),
            _ => out.push_str(number),
        }
        rest = &rest[end..];
    }
    out + rest
}

#[test]
fn sessions_remember_the_same_lessons() {
    let mut report = Report::default();
    for case in list(&golden("session"), "runs") {
        let dir = TempDir::new();
        let root = dir.path();
        let steps = case.get("steps").and_then(Json::as_arr).unwrap();
        for (at, (step, want)) in steps.iter().zip(list(case, "answers")).enumerate() {
            let path = seen_store_path(session(step).trim(), Some(&root));
            if let Some(put) = step.get("put") {
                fs::make_parent(&path).unwrap();
                fs::write_text(&path, &content(put)).unwrap();
            } else if step.get("show").is_some() {
                show(&root, step);
            } else if step.get("open").is_none() {
                let source = step.get("start").and_then(Json::as_str);
                clear_seen_for_session_start(source, step.get("session").and_then(Json::as_str), &root);
            }
            let mut seen: Vec<String> = open_session_dedup(&root, options(step)).unwrap().seen.into_iter().collect();
            seen.sort();
            let file = fs::read_text(&path).ok().map(|text| relative(&text));
            let got = Json::Arr(vec![Json::strings(&seen), file.map_or(Json::Null, Json::Str)]);
            report.check((at, &steps[..=at]), got, want.clone());
        }
        for name in ["s1", "S/2"] {
            let _ = fs::remove_all(&seen_store_path(name, Some(&root)));
        }
    }
}

#[test]
fn a_new_host_session_also_forgets_the_agents_own_recalls() {
    let mut report = Report::default();
    for case in list(&golden("session"), "own") {
        let case = case.as_arr().unwrap();
        let dir = TempDir::new();
        let path = seen_store_path(&day_bucket_id(), Some(&dir.path()));
        fs::make_parent(&path).unwrap();
        fs::write_text(&path, "[\"a\"]").unwrap();
        clear_seen_for_session_start(case[0].as_str(), Some("s1"), &dir.path());
        report.check(&case[0], fs::exists(&path), case[1].as_bool().unwrap());
        let _ = fs::remove_all(&path);
    }
}

#[test]
fn nothing_is_remembered_when_that_is_switched_off() {
    let options = SessionOptions { id: Some("s1"), no_dedup: true, ttl_ms: None };
    assert!(open_session_dedup("/project", options).is_none());
}

/// In `/tmp` of Linux the folder can belong to another user. Waiting for it would delay every single recall.
#[test]
fn a_folder_that_cannot_be_written_costs_no_time() {
    use oncebit::lessons::session::store::update_seen_store;
    if is_root() {
        return;
    }
    let dir = TempDir::new();
    let stored = dir.write("seen/s1.json", "[\"a\"]");
    set_mode(dir.join("seen"), 0o555);
    let started = std::time::Instant::now();
    let mut known = Vec::new();
    update_seen_store(&stored, |seen| {
        known.clone_from(&seen.ids);
        None
    });
    let waited = started.elapsed();
    set_mode(dir.join("seen"), 0o755);
    assert_eq!(known, ["a"]);
    assert!(waited.as_millis() < 1000, "{waited:?}");
}
