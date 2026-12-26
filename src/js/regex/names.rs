//! Group names and the references to them.
use super::group::Frame;
use super::parse::Result;

/// Names of finished groups with their place in the tree, and names used by `\k<…>`.
#[derive(Default)]
pub(super) struct Names {
    groups: Vec<(String, Vec<(usize, usize)>)>,
    pub references: Vec<String>,
    next_id: usize,
}

impl Names {
    /// Two groups may share a name only in different alternatives of one group.
    pub(super) fn close(&mut self, closed: &Frame, parents: &[Frame]) -> Result<()> {
        let Some(name) = &closed.name else { return Ok(()) };
        let place: Vec<(usize, usize)> = parents.iter().map(|f| (f.id, f.option())).collect();
        let apart = |other: &[(usize, usize)]| other.iter().any(|(id, option)| place.iter().any(|(i, o)| i == id && o != option));
        if self.groups.iter().any(|(other, at)| other == name && !apart(at)) {
            return Err("Duplicate capture group name".into());
        }
        self.groups.push((name.clone(), place));
        Ok(())
    }

    pub(super) fn check_references(&self) -> Result<()> {
        let known = |name: &String| self.groups.iter().any(|(group, _)| group == name);
        if self.references.iter().all(known) { Ok(()) } else { Err("Invalid named capture referenced".into()) }
    }

    pub(super) fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }
}
