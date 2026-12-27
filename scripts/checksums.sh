#!/bin/sh
# Writes DIR/SHA256SUMS with one line for each other file in DIR.
# Usage: sh scripts/checksums.sh DIR
set -eu
cd "$1"
LC_ALL=C
export LC_ALL

sum() {
    # Alpine has only the first program, macOS only the second one.
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi
}

rm -f SHA256SUMS SHA256SUMS.new
set -- *
for file in "$@"; do
    [ -f "$file" ] || continue
    # Git Bash puts a star before the name, so only the number is taken.
    line=$(sum "$file")
    printf '%s  %s\n' "$(printf '%s' "$line" | cut -c1-64)" "$file"
done >SHA256SUMS.new
mv SHA256SUMS.new SHA256SUMS
