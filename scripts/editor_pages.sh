#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_pages.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
scripts=$(realpath "$(dirname "$0")") crates=$(realpath "$(dirname "$0")/../crates")
skald=$(realpath "$1") folder=$(mkdir -p "$2" && realpath "$2") out=$(mkdir -p "$3" && realpath "$3")
shift 3
bad=
for part in together halt yard flat; do
  bash "$scripts/editor_$part.sh" "$skald" "$folder/$part" "$out" "$@" || bad="$bad $part"
done
cd "$folder"
[ -d ruin ] || "$skald" new ruin --kind thirdperson > /dev/null
mkdir -p ruin/screens
cp "$crates"/skald-screen/tests/screens/{pause,stall}.toml ruin/screens/
cd ruin
while [ $# -ge 2 ]; do
  rm -rf cache/editor/test
  for part in scene menu; do
    "$skald" edit --mute --script "$crates/skald-cli/tests/editor/pages/$part.json" --size "$1" --scale "$2" ||
      bad="$bad $part"
  done
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
