#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_shapes.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/editor/shapes/steps.json")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
n=1
while [ -e "sizes$n" ]; do n=$((n + 1)); done
"$skald" new "sizes$n" --kind empty > /dev/null
(
  cd "sizes$n"
  shape() { "$skald" object shape "$@" --scene start; }
  shape plane "pos=0;0.01;-4"
  shape cube "pos=-3.5;0.01;-5" "scale=3;1;1"
  shape cube "pos=-3.5;1.01;-5" "scale=1;2;0.5"
  shape sphere "pos=-0.4;0.01;-5.2" scale=2
  shape cylinder "pos=1.8;0.01;-5.2" "scale=1;3;1"
  shape capsule "pos=3.2;0.01;-4.6"
  shape ramp "pos=1;0.01;-2.8" "scale=2;1;3"
  shape sphere --parent cube_3 "pos=0;1;0" "scale=1;0.5;2"
  "$skald" shot --size 1366x768 --cam=2.5,4.2,4.5 --target=-0.3,0.7,-4.6 -o "$out/sizes.png"
)
bad=
while [ $# -ge 2 ]; do
  n=1
  while [ -e "shapes$n" ]; do n=$((n + 1)); done
  "$skald" new "shapes$n" --kind empty > /dev/null
  printf '[defaults]\n"graphics.preset" = "low"\n' > "shapes$n/settings.toml"
  (cd "shapes$n" && "$skald" edit --mute --scene start --script "$steps" --size "$1" --scale "$2") || bad=1
  for picture in "shapes$n"/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ]
