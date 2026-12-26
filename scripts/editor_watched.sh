#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_watched.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/plain")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3") size=$4 scale=$5
cd "$folder"
[ -d flat ] || "$skald" new flat --kind platformer2d > /dev/null
cd flat
here=$(pwd -W 2> /dev/null || pwd)
bad=
only_settings() {
  grep -q '^Error: [0-9]* messages from the Vulkan validation layer' "$1" &&
    ! grep '\[vulkan ' "$1" | grep -qv 'validation is adjusting settings'
}
one() {
  local name=$1 script=$2
  shift 2
  rm -rf cache/editor/test
  "$skald" "$@" edit --mute --script "$steps/$script.json" --size "$size" --scale "$scale" > "$name.txt" 2>&1 ||
    only_settings "$name.txt" || bad="$bad $name"
  sed "s/^/$name: /" "$name.txt"
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/${name}_$(basename "$picture")"
  done
}
settings() {
  printf 'khronos_validation.validate_sync = %s\nkhronos_validation.gpuav_enable = %s\n' "$1" "$2" > layer.txt
  export VK_LAYER_SETTINGS_PATH="$here/layer.txt" VK_KHRONOS_VALIDATION_VALIDATE_SYNC="$3"
}
export SKALD_AS=uhd
for way in 1 0; do
  export SKALD_PLAIN=$way
  settings true false 1
  one "order$way" minute --validate
  settings false true 0
  one "card$way" minute --validate
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
