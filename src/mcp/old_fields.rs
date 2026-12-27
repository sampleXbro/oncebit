//! The fields of older versions. A client that still sends them gets the same answer; the list of tools names only the new ones.
use crate::js::{Json, Map};

const QUERY: &[(&str, &str)] = &[("cmd", "command"), ("max-tokens", "max_tokens"), ("no-dedup", "no_dedup")];
/// Where a list and a single value had two names, the list counted.
const ADD: &[(&str, &str)] = &[
    ("trigger_files", "file"),
    ("trigger_file", "file"),
    ("trigger_commands", "command"),
    ("trigger_cmd", "command"),
    ("trigger_keywords", "keyword"),
    ("trigger_kw", "keyword"),
    ("rationale", "why"),
];

/// The input of a tool with the names of today. What is no old field stays, and the check of the input names it.
pub fn renamed(tool: &str, args: &Json) -> Json {
    let Json::Obj(args) = args else { return args.clone() };
    let mut args = args.clone();
    match tool {
        "lessons_query" => rename(&mut args, QUERY),
        "lessons_add" => {
            rename(&mut args, ADD);
            if args.get("scope").and_then(Json::as_str) == Some("always") {
                args.remove("scope");
                args.insert("always", Json::Bool(true));
            }
            // A summary makes a new topic now. Without this field it did nothing before.
            if let Some(Json::Bool(allowed)) = args.get("new_topic").cloned() {
                args.remove("new_topic");
                args.retain(|name, _| allowed || name != "topic_summary");
            }
        }
        _ => {}
    }
    Json::Obj(args)
}

fn rename(args: &mut Map<Json>, names: &[(&str, &str)]) {
    for (old, new) in names {
        if let Some(value) = args.remove(old).filter(|_| !args.contains_key(new)) {
            args.insert(*new, value);
        }
    }
}
