#!/bin/sh
# Builds and tests in an Alpine container, then tries the installer and the ready program with BusyBox.
# Usage, from the root of the repository with a dist/ folder for Linux:
#   docker run --rm --volume "$PWD:/work" --workdir /work alpine:3.25 sh scripts/alpine.sh
set -eu
apk add --no-cache cargo curl git nodejs
export CARGO_TARGET_DIR=/tmp/target
cargo test --locked --no-fail-fast
cargo build --release --locked
sh scripts/smoke.sh /tmp/target/release/oncebit
ONCEBIT_BIN=/tmp/target/release/oncebit node --test tests/adapter.test.mjs
ONCEBIT_DIST=dist node --test "tests/release/*.test.mjs"
mkdir /tmp/ready
tar -xzf dist/oncebit-*-linux-musl.tar.gz -C /tmp/ready
sh scripts/smoke.sh /tmp/ready/oncebit-*/oncebit
