//! What every client is told when it connects: the rules of recall and capture where a project has lessons,
//! else only what the server can do.
use crate::host::command;
use crate::lessons::graph::paths::{find_lessons_project_root, find_lessons_root};
use crate::lessons::graph::place;

pub fn instructions(folder: &str) -> String {
    if find_lessons_root(folder).is_some() {
        return ACTIVE.replace("GRAPH", place::graph());
    }
    match find_lessons_project_root(folder) {
        Some(_) => INACTIVE.replace("NEXT", FIRST_LESSON).replace("GRAPH", place::graph()),
        None => INACTIVE.replace("NEXT", &OUTSIDE.replace("PROGRAM", command())),
    }
}

const ACTIVE: &str = "## Lessons (BLOCKING)

Graph `GRAPH` is canonical; never hand-edit it.

**Recall:** before every file edit or state-changing command, MUST call `lessons_query` with `file`/`command` and obey every match; at task start ALSO call it with `keyword` plus `always: true` for conceptual and universal rules. Pure-read commands and recall itself are exempt.

**Capture:** after any failure, user correction, regression, wrong assumption, useful surprise, repeated friction, or non-obvious fix, MUST self-critique and call `lessons_add` with an imperative rule, a topic, and a trigger.

**Before final:** report `Lesson: captured <id>` or `Lesson: none`. No recall/capture gate = task incomplete.";

const INACTIVE: &str = "## Lessons

This server can keep a git-tracked memory of rules for a repository, recalled before an edit and captured after a failure. No lessons exist here yet, so `lessons_query` returns no matches.

NEXT";

const FIRST_LESSON: &str = "No setup is needed: call `lessons_add` with a rule, a topic, a `topic_summary` and a `file` glob. The first lesson \
    creates `GRAPH` in this project.";
const OUTSIDE: &str = "This folder is in no project, so nothing can be saved here. A project is a Git repository, or a folder where \
    `PROGRAM init` ran.";
