#!/bin/bash
# Prüft alle Shader-Einstiegspunkte parallel. Ausgabe nur bei Fehlern.
cd "$(dirname "$0")/.."; SC=${SKALD_SLANGC:-tools/slang/bin/slangc}
[ -n "$SKALD_SLANGC" ] || [ -x $SC ] || { [ -x $SC.exe ] && SC=$SC.exe; } || SC=slangc
O="-target spirv -profile spirv_1_6 -matrix-layout-column-major -fvk-use-scalar-layout -fvk-use-entrypoint-name -default-image-format-unknown -warnings-disable 39001,41012,39029,30856,41017 -I shaders"
T=$(mktemp -d)
for f in shaders/*.slang; do
  perl -0777 -ne 'while(/\[shader\("(\w+)"\)\](?:\s*\[[^\]]*\])*\s*\w+\s+(\w+)\s*\(/g){print "$2 $1\n"}' $f | while read e s; do echo "$f $e $s"; done
done | xargs -P 10 -L 1 bash -c '"'$SC'" $0 -entry $1 -stage $2 '"$O"' -o "'"$T"'/$1_$2.spv" > "'"$T"'/$1_$2.txt" 2>&1 || echo "FEHLER $0 $1"; grep -E "error" -A6 "'"$T"'/$1_$2.txt" | head -${LINES_MAX:-14}'
echo "$(ls $T/*.spv | wc -l) Einstiegspunkte ok"; rm -rf "$T"
