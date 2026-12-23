#!/usr/bin/env bash
# Richtet eine frische Kopie ein (Linux): holt den Shader-Compiler slangc nach tools/slang.
# Ein Vulkan SDK ist nicht nötig, nur Rust, ein C++-Compiler und die Entwicklerpakete für Ton und Gamepads.
set -euo pipefail
cd "$(dirname "$0")/.."
version=2026.24.2
case "$(uname -s)-$(uname -m)" in   # Prüfsummen der offiziellen Veröffentlichung github.com/shader-slang/slang
    Linux-x86_64)
        name=slang-$version-linux-x86_64-glibc-2.28.tar.gz
        sum=043e3a4e6ad9a22354e4eb7f4ee4738557f65c49bf6174d22b5369d45707c633 ;;
    Linux-aarch64)
        name=slang-$version-linux-aarch64-glibc-2.28.tar.gz
        sum=fd9cd662183037efcd58c477d2d72c946c9063faaff35d5f06c6ab8acb7a39ee ;;
    MINGW*|MSYS*|CYGWIN*) exec powershell -NoProfile -ExecutionPolicy Bypass -File scripts/setup.ps1 ;;
    *)
        echo "There is no setup for $(uname -s) $(uname -m). Skald runs on Windows, Linux is untested." >&2
        exit 1 ;;
esac
exe=tools/slang/bin/slangc
have() { [ -x "$exe" ] && "$exe" -v 2>&1 | tr -d 'v\r\n ' || true; }

if [ "$(have)" = "$version" ]; then
    echo "slangc $version is already installed."
else
    mkdir -p tools
    tmp=$(mktemp -d tools/new-XXXXXX)
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading $name (about 30 MB) …"
    curl -fL --retry 3 --progress-bar -o "$tmp/slang.tar.gz" \
        "https://github.com/shader-slang/slang/releases/download/v$version/$name"
    echo "$sum  $tmp/slang.tar.gz" | sha256sum -c --quiet || {
        echo "Checksum mismatch, nothing was installed." >&2
        exit 1
    }
    mkdir "$tmp/slang"
    tar -xzf "$tmp/slang.tar.gz" -C "$tmp/slang"
    rm -rf tools/slang
    mv "$tmp/slang" tools/slang
    [ "$(have)" = "$version" ] || { echo "slangc does not start: $exe" >&2; exit 1; }
    echo "slangc $version is in tools/slang."
fi

command -v cargo >/dev/null || echo "Rust is missing: https://rustup.rs"
if ! command -v c++ >/dev/null || ! command -v pkg-config >/dev/null || ! pkg-config --exists alsa libudev dbus-1; then
    packages="build-essential pkg-config libasound2-dev libudev-dev libdbus-1-dev"
    echo "Some packages are missing. Debian/Ubuntu: sudo apt install $packages"
fi
cat <<'T'

Next steps:
  cargo build --release
Then, in the folder where your games are to be, with target/release/skald:
  skald new mygame
  cd mygame
  skald play
T
