#!/usr/bin/env bash
# Prüft alle Shader-Einstiegspunkte parallel. Ausgabe und Exitcode 1 nur bei Fehlern.
# JOBS = gleichzeitige Übersetzungen, SKALD_SLANGC = eigener slangc
cd "$(dirname "$0")/.."
for SC in "$SKALD_SLANGC" tools/slang/bin/slangc.exe tools/slang/bin/slangc "$(command -v slangc)"; do
  [ -x "$SC" ] && break
done
[ -x "$SC" ] || {
  echo "slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)"
  exit 1
}
O="-target spirv -profile spirv_1_6 -matrix-layout-column-major -fvk-use-scalar-layout -fvk-use-entrypoint-name"
O="$O -default-image-format-unknown -warnings-disable 39001,41012,39029,30856,41017 -I shaders"
export SC O
T=$(mktemp -d); export T; trap 'rm -rf "$T"' EXIT
one() {
  local o; o="$T/$(basename "$1" .slang)_$2_$3"
  "$SC" "$1" -entry "$2" -stage "$3" $O -o "$o.spv" > "$o.txt" 2>&1 && return
  touch "$T/failed"; echo "FAILED $1 $2"; grep -E "error" -A6 "$o.txt" | head -"${LINES_MAX:-14}"
}
export -f one
entries='while (/\[shader\("(\w+)"\)\](?:\s*\[[^\]]*\])*\s*\w+\s+(\w+)\s*\(/g) { print "$2 $1\n" }'
for f in shaders/*.slang; do
  perl -0777 -ne "$entries" "$f" | while read -r e s; do echo "$f $e $s"; done
done | xargs -P "${JOBS:-10}" -L 1 bash -c 'one "$@"' _
n=$(find "$T" -name '*.spv' | wc -l); echo "$n entry points ok"
[ ! -e "$T/failed" ] && [ "$n" -gt 0 ]
