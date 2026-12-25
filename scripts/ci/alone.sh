#!/usr/bin/env bash
set -uo pipefail
export SKALD_ALONE=1 RAYON_NUM_THREADS=1
list="$(mktemp)"
"$@" --no-run --message-format=json | jq -r '
  select(.reason == "compiler-artifact" and .profile.test and .executable != null)
  | select((.manifest_path | test("/skald-(core|sound|sim)/Cargo.toml$")))
  | [(.manifest_path | rtrimstr("/Cargo.toml")), .target.kind[0], .target.name, .executable] | @tsv' > "$list" || exit 1
bad=0
while IFS=$'\t' read -r home kind name program; do
  which="--$kind $name"
  [[ "$kind" == *lib ]] && which="--lib"
  echo "     Running with a single thread: ${home##*/} $which"
  if ! (cd "$home" && CARGO_MANIFEST_DIR="$home" "$program" < /dev/null); then
    bad=1
    echo "error: test failed, to rerun pass \`-p ${home##*/} $which\`"
  fi
done < "$list"
exit "$bad"
