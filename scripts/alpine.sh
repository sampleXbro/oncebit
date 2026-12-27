#!/bin/sh
# Builds and tests in an Alpine container, then tries the installer and the ready program with BusyBox.
# Usage, from the root of the repository with a dist/ folder for Linux:
#   docker run --rm --volume "$PWD:/work" --workdir /work alpine:3.25 sh scripts/alpine.sh
set -eu
apk add --no-cache cargo curl git nodejs npm
export CARGO_TARGET_DIR=/tmp/target
export ONCEBIT_BIN=/tmp/target/release/oncebit ONCEBIT_DIST=dist

# One run shows every problem, because a container starts slowly.
failed=
step() {
    "$@" || failed="$failed
  $*"
}
step cargo test --locked --no-fail-fast
cargo build --release --locked
step sh scripts/smoke.sh "$ONCEBIT_BIN"
step node --test tests/adapter.test.mjs tests/library.test.mjs
step node --test "tests/release/*.test.mjs"
mkdir /tmp/ready
tar -xzf dist/oncebit-*-linux-musl.tar.gz -C /tmp/ready
step sh scripts/smoke.sh /tmp/ready/oncebit-*/oncebit
[ -z "$failed" ] || { echo "Failed:$failed" >&2; exit 1; }
