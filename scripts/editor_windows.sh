#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_windows.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/windows")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
: > nobody.gitconfig
export GIT_CONFIG_GLOBAL="$PWD/nobody.gitconfig" GIT_CONFIG_NOSYSTEM=1
bad=
while [ $# -ge 2 ]; do
  n=1
  while [ -e "trial$n" ]; do n=$((n + 1)); done
  game=trial$n
  "$skald" new "$game" --kind thirdperson > /dev/null
  for part in versions build project packages assets; do
    (cd "$game" && "$skald" edit --mute --script "$steps/$part.json" --size "$1" --scale "$2") || bad="$bad $part"
  done
  for picture in "$game"/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ] || { echo "FAILED:$bad"; exit 1; }
