//! What a hook payload says about a tool call. Every field can be missing or of the wrong type.
use super::files::{file_in_error, patch_files, project_path};
use super::project::Project;
use crate::js::{Json, text::lower};
use crate::lessons::text::{diff::{diff_terms, term_bag}, failure::failure_text, patch::PatchInfo};
use crate::lessons::types::Query;

/// Tools that only read, in the names of all hosts.
const READ_ONLY_TOOLS: [&str; 24] = [
    "read", "glob", "grep", "ls", "notebookread", "webfetch", "websearch", "view", "view_image", "read_file",
    "read_many_files", "list_dir", "list_directory", "search_file_content", "grep_search", "grep_files", "file_search",
    "glob_file_search", "codebase_search", "semantic_search", "web_fetch", "web_search", "google_web_search", "fetch_webpage",
];

/// A text that is not empty.
pub fn text_field<'p>(object: &'p Json, key: &str) -> Option<&'p str> {
    object.get(key)?.as_str().filter(|text| !text.is_empty())
}

/// The agent context of a payload. A sub-agent sends the session of its parent, but it starts without
/// what the parent was shown, so it counts as a session of its own.
pub fn context_session_id(payload: &Json) -> Option<String> {
    let session = text_field(payload, "session_id")?;
    let agent = text_field(payload, "agent_id");
    Some(agent.map_or_else(|| session.to_string(), |agent| format!("{session}:agent-{agent}")))
}

/// A tool that is not known may write.
pub fn is_read_only_tool(payload: &Json) -> bool {
    text_field(payload, "tool_name").is_some_and(|name| READ_ONLY_TOOLS.contains(&lower(name).as_str()))
}

/// The files of a tool call, as the payload spells them.
pub fn named_files<'p>(payload: &'p Json, patch: Option<&'p PatchInfo>) -> Vec<&'p str> {
    match patch {
        Some(patch) => patch.paths.iter().map(String::as_str).collect(),
        None => payload.get("tool_input").and_then(named_file).into_iter().collect(),
    }
}

/// Notebook tools have a field of their own.
fn named_file(input: &Json) -> Option<&str> {
    text_field(input, "file_path").or_else(|| text_field(input, "notebook_path"))
}

/// What a tool call touches.
pub struct Action {
    /// The file that a failure is logged for, of a patch the one that the error names, else the first.
    pub file: Option<String>,
    /// Relative to the project; those of a patch in the order of `patch_files`.
    pub files: Vec<String>,
    pub command: Option<String>,
    /// The words of the text being written.
    pub keyword: Option<String>,
}

impl Action {
    /// A patch counts as its files, not as a command.
    pub fn read(payload: &Json, patch: Option<&PatchInfo>, project: &Project) -> Self {
        let words = |bag: String| Some(bag).filter(|bag| !bag.is_empty());
        if let Some(patch) = patch {
            let files = patch_files(&patch.paths, project);
            let named = failure_text(payload).and_then(|error| file_in_error(error, &files, &project.start));
            let file = named.map(str::to_string).or_else(|| Some(files.first()?.path.clone()));
            let files = files.into_iter().map(|file| file.path).collect();
            return Self { file, files, command: None, keyword: words(term_bag(&patch.added)) };
        }
        let input = payload.get("tool_input").unwrap_or(&Json::Null);
        let file = named_file(input).map(|file| project_path(file, project));
        Self {
            files: file.clone().into_iter().collect(),
            file,
            command: text_field(input, "command").map(str::to_string),
            keyword: words(diff_terms(input)),
        }
    }

    /// One query for each file, or a single one without a file.
    pub fn queries(&self) -> Vec<Query> {
        let query = |file| Query { file, command: self.command.clone(), keyword: self.keyword.clone() };
        if self.files.is_empty() { vec![query(None)] } else { self.files.iter().cloned().map(Some).map(query).collect() }
    }
}
