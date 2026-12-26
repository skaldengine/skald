#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_plain.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/plain")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3") size=$4 scale=$5
cd "$folder"
[ -d flat ] || "$skald" new flat --kind platformer2d > /dev/null
cd flat
bad=
one() {
  local name=$1 script=$2
  shift 2
  rm -rf cache/editor/test
  "$skald" "$@" edit --mute --script "$steps/$script.json" --size "$size" --scale "$scale" > "$name.txt" 2>&1 ||
    bad="$bad $name"
  sed "s/^/$name: /" "$name.txt"
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/${name}_$(basename "$picture")"
  done
}
export SKALD_AS=uhd
for way in 0 1 2 3; do
  export SKALD_PLAIN=$way
  one "way$way" short
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
