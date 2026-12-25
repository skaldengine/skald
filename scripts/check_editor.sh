#!/usr/bin/env bash
set -u
cd "$(dirname "$0")/.."
skald=${SKALD:-./target/release/skald}
bad=0
for f in crates/skald-cli/tests/editor/*.json; do
  n=$(basename "$f" .json)
  [ $# -gt 0 ] && [[ " $* " != *" $n "* ]] && continue
  scene=editor
  [[ $n == flat_* ]] && scene=flach_pixel
  where=(--game labor edit --scene "$scene")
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
