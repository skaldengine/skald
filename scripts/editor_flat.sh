#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_flat.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/grove/steps.json")
folder=$2 out=$(mkdir -p "$3" "$(dirname "$2")" && realpath "$3")
shift 3
if [ ! -d "$folder" ]; then
  (cd "$(dirname "$folder")" && "$skald" new "$(basename "$folder")" --kind platformer2d > /dev/null)
  (cd "$folder" && "$skald" upgrade --objects > /dev/null)
fi
cd "$folder"
while [ $# -ge 2 ]; do
  rm -rf cache/editor/test
  bad=
  "$skald" edit --mute --script "$steps" --size "$1" --scale "$2" || bad=1
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  [ -z "$bad" ] || exit 1
  shift 2
done
