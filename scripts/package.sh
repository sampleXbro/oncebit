#!/bin/sh
# Builds the program for one system and packs it into dist/, for the release workflow and for people.
# Usage: sh scripts/package.sh [TARGET]
# TARGET is a Rust target such as x86_64-unknown-linux-musl. Without it the program is for this computer.
# Writes oncebit-VERSION-TARGET.tar.gz, a .zip for Windows, and SHA256SUMS. On Windows run it in Git Bash.
set -eu
cd "$(dirname "$0")/.."
LC_ALL=C TZ=UTC0
export LC_ALL TZ

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
target=${1:-$(rustc -vV | sed -n 's/^host: //p')}
name="oncebit-$version-$target"

if command -v cygpath >/dev/null 2>&1; then here=$(cygpath -w "$PWD"); else here=$(pwd -P); fi
# The program must not tell where it was built. This variable allows spaces in the path: \037 ends each flag.
flags=$(printf -- '--remap-path-prefix=%s=.' "$here")
case "$target" in
    # It must start on a computer without the C library that it was built with.
    *-musl | *-msvc) flags=$(printf '%s\037-Ctarget-feature=+crt-static' "$flags") ;;
esac
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --release --locked --offline --target "$target"

case "$target" in *-windows-*) exe=.exe ;; *) exe= ;; esac
program="${CARGO_TARGET_DIR:-target}/$target/release/oncebit$exe"
if grep -aqF "$here" "$program"; then
    echo "The program holds the path of this folder: $here" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p dist "$work/$name/adapters/agentsmesh" "$work/$name/docs" "$work/$name/examples"
cp "$program" README.md CHANGELOG.md LICENSE NOTICE "$work/$name/"
cp adapters/agentsmesh/*.m?s "$work/$name/adapters/agentsmesh/"
cp docs/lessons.md docs/commands.md docs/exact-index.md docs/contracts.md "$work/$name/docs/"
cp examples/agentsmesh.mjs examples/agentsmesh-links.json examples/checkout.oncebit "$work/$name/examples/"

# The same commit in the same folder gives the same archive: sorted names, one time, no owner.
stamp=$(git log -1 --format=%cd --date=format-local:%Y%m%d%H%M.%S 2>/dev/null) || stamp=202601010000
dist=$PWD/dist
cd "$work"
find "$name" -type f -exec chmod 644 {} +
chmod 755 "$name/oncebit$exe"
find "$name" -exec touch -t "$stamp" {} +
find "$name" -type f | sort >files

# macOS would add its own attributes as extra files.
COPYFILE_DISABLE=1
export COPYFILE_DISABLE
case "$(tar --version 2>&1)" in
    *bsdtar*) flags='--uid 0 --gid 0 --uname root --gname root --format ustar' ;;
    *GNU*) flags='--owner=root:0 --group=root:0 --format=ustar' ;;
    *) flags= ;;
esac
# shellcheck disable=SC2086
tar $flags -cf "$name.tar" -T files
if [ -n "$exe" ]; then
    file="$name.zip"
    # Git Bash has GNU tar, which cannot write a zip file. The tar of Windows can. It reads the first archive instead of
    # the files, because a zip file would also keep the time of the last access.
    zip=tar
    if command -v cygpath >/dev/null 2>&1; then zip="$(cygpath -u "$SYSTEMROOT")/System32/tar.exe"; fi
    "$zip" --format zip -cf "$file" "@$name.tar"
else
    file="$name.tar.gz"
    gzip -n -9 "$name.tar"
fi
mv "$file" "$dist/$file"
cd "$dist/.."
sh scripts/checksums.sh dist
echo "Packed dist/$file"
