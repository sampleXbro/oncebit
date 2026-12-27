//! Reads the old store. Its index came with the repository, so the paths in it are not trusted: a topic file
//! outside the lessons folder could be any file of the user.
use super::parse::{Cluster, parse_index};
use super::rules::{LegacyRule, parse_rules};
use crate::js::text::slice;
use crate::lessons::capture::add::AddTriggers;
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{dir_guard::assert_lessons_dir_inside_project, paths::lessons_paths};
use crate::sys::path::{join, normalize, to_slash};
use crate::sys::{contain::path_inside_root, fs};
use crate::yaml;

const LESSONS_DIR: &str = ".agentsmesh/lessons";
/// Each rule gets all triggers of its topic, and many topics may name one file, so a small store could fill the
/// memory. About this many bytes all lessons may take together.
const MAX_SIZE: usize = 64 << 20;
/// About the memory of the id of a trigger, or of a rule without its text.
const ITEM_SIZE: usize = 64;

/// A topic of the old store. All its rules have the same triggers.
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyTopic {
    pub id: String,
    pub summary: String,
    pub triggers: AddTriggers,
    /// The evidence starts with the place of the rule in its file.
    pub rules: Vec<LegacyRule>,
}

/// Reads all topics, or fails at the first thing that cannot be imported.
pub fn read_legacy_store(root: &str) -> Result<Vec<LegacyTopic>> {
    // For the merge, which reads the store before it takes the lock.
    assert_lessons_dir_inside_project(root)?;
    let index = lessons_paths(root).index;
    let folder = join(root, LESSONS_DIR);
    // With rules in `.oncebit/`, the first check was about another folder.
    if !path_inside_root(root, &folder) || !path_inside_root(&folder, &index) {
        return Err(LessonsError::other(format!(
            "{LESSONS_DIR}/index.yaml is a link to a file outside {LESSONS_DIR}/. Refusing to migrate (legacy artifacts left intact)."
        )));
    }
    let index = yaml::parse(&fs::read_text(&index)?).map_err(|message| LessonsError::other(if message == yaml::TOO_LARGE {
        format!("{LESSONS_DIR}/index.yaml is larger than 2 MB. Nothing was changed.")
    } else {
        message
    }))?;
    let mut size = 0;
    let read = |c: Cluster| {
        let (mut rules, length) = read_rules(root, &c.file)?;
        let triggers = c.triggers.files.len() + c.triggers.commands.len() + c.triggers.keywords.len();
        // Each lesson has the topic in its id and its topics, and the file in its evidence.
        let copied = ITEM_SIZE * (1 + triggers) + 2 * c.topic.len() + c.file.len();
        size += length + rules.iter().map(|rule| copied + ITEM_SIZE * rule.evidence.len()).sum::<usize>();
        if size > MAX_SIZE {
            return Err(LessonsError::other(format!(
                "Legacy lessons were not migrated: with topic \"{}\" they would take more than {} MB. Nothing was changed.",
                slice(&c.topic, 0, 100),
                MAX_SIZE >> 20
            )));
        }
        for (i, rule) in rules.iter_mut().enumerate() {
            rule.evidence.insert(0, format!("{}#rule-{}", c.file, i + 1));
            rule.evidence.iter_mut().for_each(|source| source.insert_str(0, "legacy:"));
        }
        Ok(LegacyTopic { rules, id: c.topic, summary: c.summary, triggers: c.triggers })
    };
    parse_index(&index)?.into_iter().map(read).collect()
}

/// The rules of a topic file, and how long the file is.
fn read_rules(root: &str, file: &str) -> Result<(Vec<LegacyRule>, usize)> {
    let path = topic_path(root, file)?;
    if !fs::exists(&path) {
        return Err(LessonsError::other(format!(
            "Legacy topic file is missing: {file}. Refusing to migrate (legacy artifacts left intact)."
        )));
    }
    let text = fs::read_text(&path)?;
    let rules = parse_rules(&text).map_err(|line| LessonsError::other(format!(
        "Legacy lessons were not migrated: {file} line {line} is a list item outside a \"## Rules\" or \"## Lessons\" section. \
         Move it under one of them or delete it, then run `oncebit import`. Nothing was changed."
    )))?;
    Ok((rules, text.len()))
}

/// The full path of a topic file. It must lie in the lessons folder as written, and also once links are followed.
fn topic_path(root: &str, file: &str) -> Result<String> {
    let written = to_slash(file);
    let has_drive = matches!(written.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    let path = normalize(&written);
    let below = path.strip_prefix(LESSONS_DIR).is_some_and(|rest| rest.starts_with('/'));
    let path = join(root, &path);
    if !has_drive && below && path_inside_root(&join(root, LESSONS_DIR), &path) {
        return Ok(path);
    }
    Err(LessonsError::coded("LEGACY_TOPIC_PATH_OUTSIDE", format!(
        "Legacy topic file path is outside {LESSONS_DIR}/: {file}. Refusing to migrate (legacy artifacts left intact)."
    )))
}
