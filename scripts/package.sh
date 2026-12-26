#!/bin/sh
# Rebuilds the packaged program for this machine and the checksums of every file.
set -eu
cd "$(dirname "$0")/.."

case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=macos-arm64 ;;
    *)
        echo "The package holds no program for $(uname -s) $(uname -m)." >&2
        exit 1
        ;;
esac

# The program must not hold the path of the folder it was built in.
RUSTFLAGS="--remap-path-prefix=$(pwd -P)=. ${RUSTFLAGS:-}" cargo build --release --locked --offline
mkdir -p "bin/$platform"
cp "${CARGO_TARGET_DIR:-target}/release/oncebit" "bin/$platform/oncebit"

find . \( -name .git -o -name target -o -name node_modules -o -name .idea -o -path ./.oncebit/cache \) -prune -o \
    -type f ! -name SHA256SUMS ! -name .DS_Store -print | LC_ALL=C sort | while IFS= read -r file; do
    shasum -a 256 "$file"
done >SHA256SUMS
shasum -a 256 --quiet -c SHA256SUMS
echo "Packaged bin/$platform/oncebit and $(wc -l <SHA256SUMS | tr -d ' ') checksums."
