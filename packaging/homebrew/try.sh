#!/bin/sh
# Makes the Homebrew bottle for this computer and tries the formula like a user: install, test, update, remove.
# Usage: sh packaging/homebrew/try.sh DIR [--check]
# DIR is a folder made by scripts/package.sh for this computer. The bottle goes there too.
# --check also runs the style and audit commands of Homebrew, which download Ruby gems.
# It works in its own tap, oncebit/try, and stops when oncebit is already installed with Homebrew.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
dir=$(cd "$1" && pwd -P)
check=${2:-}
HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ASK=1 HOMEBREW_NO_INSTALL_CLEANUP=1 HOMEBREW_NO_ANALYTICS=1
export HOMEBREW_NO_AUTO_UPDATE HOMEBREW_NO_ASK HOMEBREW_NO_INSTALL_CLEANUP HOMEBREW_NO_ANALYTICS

name=oncebit/try/oncebit
tap=$(brew --repository)/Library/Taps/oncebit/homebrew-try
program=$(brew --prefix)/bin/oncebit
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)

fail() {
    echo "Homebrew test failed: $1" >&2
    exit 1
}

[ ! -e "$program" ] || fail "$program is already there"
work=$(mktemp -d)
clean() {
    brew uninstall --force "$name" >/dev/null 2>&1 || true
    # Homebrew trusts a formula that was named with its tap, and remembers that.
    brew untrust --formula "$name" >/dev/null 2>&1 || true
    rm -rf "$tap" "$work"
    rmdir "$(dirname "$tap")" 2>/dev/null || true
}
trap clean EXIT
mkdir -p "$tap/Formula"

render() { # DIR [VERSION]
    ONCEBIT_TEST_VERSION=${2:-$version} sh "$here/scripts/render.sh" "$here/packaging/homebrew/oncebit.rb.tmpl" "$1" "file://$1" \
        >"$tap/Formula/oncebit.rb"
}

echo '== Install the archive and make a bottle of it'
rm -f "$dir"/*.bottle.tar.gz
sh "$here/scripts/checksums.sh" "$dir"
render "$dir"
brew install --build-bottle "$name"
(cd "$work" && brew bottle --json --no-rebuild --root-url="file://$dir" "$name")
grep -q '"cellar": *"any_skip_relocation"' "$work"/*.bottle.json || fail 'the bottle is not free of paths'
# Homebrew names the bottle after this macOS and uses it on newer ones. Nothing was compiled here, and the program runs
# on macOS 11, the oldest one that Homebrew allows. So the bottle gets that name.
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) tag=arm64_big_sur ;;
    Darwin-*) tag=big_sur ;;
    *-x86_64) tag=x86_64_linux ;;
    *) tag=arm64_linux ;;
esac
mv "$work"/*.bottle.tar.gz "$dir/oncebit-$version.$tag.bottle.tar.gz"
brew uninstall "$name"

echo '== Install the bottle'
sh "$here/scripts/checksums.sh" "$dir"
render "$dir"
brew install "$name" | tee "$work/log"
grep -q 'Pouring oncebit' "$work/log" || fail 'the bottle was not used'
brew test "$name"
sh "$here/scripts/smoke.sh" "$program" "$version"
if [ "$check" = --check ]; then
    brew style "$name"
    brew audit --strict --formula "$name"
fi

echo '== Update to the next version, with hooks and the merge driver of the old one'
project=$work/project
mkdir "$project" "$work/next"
PATH=$(brew --prefix)/bin:$PATH
(cd "$project" && git init -q && oncebit init --agent claude && oncebit add 'Old rule' --topic old \
    --topic-summary Old --file 'src/*.ts') >/dev/null 2>&1
if grep -rF "$(brew --cellar)" "$project"; then fail 'init wrote a path of this version'; fi
next=$version.1
for file in "$dir/oncebit-$version-"*.tar.gz; do
    cp "$file" "$work/next/$(basename "$file" | sed "s/oncebit-$version/oncebit-$next/")"
done
sh "$here/scripts/checksums.sh" "$work/next"
render "$work/next" "$next"
brew upgrade "$name"
brew cleanup oncebit
[ "$(brew list --versions oncebit)" = "oncebit $next" ] || fail 'the update left another version'
sh "$here/scripts/smoke.sh" "$program" "$version"
answer=$(cd "$project" && echo '{"session_id":"try","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/a.ts"}}' |
    oncebit hook)
case "$answer" in *'Old rule'*) ;; *) fail 'the hook of the old project is silent after the update' ;; esac

echo '== Remove'
brew uninstall "$name"
[ ! -e "$program" ] || fail 'the program is still there'
echo "Homebrew test passed. $(cd "$dir" && ls ./*.bottle.tar.gz)"
