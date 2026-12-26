#!/bin/sh
# Writes the golden files again from an AgentsMesh checkout with installed packages.
# Usage: sh scripts/golden.sh AGENTSMESH [AREA]...
# Without an area it writes all of them, and the two files that the MCP server is built from.
set -eu
host=$(cd "$1" && pwd); shift
here=$(cd "$(dirname "$0")/.." && pwd)
export="$here/tests/golden/export"
cd "$host"
if [ $# -eq 0 ]; then
    node_modules/.bin/tsx "$export/mcp-schemas.mts" "$here/src/mcp"
    set -- $(cd "$export" && ls *.mts *.mjs | sed 's/\.m[tj]s$//' | grep -vx -e host -e mcp-parts -e mcp-schemas)
fi
for area in "$@"; do
    exporter=$(ls "$export/$area".m[tj]s)
    node_modules/.bin/tsx "$exporter" "$here/tests/golden/$area.json"
    echo "$area: $(wc -c <"$here/tests/golden/$area.json" | tr -d ' ') bytes"
done
