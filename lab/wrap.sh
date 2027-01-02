#!/usr/bin/env bash
rustc=$1; shift
name=; inc=
for a in "$@"; do [ "$last" = --crate-name ] && name=$a; case "$a" in incremental=*) inc=1;; esac; last=$a; done
s=$(date +%s.%N)
if [ -n "$inc" ] && [ -n "${SHOW:-}" ]; then
  RUSTC_BOOTSTRAP=1 "$rustc" "$@" ${EXTRA:-} -Zincremental-info 2> >(tee >(grep -a '\[incremental\]\|re-us\|reus' | sed "s|^|$name |" >> "$SHOW") | grep -av '\[incremental\]' >&2)
else
  RUSTC_BOOTSTRAP=1 "$rustc" "$@" ${EXTRA:-}
fi
code=$?
echo "$name $(echo "$(date +%s.%N) - $s" | bc)" >> "${SHOW:-/dev/null}"
exit $code
