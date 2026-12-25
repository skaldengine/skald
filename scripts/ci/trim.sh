#!/usr/bin/env bash
set -euo pipefail
size=$(du -sm target 2>/dev/null | cut -f1 || true)
if [ "${size:-0}" -gt 15000 ]; then
    echo "$size MB, too much of it is outdated: the crates of Skald start again"
    rm -rf target/fast/incremental target/fast/build/skald*
fi
