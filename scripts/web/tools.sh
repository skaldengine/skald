web_get() {
    curl -fsSL --retry 3 -o "$1/${3##*/}" "$3"
    echo "$2  $1/${3##*/}" | sha256sum -c -
    tar -xzf "$1/${3##*/}" -C "$1"
    rm "$1/${3##*/}"
}
web_tools() {
    local to=$1 sum system include flags caught
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64)
            system=x86_64-linux
            sum=b761e3a0721dbae9c09a0059e5fdb2bf917d1b4a8a7b430fb3b5aafb0984b2c4 ;;
        Linux-aarch64)
            system=arm64-linux
            sum=f7e243dff54d60bcc576e94d6166b69f410f2500ae4a9ceef34315be10e77971 ;;
        *)
            echo "Compiling for a browser works on Linux only. Push the branch, GitHub does it" >&2
            return 1 ;;
    esac
    mkdir -p "$to"
    to=$(cd "$to" && pwd)
    local sdk=$to/wasi-sdk-34.0-$system
    [ -x "$sdk/bin/clang" ] || web_get "$to" "$sum" \
        "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sdk-34.0-$system.tar.gz"
    include=$sdk/share/wasi-sysroot/include/wasm32-wasip1/math.h
    flags="--target=wasm32-wasip1 -msimd128 -DNDEBUG -include $include"
    caught="-fexceptions -fwasm-exceptions -mllvm -wasm-use-legacy-eh=${LEGACY:-false}"
    WEB_LIB=$sdk/share/wasi-sysroot/lib/wasm32-wasip1
    export CC_wasm32_unknown_unknown=$sdk/bin/clang
    export CXX_wasm32_unknown_unknown=$sdk/bin/clang++
    export AR_wasm32_unknown_unknown=$sdk/bin/llvm-ar
    export CFLAGS_wasm32_unknown_unknown=$flags
    export CXXFLAGS_wasm32_unknown_unknown=$flags
    export CXXSTDLIB_wasm32_unknown_unknown=c++
    export WEB_LUAU_CXXFLAGS="--target=wasm32-wasip1 -msimd128 $caught"
}
