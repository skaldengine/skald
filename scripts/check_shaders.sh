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
lacks='
  BEGIN {
    %why = (
      55 => "it reads a storage image without stating its format (StorageImageReadWithoutFormat), which older "
        . "graphics cards cannot do. Declare the image as WTexture2D and read it with rw_load().",
      9 => "it computes with 16 bit floats (Float16), which a GTX 1060 cannot do. Use float.",
    );
  }
  open(my $file, "<:raw", $_) or die "$_ cannot be read: $!\n";
  local $/;
  my @word = unpack("V*", <$file>);
  for (my $i = 5; $i < @word && ($word[$i] & 0xffff) == 17; $i += $word[$i] >> 16) {
    my $why = $why{$word[$i + 1]} or next;
    my ($name) = m{([^/]+)\.spv$};
    print "FAILED $name: $why";
    $bad = 1;
  }
  END { exit($bad ? 1 : 0) }'
find "$T" -name '*.spv' | sort | perl -lne "$lacks" || touch "$T/failed"
n=$(find "$T" -name '*.spv' | wc -l); echo "$n entry points ok"
[ ! -e "$T/failed" ] && [ "$n" -gt 0 ]
