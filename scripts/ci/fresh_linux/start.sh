#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
place="$RUNNER_TEMP/fresh"
export FRESH_OUT="$place/out" FRESH_GIVE="$place/give"
mkdir -p "$FRESH_OUT" "$FRESH_GIVE"
sudo apt-get update -qq
sudo apt-get install -y -qq xvfb x11-utils imagemagick > /dev/null
if [[ "$NEW" =~ ^[0-9]+$ ]]; then
    gh run download "$NEW" --repo skaldengine/skald --name skald-linux-x86_64 --dir "$FRESH_GIVE"
    came="$(cd "$FRESH_GIVE" && ls skald-*-linux-x86_64.tar.gz)"
    said="$(grep -ohE 'skald-[0-9a-z.]+-linux-x86_64\.tar\.gz' "$here/../../../docs/en/getting-started.md" | sort -u)"
    if [ "$came" != "$said" ]; then mv "$FRESH_GIVE/$came" "$FRESH_GIVE/$said"; fi
else
    gh release download "$NEW" --repo skaldengine/skald --pattern "skald-*-linux-x86_64.tar.gz" --pattern SHA256SUMS \
        --dir "$FRESH_GIVE"
fi
gh release download "$HUB" --repo skaldengine/hub --pattern "*-linux-x86_64.tar.gz" --dir "$FRESH_GIVE"
rm -f "$FRESH_GIVE"/skald-server-*
if [ -f "$FRESH_GIVE/SHA256SUMS" ]; then (cd "$FRESH_GIVE" && sha256sum --check --ignore-missing SHA256SUMS); fi
Xvfb :7 -screen 0 1600x900x24 -ac > "$place/xvfb.txt" 2>&1 &
code=0
python3 -u "$here/story.py" || code=$?
if [ -f "$FRESH_OUT/report.md" ]; then cat "$FRESH_OUT/report.md" >> "$GITHUB_STEP_SUMMARY"; fi
exit "$code"
