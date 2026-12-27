#!/bin/sh
# Offline local checks. The comparisons with AgentsMesh need a trusted, built copy of it:
#   ONCEBIT_AGENTSMESH_CLI  its dist/cli.js, for the side-by-side runs and the locks that both use
#   ONCEBIT_AGENTSMESH_API  its dist/lessons.js, together with ONCEBIT_GRAPH, a lessons.json
#   ONCEBIT_GRAPH           a lessons.json, also for the acceptance tests in tests/reference
set -eu
cd "$(dirname "$0")/.."

cargo test --locked --offline
cargo build --release --locked --offline
cargo doc --locked --offline --no-deps
cargo run --locked --offline --example embed
cargo run --locked --offline --example lessons
if [ -z "${ONCEBIT_BIN:-}" ]; then
    ONCEBIT_BIN="${CARGO_TARGET_DIR:-target}/release/oncebit"
fi
export ONCEBIT_BIN
sh scripts/smoke.sh "$ONCEBIT_BIN"
node --test tests/adapter.test.mjs tests/adapter-place.test.mjs
node --test "tests/release/*.test.mjs"
node --test "website/tests/*.test.mjs"
if command -v tsc >/dev/null 2>&1; then
    tsc --strict --noEmit --target es2022 --module nodenext adapters/agentsmesh/index.d.mts
else
    echo 'Skipped TypeScript declaration checks. tsc is unavailable.' >&2
fi
if [ -n "${ONCEBIT_AGENTSMESH_API:-}" ] && [ -n "${ONCEBIT_GRAPH:-}" ]; then
    node --test tests/agentsmesh.integration.mjs
else
    echo 'Skipped the comparison of the adapter with AgentsMesh. See VALIDATION.md for the two inputs.' >&2
fi
if [ -n "${ONCEBIT_AGENTSMESH_CLI:-}" ]; then
    cargo test --locked --offline --test sys_processes -- --ignored
    node tests/parity/run.mjs
else
    echo 'Skipped the lock tests and the side-by-side runs with AgentsMesh. Set ONCEBIT_AGENTSMESH_CLI to run them.' >&2
fi
if [ -n "${ONCEBIT_AGENTSMESH_CLI:-}" ] && [ -n "${ONCEBIT_GRAPH:-}" ]; then
    node --test tests/reference/edits.test.mjs
    node --test tests/reference/recall.test.mjs
else
    echo 'Skipped the acceptance tests on a real graph. Set ONCEBIT_AGENTSMESH_CLI and ONCEBIT_GRAPH to run them.' >&2
fi
