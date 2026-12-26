#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_screens.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
crates=$(realpath "$(dirname "$0")/../crates")
skald=$(realpath "$1") folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
steps=$crates/skald-cli/tests/editor/screens/all.json
shift 3
cd "$folder"
bad=
while [ $# -ge 2 ]; do
  n=1
  while [ -e "screens$n" ]; do n=$((n + 1)); done
  game=screens$n
  "$skald" new "$game" --kind thirdperson > /dev/null
  mkdir -p "$game/screens"
  cp "$crates"/skald-screen/tests/screens/*.toml "$game/screens/"
  (cd "$game" && "$skald" edit --mute --script "$steps" --size "$1" --scale "$2") || bad="$bad $1"
  for picture in "$game"/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
