#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_ladder.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") here=$(realpath "$(dirname "$0")")
folder=$(mkdir -p "$2" && realpath "$2") out=$(mkdir -p "$3" && realpath "$3") size=$4
native() { cygpath -m "$1" 2> /dev/null || echo "$1"; }
cd "$folder"
"$skald" new jumper --kind platformer2d
cd jumper
SKALD_AS=uhd SKALD_PLAIN=2 "$skald" shot -o "$(native "$out")/next_way.png" --size "$size"
cd ..
here=$(native "$here")
python "$here/hidden.py" python -u "$here/lost.py" editor "$(native "$skald")" "$(native "$folder")/jumper"
