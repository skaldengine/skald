#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_small.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/small/small.json")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3") size=$4 scale=$5
cd "$folder"
export SKALD_AS=uhd
bad=
for game in solid:thirdperson flat:platformer2d; do
  name=${game%:*}
  [ -d "$name" ] || "$skald" new "$name" --kind "${game#*:}" > /dev/null
  rm -rf "$name/cache/editor/test"
  (cd "$name" && "$skald" edit --mute --script "$steps" --size "$size" --scale "$scale") || bad="$bad $name"
  for picture in "$name"/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/${name}_$(basename "$picture")"
  done
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
