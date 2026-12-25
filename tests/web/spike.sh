#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/spike"
out=$PWD/../../../cache/web/page
mkdir -p "$out"
note=${GITHUB_STEP_SUMMARY:-/dev/null}
LUAU_CXXFLAGS=$WEB_LUAU_CXXFLAGS cargo build --release --locked --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" target/wasm32-unknown-unknown/release/web_spike.wasm
cp page/* "$out"
wasm=$out/web_spike_bg.wasm
echo "Size: $(stat -c %s "$wasm") bytes, gzip -9 $(gzip -9c "$wasm" | wc -c)" | tee -a "$note"
node -e '
const module = new WebAssembly.Module(require("fs").readFileSync(process.argv[1]));
const wanted = WebAssembly.Module.imports(module).filter((i) => i.module.startsWith("wasi"));
console.log("WASI functions the page has to provide: " + wanted.map((i) => i.name).join(" "));
' "$wasm" | tee -a "$note"
