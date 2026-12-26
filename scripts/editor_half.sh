#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_half.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/half/steps.json")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
n=0
while [ $# -ge 2 ]; do
  n=$((n + 1))
  "$skald" new "half$n" --kind empty > /dev/null
  cd "half$n"
  mkdir -p scripts/parts
  printf 'local Drum = {}\nfunction Drum.new() return {} end\nreturn Drum\n' > scripts/parts/drum.luau
  sed -i '/^format/d' game.toml
  sed -i 's/^\[\[object\]\]/[[entity]]/; s/^spin = \(.*\)/parts.spin = \1\nparts.drum = {}/' scenes/start.toml
  "$skald" upgrade --objects
  kept=$(echo cache/upgrade/*/)
  mkdir .upgrade
  mv "${kept}upgrade.json" .upgrade/journal.json
  cp -r "$kept" .upgrade/old
  rm scripts/components/drum.luau
  cp -r "${kept}scripts" "${kept}game.toml" .
  bad=
  "$skald" edit --mute --script "$steps" --size "$1" --scale "$2" || bad=1
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  [ -z "$bad" ] || exit 1
  cd ..
  shift 2
done
