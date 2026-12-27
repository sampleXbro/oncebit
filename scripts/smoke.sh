#!/bin/sh
# Takes a built program through the first day of a new user, in a throwaway Git project.
# Usage: sh scripts/smoke.sh PROGRAM [VERSION]
# PROGRAM must be called oncebit or oncebit.exe, because hooks and Git start it by this name.
set -eu

fail() {
    echo "Smoke test failed: $1" >&2
    exit 1
}

same() { # WHAT GOT WANTED
    [ "$2" = "$3" ] || fail "$1
  got:    $2
  wanted: $3"
}

has() { # WHAT TEXT PART
    case "$2" in *"$3"*) ;; *) fail "$1
  got:         $2
  wanted part: $3" ;; esac
}

# A path as the tools of this system write it, inside a JSON text.
json_path() {
    if command -v cygpath >/dev/null 2>&1; then cygpath -w "$1" | sed 's/\\/\\\\/g'; else printf '%s' "$1"; fi
}

here=$(cd "$(dirname "$0")/.." && pwd)
folder=$(cd "$(dirname "$1")" && pwd)
version=${2:-$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/home" "$work/tmp" "$work/my project"

# Nothing of the person or agent that runs this test may change the answers.
unset ONCEBIT_BIN CLAUDE_PROJECT_DIR CLAUDE_ENV_FILE CLAUDE_CODE_SESSION_ID CODEX_THREAD_ID || true
unset ONCEBIT_SESSION_ID ONCEBIT_TELEMETRY ONCEBIT_OUTCOME_LOG ONCEBIT_CONTEXT || true
unset AGENTSMESH_SESSION_ID AGENTSMESH_LESSONS_TELEMETRY AGENTSMESH_LESSONS_OUTCOME_LOG || true
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE || true
PATH="$folder:$PATH" HOME="$work/home" TMPDIR="$work/tmp" TEMP="$work/tmp" TMP="$work/tmp" GIT_EDITOR=true NO_COLOR=1
GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@localhost GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@localhost
export PATH HOME TMPDIR TEMP TMP GIT_EDITOR NO_COLOR GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
cd "$work/my project"
project=$(pwd -P)

same 'version' "$(oncebit --version)" "$version"

git init -q .
git symbolic-ref HEAD refs/heads/main
has 'init' "$(oncebit init --agent claude 2>&1)" 'Oncebit is ready for Claude Code.'
for file in .oncebit/lessons.json .oncebit/config.json .claude/settings.json .claude/skills/oncebit/SKILL.md CLAUDE.md; do
    [ -f "$file" ] || fail "init did not write $file"
done
has 'merge driver' "$(git config --local merge.oncebit.driver)" 'oncebit merge-driver %O %A %B %P'
if grep -rF "$folder" .oncebit .claude CLAUDE.md .git/config; then
    fail 'init wrote the folder of the program into the project, so an update would break it'
fi
git add . 2>/dev/null
git commit -q -m 'set up lessons'
oncebit init >/dev/null 2>&1
same 'a second init changes nothing' "$(git status --porcelain)" ''

rule='Normalize paths in command output to forward slashes'
oncebit add "$rule" --topic windows-paths --topic-summary 'Paths on all systems' --file 'src/cli/*.ts' >/dev/null 2>&1
same 'query' "$(oncebit query --file src/cli/print.ts)" "$rule"
same 'query for another file' "$(oncebit query -f docs/print.md 2>&1)" '(no matches)'

event() { # FILE
    printf '{"session_id":"smoke","cwd":"%s","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"%s"}}' \
        "$(json_path "$project")" "$(json_path "$project/$1")"
}
has 'hook' "$(event src/cli/print.ts | oncebit hook)" "] $rule"
same 'hook shows a rule once' "$(event src/cli/print.ts | oncebit hook)" ''
same 'hook for another file' "$(event docs/print.md | oncebit hook)" ''

answers=$(printf '%s\n' \
    '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"smoke","version":"1"}}}' \
    '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"lessons_query","arguments":{"file":"src/cli/print.ts"}}}' |
    oncebit mcp)
has 'MCP start' "$answers" "\"serverInfo\":{\"name\":\"oncebit-mcp\",\"version\":\"$version\"}"
has 'MCP query' "$answers" "$rule"

git add . 2>/dev/null
git commit -q -m 'first lesson'
for side in left right; do
    git checkout -q -b "$side" main
    oncebit add "Rule of the $side side" -t windows-paths -f "src/$side.ts" >/dev/null 2>&1
    git commit -q -a -m "$side"
done
git merge -q --no-edit left >/dev/null 2>&1 || fail 'the merge of two branches with new lessons has a conflict'
for side in left right; do
    same "$side side after the merge" "$(oncebit query --file "src/$side.ts")" "Rule of the $side side"
done
oncebit validate >/dev/null 2>&1 || fail 'the merged lessons are not valid'

# The forms of older versions stand in the hooks and notes of existing projects.
same 'an older form' "$(oncebit lessons query --cmd 'x' --file src/cli/print.ts --top 1)" "$rule"
oncebit index add --id total --file src/total.ts --symbol total --rule 'Round after the sum' --evidence smoke >/dev/null
has 'exact index' "$(oncebit index query --file src/total.ts --symbol total)" '"rule":"Round after the sum"'
echo "Smoke test passed: oncebit $version in $folder"
