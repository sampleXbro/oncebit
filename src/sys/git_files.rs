//! Adds lines to `.gitignore` and `.gitattributes`. Lines that are there stay as they are.
use super::fs::{IoFail, IoResult, append_text, make_parent, read_text, read_utf8, remove_all, replace_text, temp_name};
use super::{contain::assert_inside, path::join};
use crate::js::text::{strip_bom, trim};

/// Add patterns to a `.gitignore`, such as `.oncebit/.gitignore`, unless a line covers them. Returns whether the file changed.
pub fn ensure_gitignore_entries(root: &str, name: &str, entries: &[&str]) -> IoResult<bool> {
    // Line endings become the ones of AgentsMesh. It does not do this for `.gitattributes`.
    let unix = |text: String| text.replace("\r\n", "\n").replace('\r', "\n");
    ensure_entries(root, name, entries, is_ignored, unix)
}

/// Add lines to a `.gitattributes` unless they are there. Returns whether the file changed.
pub fn ensure_gitattributes_entries(root: &str, name: &str, entries: &[&str]) -> IoResult<bool> {
    ensure_entries(root, name, entries, |entry, lines| lines.contains(&trim(entry)), |text| text)
}

fn ensure_entries(
    root: &str,
    name: &str,
    entries: &[&str],
    is_there: impl Fn(&str, &[&str]) -> bool,
    finish: impl Fn(String) -> String,
) -> IoResult<bool> {
    let path = &join(root, name);
    let text = match read_text(path) {
        Err(fail) if fail.code == "ENOENT" => String::new(),
        text => text.map_err(|fail| explain(fail, "read", path, "Ensure the file exists and is readable."))?,
    };
    let text = strip_bom(&text);
    let is_entry = |line: &&str| !line.is_empty() && !line.starts_with('#');
    let lines: Vec<&str> = text.split('\n').map(trim).filter(is_entry).collect();
    let missing: Vec<&str> = entries.iter().copied().filter(|entry| !is_there(entry, &lines)).collect();
    if missing.is_empty() {
        return Ok(false);
    }
    // The new file takes the place of a link and has the text from behind it.
    assert_inside(root, path)?;
    let new_lines = format!("{}\n", missing.join("\n"));
    let gap = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    make_parent(path)?;
    let written = if text.contains('\u{fffd}') && read_utf8(path).is_err() {
        // Written back, the letters of another encoding would be lost.
        append_text(path, &format!("{gap}{new_lines}"))
    } else {
        replace_text(path, &finish(format!("{text}{gap}{new_lines}")))
    };
    written.map_err(|fail| {
        let _ = remove_all(&temp_name(path));
        explain(fail, "write", path, "Check permissions and disk space.")
    })?;
    Ok(true)
}

fn explain(fail: IoFail, call: &str, path: &str, advice: &str) -> IoFail {
    IoFail { message: format!("Failed to {call} {path}: {}. {advice}", fail.message), ..fail }
}

/// Whether a line is the entry or ignores a folder above it.
fn is_ignored(entry: &str, lines: &[&str]) -> bool {
    let is_folder = |line: &str, folder: &str| matches!(line.strip_prefix(folder), Some("" | "/" | "/**"));
    let mut path = entry.strip_suffix('/').unwrap_or(entry);
    while let Some((folder, _)) = path.rsplit_once('/').filter(|(folder, _)| !folder.is_empty()) {
        if lines.iter().any(|line| is_folder(line, folder)) {
            return true;
        }
        path = folder;
    }
    lines.contains(&entry)
}
