//! The folder of a project that holds its rules: `.oncebit/`, or `.agentsmesh/lessons/` where AgentsMesh looks for them.
use crate::sys::{fs, path::join};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Own,
    AgentsMesh,
}

impl Place {
    /// The place of a project. Rules are never moved: the first place that is there counts, also while a merge has
    /// removed the file. A new project of AgentsMesh gets the one that AgentsMesh reads.
    pub fn of(root: &str) -> Self {
        let has = |path: &str| fs::exists(&join(root, path));
        // The writer refuses a link to nowhere with its name.
        let is_dead_link = |path: &str| fs::is_link(&join(root, path)) && !has(path);
        let folder = Self::AgentsMesh.folder();
        let is_of_agentsmesh = || has(folder) || has("agentsmesh.yaml") || [".agentsmesh", folder].into_iter().any(is_dead_link);
        if !Self::Own.is_used(root) && is_of_agentsmesh() { Self::AgentsMesh } else { Self::Own }
    }

    /// Whether it holds rules or settings. The snapshot and the links of the exact index in `.oncebit/` do not count.
    pub fn is_used(self, root: &str) -> bool {
        fs::exists(&join(root, self.graph())) || fs::exists(&join(root, self.config()))
    }

    /// Relative to the project, like the two files.
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Own => ".oncebit",
            Self::AgentsMesh => ".agentsmesh/lessons",
        }
    }

    pub const fn graph(self) -> &'static str {
        match self {
            Self::Own => ".oncebit/lessons.json",
            Self::AgentsMesh => ".agentsmesh/lessons/lessons.json",
        }
    }

    pub const fn config(self) -> &'static str {
        match self {
            Self::Own => ".oncebit/config.json",
            Self::AgentsMesh => ".agentsmesh/lessons/config.json",
        }
    }
}

/// The graph of a project for messages and Git, relative to the project.
pub fn graph_path(root: &str) -> &'static str {
    Place::of(root).graph()
}

/// The place that does not count although it holds rules, too.
pub fn passed_over(root: &str) -> Option<Place> {
    let is_filled = |place: Place| fs::exists(&join(root, place.graph()));
    (is_filled(Place::Own) && is_filled(Place::AgentsMesh)).then_some(Place::AgentsMesh)
}

/// Nobody should wonder why a rule is never shown.
pub fn two_places_warning(root: &str) -> Option<String> {
    let (counts, unused) = (Place::of(root).graph(), passed_over(root)?.graph());
    Some(format!("Two files hold lessons. {counts} counts, and {unused} is not read. Add its rules again, or delete it."))
}
