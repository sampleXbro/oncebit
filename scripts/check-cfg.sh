#!/bin/sh
# Compiles the program and all tests as on a system that is not Unix. Few contributors have a Windows toolchain, and one
# test file that does not compile there stops all of them. Then it runs the tests that need only the rules of Windows for
# paths, and no Windows files.
set -eu
cd "$(dirname "$0")/.."
copy=$(mktemp -d)
trap 'rm -rf "$copy"' EXIT
cp -R Cargo.toml Cargo.lock src tests examples "$copy"
cd "$copy"
# `any()` is never true and `all()` always is. What only Unix has gets a name that nothing has.
find src tests examples -name '*.rs' | while read -r file; do
    sed -E -e 's/cfg(!?)\((not\(unix\)|windows)\)/cfg\1(all())/' -e 's/cfg(!?)\((not\(windows\)|unix)\)/cfg\1(any())/' \
        -e 's/os::(unix|fd)/os::only_unix/' "$file" >"$file.new"
    mv "$file.new" "$file"
done
export CARGO_TARGET_DIR="$copy/target" RUSTFLAGS='-D warnings'
cargo test --locked --offline --no-run
cargo test --locked --offline --test graph --test command
echo 'The code compiles without Unix, and paths follow the rules of Windows.'
