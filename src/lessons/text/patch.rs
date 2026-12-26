//! Codex edits files with `apply_patch`: its hook payload holds a patch text and no file path.
use crate::js::{Json, text::{cmp, is_line_end, trim, trim_end}};

const FILE_HEADERS: [&str; 4] = ["*** Add File: ", "*** Update File: ", "*** Delete File: ", "*** Move to: "];

/// Where a tool call may carry the patch.
const PATCH_FIELDS: [&str; 3] = ["patch", "command", "input"];

#[derive(Clone, Debug, PartialEq)]
pub struct PatchInfo {
    /// Every touched path once, in the order of the patch.
    pub paths: Vec<String>,
    /// The added lines without their `+`, the files by path.
    pub added: String,
}

pub fn parse_patch(text: &str) -> PatchInfo {
    let mut files: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut added = Vec::new(); // the lines in front of the first file
    let mut current = None;
    for line in text.lines() {
        if let Some(path) = header_path(line) {
            current = files.iter().position(|(known, _)| *known == path).or_else(|| {
                files.push((path, Vec::new()));
                Some(files.len() - 1)
            });
        } else if let Some(content) = line.strip_prefix('+').filter(|content| !content.starts_with("++")) {
            current.map_or(&mut added, |at: usize| &mut files[at].1).push(content);
        }
    }
    let paths = files.iter().map(|(path, _)| path.to_string()).collect();
    files.sort_by(|(a, _), (b, _)| cmp(a, b));
    added.extend(files.into_iter().flat_map(|(_, lines)| lines));
    PatchInfo { paths, added: added.join("\n") }
}

/// The path of a header line, without the white space behind it. A header with only white space
/// names its first character.
fn header_path(line: &str) -> Option<&str> {
    let rest = FILE_HEADERS.iter().find_map(|header| line.strip_prefix(header))?;
    let first = rest.chars().next()?.len_utf8();
    let path = &rest[..trim_end(rest).len().max(first)];
    (!path.contains(is_line_end)).then_some(path)
}

/// The patch of a tool call, if it names a file. Any tool counts when the text has a
/// `*** Begin Patch` line, because Codex may report an edit; `apply_patch` needs no such line.
pub fn patch_from_tool_input(tool_name: Option<&Json>, tool_input: Option<&Json>) -> Option<PatchInfo> {
    let is_patch_tool = tool_name.and_then(Json::as_str) == Some("apply_patch");
    let texts = PATCH_FIELDS.iter().filter_map(|field| tool_input?.get(field)?.as_str());
    texts.filter(|text| is_patch_tool || has_begin_line(text)).map(parse_patch).find(|patch| !patch.paths.is_empty())
}

fn has_begin_line(text: &str) -> bool {
    text.split(is_line_end).any(|line| line.strip_prefix("*** Begin Patch").is_some_and(|rest| trim(rest).is_empty()))
}
