#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_create.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") from=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/create")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
n=1
while [ -e "crystal$n" ]; do n=$((n + 1)); done
"$skald" new "crystal$n" --kind puzzle > /dev/null
cp "$from/levels.toml" "crystal$n/"
(cd "crystal$n" && "$skald" shot --size 1366x768 --at 6 -o "$out/crystal.png")
bad=
while [ $# -ge 2 ]; do
  n=1
  while [ -e "place$n" ]; do n=$((n + 1)); done
  "$skald" new "place$n" --kind empty > /dev/null
  cp -r "$from/game/." "place$n"
  printf '[defaults]\n"graphics.preset" = "low"\n' > "place$n/settings.toml"
  (cd "place$n" && "$skald" edit --mute --scene place --script "$from/steps.json" --size "$1" --scale "$2") || bad=1
  for picture in "place$n"/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ]
