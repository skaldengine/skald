#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_finished.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") here=$(realpath "$(dirname "$0")")
folder=$(mkdir -p "$2" && realpath "$2") out=$(mkdir -p "$3" && realpath "$3") size=$4
native() { cygpath -m "$1" 2> /dev/null || echo "$1"; }
name=jumper-2d-windows-$(git -C "$here" rev-parse --short=9 HEAD).zip
cd "$folder"
"$skald" new jumper --kind platformer2d
cd jumper
SKALD_PLAIN=1 "$skald" shot -o "$(native "$out")/jumper.png" --size "$size"
CARGO_INCREMENTAL=0 "$skald" build
"$skald" pack check dist/Jumper
python "$(native "$here")/pack_game.py" dist/Jumper "$(native "$out")/$name" "$(native "$folder")/unpacked"
game=$(native "$folder")/unpacked/Jumper
here=$(native "$here")
python "$here/hidden.py" python -u "$here/lost.py" game "$game/Jumper.exe" "$game"
