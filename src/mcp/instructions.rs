//! What every client is told when it connects: the rules of recall and capture where a project has lessons,
//! else only what the server can do.
use crate::lessons::graph::paths::find_lessons_root;

pub fn instructions(folder: &str) -> &'static str {
    if find_lessons_root(folder).is_some() { ACTIVE } else { INACTIVE }
}

const ACTIVE: &str = "## Lessons (BLOCKING)

Graph `.agentsmesh/lessons/lessons.json` is canonical; never hand-edit it. Full manual: the `lessons` skill.

**Recall:** before every file edit or state-changing command, MUST call `lessons_query` with `file`/`command` and obey every match; at task start ALSO call it with `keyword` plus `always: true` for conceptual and universal rules. Pure-read commands and recall itself are exempt.

**Capture:** after any failure, user correction, regression, wrong assumption, useful surprise, repeated friction, or non-obvious fix, MUST self-critique and call `lessons_add` with an imperative rule, a topic, and a trigger.

**Before final:** report `Lesson: captured <id>` or `Lesson: none`. No recall/capture gate = task incomplete.";

const INACTIVE: &str = "## Lessons

This server can keep a git-tracked memory of rules for a repository, recalled before an edit and captured after a failure. No lessons exist here yet, so `lessons_query` returns no matches.

No setup is needed: call `lessons_add` with a rule, a topic, `new_topic: true`, a `topic_summary` and a `trigger_file` glob. The first lesson creates `.agentsmesh/lessons/lessons.json` inside this repository: in the nearest folder with `agentsmesh.yaml`, else at the repository root.";
