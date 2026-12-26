#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_playing.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/playing")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
[ -d solid ] || "$skald" new solid --kind thirdperson > /dev/null
[ -d flat ] || "$skald" new flat --kind platformer2d > /dev/null
bad=
while [ $# -ge 2 ]; do
  for game in solid flat; do
    rm -rf "$game/cache/editor/test"
    (cd "$game" && "$skald" edit --mute --script "$steps/$game.json" --size "$1" --scale "$2") || bad="$bad $game"
    for picture in "$game"/cache/editor/test/*.png; do
      [ -e "$picture" ] && mv "$picture" "$out/${game}_$(basename "$picture" .png)_$1_$2.png"
    done
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
