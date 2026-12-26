#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/../../scripts/web/tools.sh"
to=$1
web_tools "$to"
if [ "${2:-}" = bindgen ]; then
    bindgen=wasm-bindgen-0.2.130-x86_64-unknown-linux-musl
    web_get "$to" 9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f \
        https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.130/$bindgen.tar.gz
    echo "$to/$bindgen" >> "$GITHUB_PATH"
fi
flags="-Ctarget-feature=+simd128 -Lnative=$WEB_LIB/eh -Lnative=$WEB_LIB -lstatic=c++abi -lstatic=unwind"
flags="$flags -lstatic=wasi-emulated-process-clocks -lstatic=c"
env | grep -E '^(CC|CXX|AR|CFLAGS|CXXFLAGS|CXXSTDLIB)_wasm32_unknown_unknown=|^WEB_LUAU_CXXFLAGS=' >> "$GITHUB_ENV"
echo "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS=$flags" >> "$GITHUB_ENV"
