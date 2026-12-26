//! The recall entries in `.agentsmesh/hooks.yaml`, which `agentsmesh generate` brings to every tool.
//! Each event has exactly one entry of ours. What the user wrote stays as it is.
use crate::js::text::{is_word, trim};
use crate::js::Json;
use crate::lessons::error::{LessonsError, Result};
use crate::sys::contain::write_inside;
use crate::sys::fs::{exists, read_text};
use crate::sys::path::join;
use crate::yaml::edit::{Editor, Fields};
use crate::yaml::node::{Content, Node};
use crate::yaml::{TOO_LARGE, parse_document};

/// AgentsMesh finds the recall hook by the words of its own command, so ours has them, too.
pub const RECALL_HOOK_COMMAND: &str = "oncebit agentsmesh lessons hook";
/// The same without that word, and the command of AgentsMesh. Entries with them become ours, or the
/// project would recall twice.
const SHORT_COMMAND: &str = "oncebit lessons hook";
const HOST_COMMAND: &str = "agentsmesh lessons hook";

/// The start of a new `hooks.yaml`.
pub const TEMPLATE_HOOKS: &str = r#"# yaml-language-server: $schema=https://unpkg.com/agentsmesh@0.44.0/schemas/hooks.json
# Lifecycle hooks — run shell commands before/after AI tool use
# Events: PreToolUse, PostToolUse, SubagentStart, SubagentStop
# Matcher: tool name pattern (e.g. "Edit|Write", "Bash", "*")
#
# PreToolUse:
#   - matcher: Edit|Write
#     type: command
#     command: npm run lint --fix
#
# PostToolUse:
#   - matcher: Edit|Write
#     type: command
#     command: npm test --passWithNoTests
"#;

pub(super) const HOOKS_FILE: &str = ".agentsmesh/hooks.yaml";

/// The tools that change something.
const TOOL_MATCHER: &str = "Edit|Write|NotebookEdit|Bash|PowerShell";
/// The matcher of the first version, the only one that a newer version replaces.
const LEGACY_TOOL_MATCHER: &str = "Edit|Write|Bash";
/// Each event with recall and the matcher of a new entry.
const RECALL_EVENTS: [(&str, &str); 4] =
    [("PreToolUse", TOOL_MATCHER), ("UserPromptSubmit", "*"), ("PostToolUseFailure", "*"), ("SessionStart", "*")];
/// An older version also had an entry here, where recall comes too late.
const RETIRED_EVENT: &str = "PostToolUse";

#[derive(Clone, Debug, PartialEq)]
pub enum HookOutcome {
    /// The file was missing. It is made from the template.
    Created,
    /// Entries were added, changed or removed.
    Wired,
    Current,
    /// The file is left as it is.
    Skipped { reason: String },
}

/// Whether a command is one that a setup writes: the hook without arguments, maybe started by npx.
pub(super) fn is_managed_command(command: &str) -> bool {
    let command = trim(command);
    let is_name = |word: &str| word.chars().all(|c| c == '-' || is_word(c));
    let is_option = |word: &&str| word.len() > 1 && word.starts_with('-') && is_name(word);
    let mut words = command.split(' ').peekable();
    if words.next_if_eq(&"npx").is_some() {
        while words.next_if(is_option).is_some() {}
    }
    [RECALL_HOOK_COMMAND, SHORT_COMMAND].contains(&command) || words.eq(HOST_COMMAND.split(' '))
}

/// Give each event its recall entry. A missing file is made from the template, if there is one.
pub fn wire_recall_hook(root: &str, template: Option<&str>) -> Result<HookOutcome> {
    let path = join(root, HOOKS_FILE);
    let is_new = !exists(&path);
    let text = match template {
        _ if !is_new => read_text(&path)?,
        Some(template) => template.to_string(),
        None => return Ok(HookOutcome::Skipped { reason: format!("there is no {HOOKS_FILE} to wire it into") }),
    };
    let text = match wired(&text)? {
        Wiring::Skipped(why) => return Ok(HookOutcome::Skipped { reason: format!("{HOOKS_FILE} {why}") }),
        Wiring::Current if !is_new => return Ok(HookOutcome::Current),
        Wiring::Current => text,
        Wiring::Changed(text) => text,
    };
    write_inside(root, &path, &text)?;
    Ok(if is_new { HookOutcome::Created } else { HookOutcome::Wired })
}

