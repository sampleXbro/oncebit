#!/bin/sh
# Fills a template with the version, the addresses and the checksums from DIR/SHA256SUMS.
# Usage: sh scripts/render.sh TEMPLATE DIR [ADDRESS] >FILE
# ADDRESS is another place with the archives, for a test on one computer. DIR may then lack files of other systems:
# a bottle that is not there is left out, and another checksum becomes zeros.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)

setting() {
    sed -n "s/^$1 = \"\(.*\)\"\$/\1/p" "$here/Cargo.toml" | head -n 1
}

version=${ONCEBIT_TEST_VERSION:-$(setting version)}
repository=$(setting repository)
awk -v version="$version" -v repository="$repository" -v address="${3:-}" '
    BEGIN { release = address != "" ? address : repository "/releases/download/v" version }
    FNR == NR { sum[$2] = $1; next }
    {
        gsub(/[{][{]VERSION[}][}]/, version)
        gsub(/[{][{]REPOSITORY[}][}]/, repository)
        gsub(/[{][{]RELEASE[}][}]/, release)
        if (match($0, /[{][{]SHA256 [^}]*[}][}]/)) {
            file = "oncebit-" version substr($0, RSTART + 9, RLENGTH - 11)
            if (!(file in sum) && address == "") {
                print file " is missing in SHA256SUMS" >"/dev/stderr"
                exit 1
            }
            if (!(file in sum) && file ~ /[.]bottle[.]/) next
            hash = file in sum ? sum[file] : sprintf("%064d", 0)
            $0 = substr($0, 1, RSTART - 1) hash substr($0, RSTART + RLENGTH)
            # A line without its neighbors must not keep the spaces that put them in line: `brew style` refuses it.
            if (address != "") sub(/: +"/, ": \"")
        }
        print
    }' "$2/SHA256SUMS" "$1"
