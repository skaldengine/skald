#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_old.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/old")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
bad=
n=0
while [ $# -ge 2 ]; do
  n=$((n + 1))
  for game in load late; do
    here=$game$n
    "$skald" new "$here" --kind platformer2d > /dev/null
    sed -i '/^\[packages\]/,$d' "$here/game.toml"
    [ ! -e "$here/packages.lock" ] || mv "$here/packages.lock" "$here.lock"
    [ ! -e "$here/packages" ] || mv "$here/packages" "$here.packages"
    sed -i 's|"@platformer"|"skald/platformer"|; s|"dust"|"staub"|; s|"sparks"|"funke"|' "$here/scripts/start.luau"
  done
  mv "late$n/scripts/start.luau" "late$n/scripts/level.luau"
  printf 'go(function()\n    wait(0.5)\n    require("level")\nend)\n' > "late$n/scripts/start.luau"
  for game in load late; do
    here=$game$n
    (cd "$here" && "$skald" edit --mute --script "$steps/$game.json" --size "$1" --scale "$2") || bad="$bad $game"
    for picture in "$here"/cache/editor/test/*.png; do
      [ -e "$picture" ] && mv "$picture" "$out/${game}_$(basename "$picture" .png)_$1_$2.png"
    done
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
