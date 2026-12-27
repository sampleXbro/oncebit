#!/bin/sh
# The steps of a release that are more than one command. The workflow release.yml calls them.
#   check [TAG]       prints the version. The changelog must have it, and with a TAG also its date
#   notes             prints the changelog entry of this version
#   assemble DIR      adds the installers, the Homebrew formula, the Scoop manifest and SHA256SUMS to the archives and bottles
#   publish TAG DIR   uploads all files to a draft, then publishes it. Needs gh with a token
#   npm DIR           publishes the npm packages in DIR, made by scripts/npm.mjs. Needs a login or trusted publishing
set -eu
cd "$(dirname "$0")/.."

fail() {
    echo "$1" >&2
    exit 1
}

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)

check() {
    [ -z "${1:-}" ] || [ "$1" = "v$version" ] || fail "The tag $1 does not fit version $version in Cargo.toml."
    date=$(awk -v entry="## [$version] - " 'index($0, entry) == 1 { print substr($0, length(entry) + 1); exit }' CHANGELOG.md)
    [ -n "$date" ] || fail "CHANGELOG.md has no entry for $version."
    case "${1:-}:$date" in
        :* | *:[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
        *) fail "The entry for $version in CHANGELOG.md needs a date instead of \"$date\"." ;;
    esac
    echo "$version"
}

notes() {
    awk -v entry="## [$version] - " '
        index($0, entry) == 1 { inside = 1; next }
        /^## / || /^\[[^]]*\]: / { inside = 0 }
        inside { print }' CHANGELOG.md
}

assemble() {
    cp install.sh install.ps1 "$1/"
    sh scripts/checksums.sh "$1"
    sh scripts/render.sh packaging/homebrew/oncebit.rb.tmpl "$1" >"$1/oncebit.rb"
    sh scripts/render.sh packaging/scoop/oncebit.json.tmpl "$1" >"$1/oncebit.json"
    sh scripts/checksums.sh "$1"
}

publish() {
    tag=$1
    set -- "$2"/*
    # A published release can never change. A draft is what a broken run left behind.
    draft=$(gh release view "$tag" --json isDraft --jq .isDraft 2>/dev/null) || draft=none
    case "$draft" in
        none) ;;
        true) gh release delete "$tag" --yes ;;
        *) fail "$tag is already published. Make a new version." ;;
    esac
    notes | gh release create "$tag" --draft --verify-tag --title "Oncebit $version" --notes-file - "$@"
    count=$(gh release view "$tag" --json assets --jq '.assets | length')
    [ "$count" = $# ] || fail "The draft of $tag has $count of $# files. It stays a draft."
    gh release edit "$tag" --draft=false --latest
}

publish_npm() {
    # `oncebit` comes last, because it names the others.
    set -- "$1"/oncebit-*-*-"$version".tgz "$1/oncebit-$version.tgz"
    [ $# = 7 ] || fail "$# of 7 packages are here. Nothing is published."
    for file in "$@"; do
        name=$(tar -xOzf "$file" package/package.json | sed -n 's/^  "name": "\(.*\)",$/\1/p')
        # A job that stopped half way is started again. A published version can never change.
        if [ "$(npm view "$name@$version" version 2>/dev/null)" = "$version" ]; then
            echo "$name $version is out already."
        else
            npm publish "$file" --access public
        fi
    done
}

command=${1:-}
case "$command" in
    check | notes | assemble | publish) shift; "$command" "$@" ;;
    npm) publish_npm "$2" ;;
    *) fail 'Usage: sh scripts/release.sh check|notes|assemble|publish|npm, see the head of this file.' ;;
esac
