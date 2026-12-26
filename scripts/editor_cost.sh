#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_cost.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/cost/steps.json")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
for kind in thirdperson survival; do
  [ -d "$kind" ] || "$skald" new "$kind" --kind "$kind" > /dev/null
done
bad=
while [ $# -ge 2 ]; do
  for kind in thirdperson survival; do
    for round in 1 2 3; do
      echo "== $kind $1, round $round"
      (cd "$kind" && "$skald" edit --mute --script "$steps" --size "$1" --scale "$2") || bad="$bad $kind"
    done
    for picture in "$kind"/cache/editor/test/*.png; do
      [ -e "$picture" ] && mv "$picture" "$out/${kind}_$(basename "$picture" .png)_$1_$2.png"
    done
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
