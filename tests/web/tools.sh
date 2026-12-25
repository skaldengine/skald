#!/usr/bin/env bash
set -euo pipefail
to=$1
sdk=wasi-sdk-34.0-x86_64-linux
bindgen=wasm-bindgen-0.2.130-x86_64-unknown-linux-musl
mkdir -p "$to"
get() {
    curl -fsSL --retry 3 -o "$to/$3" "$1/$3"
    echo "$2  $to/$3" | sha256sum -c -
    tar -xzf "$to/$3" -C "$to"
}
get https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34 \
    b761e3a0721dbae9c09a0059e5fdb2bf917d1b4a8a7b430fb3b5aafb0984b2c4 $sdk.tar.gz
if [ "${2:-}" = bindgen ]; then
    get https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.130 \
        9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f $bindgen.tar.gz
    echo "$to/$bindgen" >> "$GITHUB_PATH"
fi
bin=$to/$sdk/bin
lib=$to/$sdk/share/wasi-sysroot/lib/wasm32-wasip1
caught="-fexceptions -fwasm-exceptions -mllvm -wasm-use-legacy-eh=${LEGACY:-false}"
math=$to/$sdk/share/wasi-sysroot/include/wasm32-wasip1/math.h
flags="-Ctarget-feature=+simd128 -Lnative=$lib/eh -Lnative=$lib -lstatic=c++abi -lstatic=unwind"
flags="$flags -lstatic=wasi-emulated-process-clocks -lstatic=c"
cat >> "$GITHUB_ENV" <<END
CC_wasm32_unknown_unknown=$bin/clang
CXX_wasm32_unknown_unknown=$bin/clang++
AR_wasm32_unknown_unknown=$bin/llvm-ar
CFLAGS_wasm32_unknown_unknown=--target=wasm32-wasip1 -msimd128 -DNDEBUG -include $math
CXXFLAGS_wasm32_unknown_unknown=--target=wasm32-wasip1 -msimd128 -DNDEBUG -include $math
CXXSTDLIB_wasm32_unknown_unknown=c++
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS=$flags
WEB_LUAU_CXXFLAGS=--target=wasm32-wasip1 -msimd128 $caught
END