enum Wiring {
    Current,
    Changed(String),
    /// Why the file cannot be used, without its name.
    Skipped(String),
}

fn wired(text: &str) -> Result<Wiring> {
    let mut hooks = match parse_document(text) {
        Ok(None) => Node::new(Content::Map(Vec::new()), text.len(), text.len(), text.len()),
        Ok(Some(root)) if matches!(root.content, Content::Map(_)) => root,
        Ok(Some(_)) => return Ok(Wiring::Skipped("does not hold a map of events".into())),
        Err(message) if first_line(&message).contains(" not supported") => return Ok(unsafe_to_edit(&message)),
        Err(message) if message == TOO_LARGE => return Ok(Wiring::Skipped("is larger than 2 MB".into())),
        Err(_) => return Ok(Wiring::Skipped("is not valid YAML".into())),
    };
    let mut editor = Editor::new(text, &hooks);
    if let Err(event) = sync(&mut editor, &mut hooks) {
        return Ok(Wiring::Skipped(format!("takes the entries of {event} from an alias")));
    }
    match editor.finish(&hooks) {
        Ok(Some(text)) => Ok(Wiring::Changed(text)),
        Ok(None) => Ok(Wiring::Current),
        // AgentsMesh ends the whole setup here.
        Err(message) if message.starts_with("Unresolved alias") => Err(LessonsError::other(message)),
        Err(message) => Ok(unsafe_to_edit(&message)),
    }
}

fn unsafe_to_edit(message: &str) -> Wiring {
    Wiring::Skipped(format!("cannot be edited safely: {}", first_line(message)))
}

/// A message of the reader without the part of the file that it shows.
fn first_line(message: &str) -> &str {
    message.split(":\n").next().unwrap_or(message)
}

/// Make the entries of all events right. Fails with an event that has its entries from elsewhere.
fn sync(editor: &mut Editor, hooks: &mut Node) -> std::result::Result<(), &'static str> {
    if let Some(Content::Seq(items)) = hooks.get(RETIRED_EVENT).map(|list| &list.content) {
        let managed = managed(items);
        if managed.len() == items.len() && !managed.is_empty() {
            editor.remove_list(hooks, RETIRED_EVENT);
        } else if let Some(Some(list)) = hooks.get_mut(RETIRED_EVENT) {
            editor.remove_items(list, &managed);
        }
    }
    let mut missing = Vec::new();
    for (event, matcher) in RECALL_EVENTS {
        let entry = vec![("matcher", matcher), ("type", "command"), ("command", RECALL_HOOK_COMMAND)];
        match hooks.get_mut(event) {
            None => missing.push((event, entry)),
            Some(Some(Node { content: Content::Alias(..), .. })) => return Err(event),
            Some(Some(list)) if matches!(&list.content, Content::Seq(items) if !items.is_empty()) => {
                sync_list(editor, list, &entry);
            }
            Some(_) => editor.put_list(hooks, event, &entry),
        }
    }
    editor.add_lists(hooks, &missing);
    Ok(())
}

/// Keep the first recall entry of a list and drop the others, or add one.
fn sync_list(editor: &mut Editor, list: &mut Node, entry: &Fields) {
    let Content::Seq(items) = &mut list.content else { return };
    let managed = managed(items);
    let Some((&first, others)) = managed.split_first() else { return editor.add_item(list, entry) };
    if let Some(item) = items.get_mut(first) {
        // The matcher is a choice of the user, except the one of the first version.
        let is_tool_event = entry.contains(&("matcher", TOOL_MATCHER));
        let is_chosen = match item.get("matcher").map(|matcher| &matcher.content) {
            None | Some(Content::Scalar(Json::Null)) => false,
            Some(Content::Scalar(Json::Str(text))) => text != LEGACY_TOOL_MATCHER || !is_tool_event,
            Some(_) => true,
        };
        editor.set(item, &entry[usize::from(is_chosen)..]);
    }
    editor.remove_items(list, others);
}

/// The places of the recall entries in a list.
fn managed(items: &[Node]) -> Vec<usize> {
    let is_managed = |item: &Node| match item.get("command").map(|command| &command.content) {
        Some(Content::Scalar(Json::Str(command))) => is_managed_command(command),
        _ => false,
    };
    items.iter().enumerate().filter(|(_, item)| is_managed(item)).map(|(place, _)| place).collect()
}
