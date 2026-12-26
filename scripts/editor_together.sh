#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_together.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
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
own=$PWD/cache/own
mkdir -p "$own/Skald"
if command -v cygpath > /dev/null; then APPDATA=$(cygpath -w "$own"); else APPDATA=$own; fi
export APPDATA XDG_CONFIG_HOME="$own"
until_is() {
  for _ in $(seq 900); do
    if "$@" > /dev/null 2>&1; then return; fi
    sleep 2
  done
  echo "This did not happen: $*"
  exit 1
}
is_rejected() { "$skald" --as Claude edit proposal p1 | grep -q '"rejected"'; }
waits() {
  local code=0
  "$@" || code=$?
  [ "$code" = 3 ] || { echo "It ended with $code instead of 3: $*"; exit 1; }
}
agents() {
  until_is test -e cache/dev.json
  until_is "$skald" --as Claude object get cart pos --scene yard
  "$skald" --as Claude edit begin "Make the evening warmer"
  "$skald" --as Claude object set lamp_west glow=3 --scene yard
  "$skald" --as Claude object set market "rot=120;0;0" --scene yard
  "$skald" --as Claude edit end
  "$skald" --as Codex object set cart pos "2.6;0;1.8" --scene yard
  until_is grep -rqs '"ask"' "$own"
  "$skald" --as Claude object get cart pos --scene yard
  waits "$skald" --as Claude object set cart "pos=-0.6;0;3.2" "rot=80;0;0" --scene yard
  until_is is_rejected
  waits "$skald" --as Claude build
}
while [ $# -ge 2 ]; do
  rm -rf cache/editor cache/dev.json "$own/Skald" && mkdir -p "$own/Skald"
  cp -r "$yard/game/." .
  bad=
  agents > "$out/agents_$1_$2.txt" 2>&1 &
  other=$!
  "$skald" edit --mute --scene yard --script "$yard/together.json" --size "$1" --scale "$2" || bad=1
  kill "$other" 2> /dev/null || true
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  [ -z "$bad" ] || { cat "$out/agents_$1_$2.txt"; exit 1; }
  shift 2
done
