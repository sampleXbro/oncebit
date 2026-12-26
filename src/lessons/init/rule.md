## Lessons (BLOCKING)

Graph `.agentsmesh/lessons/lessons.json` is canonical; never hand-edit it. Manual: `lessons` skill.

**Recall:** before every file edit or state-changing command, MUST run `oncebit lessons query --file <path> --cmd <command> --session auto` and obey matches; at task start, ALSO run `oncebit lessons query --keyword "<task terms>" --always --session auto` for conceptual + universal rules no path/command names. Pure-read commands and recall itself are exempt.

**Capture:** after any failure, user correction, regression, wrong assumption, useful surprise, repeated friction, or non-obvious fix, MUST self-critique and run `oncebit lessons add "<imperative rule>" --topic <id> --trigger-file <glob> --evidence <sha|lesson-id>`. Command rule: `--trigger-cmd '<regex>'`. New topic: `--topic <new-id> --new-topic --topic-summary "<text>"`.

**Before final:** report `Lesson: captured <id>` or `Lesson: none`. No recall/capture gate = task incomplete. Run these in the shell; use MCP `lessons_query` / `lessons_add` only without one.
