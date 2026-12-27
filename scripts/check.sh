#!/bin/sh
# Offline local checks.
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
case "$(uname -s)" in
    Darwin | Linux) node tests/parity/run.mjs "$ONCEBIT_BIN" ;;
    *) echo "Skipped the scenarios. They need a Unix shell." >&2 ;;
esac
node --test "tests/release/*.test.mjs"
node --test "website/tests/*.test.mjs"
if command -v tsc >/dev/null 2>&1; then
    tsc --strict --noEmit --target es2022 --module nodenext adapters/node/index.d.mts
else
    echo 'Skipped TypeScript declaration checks. tsc is unavailable.' >&2
fi
