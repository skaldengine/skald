#!/usr/bin/env bash
# Bedient den Editor ohne Fenster nach den Schritten in crates/skald-cli/tests/editor/. Nichts davon wird gespeichert.
# scripts/check_editor.sh [name …]; Bilder landen in cache/editor/test/
set -u
cd "$(dirname "$0")/.."
skald=${SKALD:-./target/release/skald}
bad=0
for f in crates/skald-cli/tests/editor/*.json; do
  n=$(basename "$f" .json)
  [ $# -gt 0 ] && [[ " $* " != *" $n "* ]] && continue
  # flat_….json bedient eine 2D-Szene
  scene=editor
  [[ $n == flat_* ]] && scene=flach_pixel
  where=(--game labor edit --scene "$scene")
  # project.json beginnt im Startfenster. Was es anlegt, liegt in einem eigenen Ordner und ist danach weg
  [[ $n == project ]] && where=(edit --projects)
  if out=$("$skald" "${where[@]}" --mute --script "$f" 2>&1); then
    echo "ok      $n"
  else
    echo "FAILED  $n"
    echo "$out" | tail -n 5
    bad=1
  fi
done
exit $bad
