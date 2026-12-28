//! The folder of a project that holds its rules, and the file that marks a project. A host program chooses them for a run.
use crate::sys::{fs, path::{from_system, join}};
use std::sync::OnceLock;

/// Each path is relative to the project.
struct Place {
    folder: String,
    graph: String,
    config: String,
    links: String,
    snapshot: String,
    ignore: String,
    attributes: String,
}

pub const USUAL: &str = ".oncebit";
static PLACE: OnceLock<Place> = OnceLock::new();
static MARKER: OnceLock<String> = OnceLock::new();

fn place() -> &'static Place {
    PLACE.get_or_init(|| Place::of(USUAL))
}

impl Place {
    fn of(folder: &str) -> Self {
        let file = |name: &str| format!("{folder}/{name}");
        Self {
            folder: folder.into(),
            graph: file("lessons.json"),
            config: file("config.json"),
            links: file("links.json"),
            snapshot: file("cache/project.idx"),
            ignore: file(".gitignore"),
            attributes: file(".gitattributes"),
        }
    }
}

/// Takes another folder for the whole run, before anything asks for it. Texts, patterns of Git and command lines hold its
/// name, so it has only plain characters.
pub fn choose(folder: &str) -> Result<(), String> {
    let folder = from_system(folder);
    let parts: Vec<&str> = folder.split('/').filter(|part| !matches!(*part, "" | ".")).collect();
    let is_plain = |part: &&str| part.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'));
    let is_refused = |part: &&str| *part == ".." || part.starts_with('-') || part.eq_ignore_ascii_case(".git");
    if folder.starts_with('/') || parts.is_empty() || !parts.iter().all(is_plain) || parts.iter().any(is_refused) {
        return Err(format!("--folder: {folder} is no folder for rules. Give one inside the project, with letters, digits, dots, - and _."));
    }
    let _ = PLACE.set(Place::of(&parts.join("/")));
    Ok(())
}

/// Takes the file that marks a project of a host, before anything looks for one.
pub fn mark(file: &str) -> Result<(), String> {
    if matches!(file, "" | "." | "..") || file.contains(['/', '\\']) {
        return Err(format!("--marker: {file:?} is no name of a file. Give the name alone, such as tool.yaml."));
    }
    let _ = MARKER.set(file.into());
    Ok(())
}

pub fn folder() -> &'static str {
    &place().folder
}

pub fn graph() -> &'static str {
    &place().graph
}

pub fn config() -> &'static str {
    &place().config
}

/// The reviewed links of the exact index.
pub fn links() -> &'static str {
    &place().links
}

/// The snapshot of the exact index, which `sync` of the Node.js library makes.
pub fn snapshot() -> &'static str {
    &place().snapshot
}

/// What keeps the logs out of Git.
pub fn ignore_file() -> &'static str {
    &place().ignore
}

/// What names the merge driver for the whole team.
pub fn attributes_file() -> &'static str {
    &place().attributes
}

/// Whether a project has rules or settings. The snapshot and the links of the exact index do not count.
pub fn is_used(root: &str) -> bool {
    fs::exists(&join(root, graph())) || fs::exists(&join(root, config()))
}

/// Whether a project of the host starts here, with rules or without.
pub fn is_marked(root: &str) -> bool {
    MARKER.get().is_some_and(|file| fs::exists(&join(root, file)))
}
