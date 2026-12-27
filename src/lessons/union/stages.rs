//! The three versions of the graph in an unfinished merge: from the index of Git, or rebuilt from the
//! conflict markers in the file.
use super::sides::{MergedSides, UnreadableSide, union_graph_texts};
use crate::js::text::trim;
use crate::lessons::error::{LessonsError, Result};
use crate::lessons::graph::{paths::graph_file_path, place::graph_path};
use crate::lessons::text::conflict::{has_conflict_markers, split_conflict_sides};
use crate::sys::{fs, git};

/// `None`: that version has no such file.
#[derive(Clone, Debug, PartialEq)]
pub struct ConflictTexts {
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

impl ConflictTexts {
    pub fn union(&self) -> std::result::Result<MergedSides, UnreadableSide> {
        union_graph_texts(self.base.as_deref(), self.ours.as_deref(), self.theirs.as_deref())
    }
}

/// The versions that Git holds while the graph is unmerged; `None` when it is not, or without Git.
pub fn read_index_stages(root: &str) -> Result<Option<ConflictTexts>> {
    let listed = git::run(root, &["ls-files", "-u", "--", graph_path(root)], None);
    let mut objects: [Option<&str>; 3] = [None; 3];
    if listed.ok() {
        for (object, stage) in listed.stdout.lines().filter_map(unmerged_entry) {
            objects[stage - 1] = Some(object);
        }
    }
    if objects == [None; 3] {
        return Ok(None);
    }
    let read = |stage: usize| objects[stage - 1].map(|object| read_object(root, object, stage)).transpose();
    Ok(Some(ConflictTexts { base: read(1)?, ours: read(2)?, theirs: read(3)? }))
}

/// The object and the stage, from 1 to 3, of a line `<mode> <object> <stage>\t<path>`.
fn unmerged_entry(line: &str) -> Option<(&str, usize)> {
    let mut words = line.split_once('\t')?.0.split(' ').skip(1);
    let (object, stage) = (words.next()?, words.next()?.parse().ok()?);
    (1..=3).contains(&stage).then_some((object, stage))
}

fn read_object(root: &str, object: &str, stage: usize) -> Result<String> {
    let found = git::run(root, &["cat-file", "blob", object], None);
    if found.ok() {
        return Ok(found.stdout);
    }
    Err(LessonsError::other(format!("git could not read merge stage {stage}: {}", trim(&found.stderr))))
}

/// The versions that the conflict markers in the file tell; `None` when it has no markers.
pub fn read_marker_sides(root: &str) -> Result<Option<ConflictTexts>> {
    let path = graph_file_path(root);
    if !fs::exists(&path) {
        return Ok(None);
    }
    let text = fs::read_text(&path)?;
    if !has_conflict_markers(&text) {
        return Ok(None);
    }
    let sides = split_conflict_sides(&text).ok_or_else(|| LessonsError::other(format!(
        "{} has conflict markers, but they are incomplete, so the two sides cannot be rebuilt. \
         Resolve it by hand, keeping the lessons from both branches.",
        graph_path(root)
    )))?;
    Ok(Some(ConflictTexts { base: sides.base, ours: Some(sides.ours), theirs: Some(sides.theirs) }))
}
