#!/usr/bin/env bash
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
PY=$(command -v python || command -v python3)
mkdir "$T/game"
"$PY" scripts/compare_shaders.py --write "$T/game" > "$T/list" || touch "$T/failed"
{
  for f in shaders/*.slang; do
    perl -0777 -ne "$entries" "$f" | while read -r e s; do echo "$f $e $s"; done
  done
  tr -d '\r' < "$T/list" | sed "s|^|$T/game/|"
} | xargs -P "${JOBS:-10}" -L 1 bash -c 'one "$@"' _
lacks='
  use List::Util qw(sum0);
  BEGIN {
    %why = (
      55 => "it reads a storage image without stating its format (StorageImageReadWithoutFormat), which older "
        . "graphics cards cannot do. Declare the image as WTexture2D and read it with rw_load().",
    );
  }
  open(my $file, "<:raw", $_) or die "$_ cannot be read: $!\n";
  local $/;
  my @word = unpack("V*", <$file>);
  my ($name) = m{([^/]+)\.spv$};
  my (%size, %count, %kind, %moved, %cast, $shared, $chain);
  for (my $i = 5; $i < @word; $i += ($word[$i] >> 16) || 1) {
    my ($op, @w) = ($word[$i] & 0xffff, @word[$i + 1 .. $i + ($word[$i] >> 16) - 1]);
    $size{$w[0]} = 4 if $op == 20;
    $size{$w[0]} = $w[1] / 8 if $op == 21 || $op == 22;
    $size{$w[0]} = $size{$w[1]} * $w[2] if $op == 23 || $op == 24;
    $size{$w[0]} = $size{$w[1]} * $count{$w[2]} if $op == 28;
    $size{$w[0]} = sum0(map { $size{$_} // 0 } @w[1 .. $#w]) if $op == 30;
    $count{$w[1]} = $w[2] if $op == 43;
    $kind{$w[0]} = $w[2] if $op == 32 && $w[1] == 4;
    $shared += $size{$kind{$w[0]}} if $op == 59 && $w[2] == 4;
    $chain = 1 if ($op == 65 || $op == 66 || $op == 67 || $op == 70) && $cast{$w[2]};
    $moved{$w[1]} = 1 if $op == 67 || $op == 70;
    $cast{$w[1]} = 1 if $op == 124 && $moved{$w[2]};
  }
  if ($shared > 16384) {
    print "FAILED $name: it shares $shared bytes in a group (groupshared), Vulkan promises only 16384. "
      . "Make the arrays smaller.";
    $bad = 1;
  }
  if ($chain) {
    print "FAILED $name: it moves a pointer, casts it and reads a field at once, which kills the compiler of a "
      . "driver of Intel. Give the casted pointer a name of its own in Frame.";
    $bad = 1;
  }
  for (my $i = 5; $i < @word && ($word[$i] & 0xffff) == 17; $i += $word[$i] >> 16) {
    my $why = $why{$word[$i + 1]} or next;
    print "FAILED $name: $why";
    $bad = 1;
  }
  END { exit($bad ? 1 : 0) }'
find "$T" -name '*.spv' | sort | perl -lne "$lacks" || touch "$T/failed"
n=$(find "$T" -name '*.spv' | wc -l); echo "$n entry points ok"
[ ! -e "$T/failed" ] && [ "$n" -gt 0 ]
