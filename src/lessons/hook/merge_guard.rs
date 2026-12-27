//! A warning for an agent that is about to stage or commit while the graph is in a merge conflict. When Git
//! could not start the merge driver, the file has this branch's lessons and no conflict markers, so a
//! commit would drop the lessons of the other branch.
use crate::host::NAME;
use super::project::Project;
use crate::lessons::command::staging::may_stage_graph;
use crate::lessons::graph::paths::graph_file_path;
use crate::lessons::graph::problem::{ProblemKind, problem_from_load_and_git};

/// The command is checked first, so that Git runs only for one that can stage the graph.
pub fn merge_staging_notice(project: &Project, command: Option<&str>) -> Option<String> {
    let root = &project.root;
    command.filter(|command| may_stage_graph(command, &project.start, &graph_file_path(root)))?;
    let problem = problem_from_load_and_git(root, project.graph())?;
    let is_conflict = problem.kind == ProblemKind::Conflict;
    is_conflict.then(|| format!("{NAME}: do not stage or commit yet. {}", problem.message))
}
