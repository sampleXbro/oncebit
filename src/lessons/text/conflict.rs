//! Git conflict markers in the graph file: they tell a merge conflict from a damaged file, and hold
//! both sides when Git no longer does.
use crate::js::text::is_line_end;

const OPEN: &str = "<<<<<<<";
const BASE: &str = "|||||||";
const SEPARATOR: &str = "=======";
const CLOSE: &str = ">>>>>>>";

#[derive(Clone, Debug, PartialEq)]
pub struct ConflictSides {
    /// `None` unless every block holds the common ancestor.
    pub base: Option<String>,
    pub ours: String,
    pub theirs: String,
}

/// No line of a JSON file starts like this, so one marker line means a conflict.
pub fn has_conflict_markers(text: &str) -> bool {
    text.split(is_line_end).any(|line| is_marker(line, OPEN) || is_marker(line, CLOSE))
}

fn is_marker(line: &str, marker: &str) -> bool {
    line.strip_prefix(marker).is_some_and(|label| label.is_empty() || label.starts_with(' '))
}

enum Section {
    Common,
    Ours,
    Base,
    Theirs,
}

/// The full text of each side, or `None` without a complete conflict block.
pub fn split_conflict_sides(text: &str) -> Option<ConflictSides> {
    let (mut ours, mut base, mut theirs) = (String::new(), String::new(), String::new());
    let mut section = Section::Common;
    let (mut blocks, mut blocks_with_base) = (0, 0);
    for (line, bare) in text.split_inclusive('\n').zip(text.lines()) {
        match section {
            Section::Common if is_marker(bare, OPEN) => {
                section = Section::Ours;
                blocks += 1;
            }
            Section::Ours if is_marker(bare, BASE) => {
                section = Section::Base;
                blocks_with_base += 1;
            }
            Section::Ours | Section::Base if bare == SEPARATOR => section = Section::Theirs,
            Section::Theirs if is_marker(bare, CLOSE) => section = Section::Common,
            Section::Common => [&mut ours, &mut base, &mut theirs].into_iter().for_each(|side| side.push_str(line)),
            Section::Ours => ours.push_str(line),
            Section::Base => base.push_str(line),
            Section::Theirs => theirs.push_str(line),
        }
    }
    let complete = blocks > 0 && matches!(section, Section::Common);
    complete.then(|| ConflictSides { base: (blocks_with_base == blocks).then_some(base), ours, theirs })
}
