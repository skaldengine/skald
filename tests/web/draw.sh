#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/draw"
out=$PWD/../../../cache/web/page
mkdir -p "$out"
export LUAU_CXXFLAGS=${WEB_LUAU_CXXFLAGS:?run tests/web/tools.sh first}
cargo build --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$out" \
    target/wasm32-unknown-unknown/release/web_draw.wasm
cp page/* "$out"
cp ../../../crates/skald-start/games/topdown2d/kind.jpg "$out/title.jpg"
wasm=$out/web_draw_bg.wasm
echo "- Program: $(stat -c %s "$wasm") bytes, gzip -9 $(gzip -9c "$wasm" | wc -c)" |
    tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
