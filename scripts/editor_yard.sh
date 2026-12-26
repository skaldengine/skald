#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_yard.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") yard=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/yard")
folder=$2 out=$(mkdir -p "$3" "$(dirname "$2")" && realpath "$3")
shift 3
if [ ! -d "$folder" ]; then
  (cd "$(dirname "$folder")" && "$skald" new "$(basename "$folder")" --kind empty > /dev/null)
  cd "$folder"
  while read -r name; do
    "$skald" model new "$name" --like "$name" --px 512 > /dev/null
  done < <(tr -d '\r' < "$yard/models.txt")
  cp -r "$yard/game/." .
  printf '[defaults]\n"graphics.preset" = "low"\n' > settings.toml
else
  cd "$folder"
fi
while [ $# -ge 2 ]; do
  rm -rf cache/editor/test
  bad=
  "$skald" edit --mute --scene yard --script "$yard/steps.json" --size "$1" --scale "$2" || bad=1
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  [ -z "$bad" ] || exit 1
  shift 2
done
