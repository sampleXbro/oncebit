#!/bin/sh
# Installs oncebit for your account from its GitHub release:
#   curl -fsSL https://github.com/sampleXbro/oncebit/releases/latest/download/install.sh | sh
# It needs no sudo and changes no file of your shell. Optional settings:
#   ONCEBIT_VERSION      a version such as 0.5.0 instead of the newest one
#   ONCEBIT_INSTALL_DIR  a folder instead of ~/.local/bin
#   ONCEBIT_BASE_URL     another place with the files of the releases, for a mirror or a test
set -eu

repository='https://github.com/sampleXbro/oncebit'

fail() {
    echo "oncebit: $1" >&2
    exit 1
}

has() {
    command -v "$1" >/dev/null 2>&1
}

find_target() {
    system=$(uname -s)
    cpu=$(uname -m)
    # Under Rosetta an Apple chip calls itself x86_64.
    if [ "$system-$cpu" = Darwin-x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" = 1 ]; then
        cpu=arm64
    fi
    case "$system-$cpu" in
        Darwin-arm64) target=aarch64-apple-darwin ;;
        Darwin-x86_64) target=x86_64-apple-darwin ;;
        Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl ;;
        Linux-x86_64 | Linux-amd64) target=x86_64-unknown-linux-musl ;;
        MINGW* | MSYS* | CYGWIN*) fail "On Windows use install.ps1, see $repository#install" ;;
        *) fail "There is no ready program for $system on $cpu. With Rust you can build one:
  cargo install --locked --git $repository" ;;
    esac
}

download() { # URL FILE
    if has curl; then
        curl --proto "$protocol" --tlsv1.2 --retry 3 -fsSL -o "$2" "$1" || fail "Cannot download $1"
    elif has wget; then
        wget -q -O "$2" "$1" || fail "Cannot download $1"
    else
        fail 'Please install curl or wget first.'
    fi
}

sum() {
    if has sha256sum; then sha256sum "$1"; elif has shasum; then shasum -a 256 "$1"; else openssl dgst -sha256 -r "$1"; fi
}

# The line for the shell of this account. Nothing is written, because profiles belong to their owner.
explain_path() {
    case "$folder" in "${HOME:-/nowhere}"/*) shown="\$HOME${folder#"$HOME"}" ;; *) shown=$folder ;; esac
    echo "Add its folder to your PATH, then open a new terminal:"
    line="export PATH=\"$shown:\$PATH\""
    case "${SHELL:-}" in
        */zsh) echo "  echo '$line' >> ~/.zshrc" ;;
        */bash) if [ "$(uname -s)" = Darwin ]; then rc=.bash_profile; else rc=.bashrc; fi; echo "  echo '$line' >> ~/$rc" ;;
        */fish) echo "  fish_add_path \"$shown\"" ;;
        *) echo "  $line" ;;
    esac
}

main() {
    base=${ONCEBIT_BASE_URL:-$repository/releases}
    case "$base" in
        https://*) protocol='=https' ;;
        file://* | http://127.0.0.1:*) protocol='=file,http' ;;
        *) fail 'ONCEBIT_BASE_URL must start with https://' ;;
    esac
    version=${ONCEBIT_VERSION:-}
    version=${version#v}
    case "$version" in *[!0-9A-Za-z.+-]* | -* | .*) fail "ONCEBIT_VERSION is not a version: $version" ;; esac
    folder=${ONCEBIT_INSTALL_DIR:-${HOME:+$HOME/.local/bin}}
    [ -n "$folder" ] || fail 'There is no home folder. Set ONCEBIT_INSTALL_DIR.'
    case "$folder" in /*) ;; *) folder=$PWD/$folder ;; esac
    case "$folder" in ?*/) folder=${folder%/} ;; esac
    program=$folder/oncebit
    [ ! -d "$program" ] || fail "$program is a folder."
    find_target

    work=$(mktemp -d)
    new=$folder/.oncebit-new-$$
    trap 'rm -rf "$work"; rm -f "$new"' EXIT
    trap 'exit 1' HUP INT TERM

    # The list of checksums also tells the version of the newest release.
    if [ -n "$version" ]; then list=$base/download/v$version; else list=$base/latest/download; fi
    download "$list/SHA256SUMS" "$work/SHA256SUMS"
    found=$(awk -v end="-$target.tar.gz" '
        index($2, "oncebit-") == 1 && substr($2, length($2) - length(end) + 1) == end {
            print $1, substr($2, 9, length($2) - 8 - length(end)); exit
        }' "$work/SHA256SUMS")
    [ -n "$found" ] || fail "This release has no program for $target."
    wanted=${found%% *}
    version=${found#* }
    name=oncebit-$version-$target

    echo "Downloading oncebit $version for $target"
    download "$base/download/v$version/$name.tar.gz" "$work/archive.tar.gz"
    actual=$(sum "$work/archive.tar.gz") || fail 'Please install sha256sum, shasum or openssl first.'
    [ "${actual%% *}" = "$wanted" ] || fail "The checksum of $name.tar.gz is wrong. Nothing was installed.
  wanted: $wanted
  got:    ${actual%% *}"
    tar -xzf "$work/archive.tar.gz" -C "$work" 2>/dev/null || fail "Cannot unpack $name.tar.gz."

    # First a copy beside the old program, then one rename: there is never half a program.
    mkdir -p "$folder"
    cp "$work/$name/oncebit" "$new"
    chmod 755 "$new"
    says=$("$new" --version) || fail "The program does not start on this computer. Nothing was changed."
    [ "$says" = "$version" ] || fail "The program says it is version $says, not $version. Nothing was changed."
    mv -f "$new" "$program"

    echo "Installed $program"
    case ":$PATH:" in
        *":$folder:"*)
            first=$(command -v oncebit || true)
            [ "$first" = "$program" ] || echo "Another program comes first on your PATH: $first"
            ;;
        *) explain_path ;;
    esac
    echo 'Start in the top folder of a project: oncebit init'
}

main
