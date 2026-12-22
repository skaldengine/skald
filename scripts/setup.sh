#!/usr/bin/env bash
# Richtet eine frische Kopie ein (Linux): holt den Shader-Compiler slangc nach tools/slang.
# Ein Vulkan SDK ist nicht nötig, nur Rust, ein C++-Compiler und die Entwicklerpakete für Ton und Gamepads.
set -euo pipefail
cd "$(dirname "$0")/.."
version=2026.24.2
case "$(uname -s)-$(uname -m)" in   # Prüfsummen der offiziellen Veröffentlichung github.com/shader-slang/slang
    Linux-x86_64)  name=slang-$version-linux-x86_64-glibc-2.28.tar.gz;  sum=043e3a4e6ad9a22354e4eb7f4ee4738557f65c49bf6174d22b5369d45707c633 ;;
    Linux-aarch64) name=slang-$version-linux-aarch64-glibc-2.28.tar.gz; sum=fd9cd662183037efcd58c477d2d72c946c9063faaff35d5f06c6ab8acb7a39ee ;;
    MINGW*|MSYS*|CYGWIN*) exec powershell -NoProfile -ExecutionPolicy Bypass -File scripts/setup.ps1 ;;
    *) echo "Für $(uname -s) $(uname -m) gibt es keine Einrichtung. Skald läuft auf Windows, Linux ist im Aufbau." >&2; exit 1 ;;
esac
exe=tools/slang/bin/slangc
have() { [ -x "$exe" ] && "$exe" -v 2>&1 | tr -d 'v\r\n ' || true; }

if [ "$(have)" = "$version" ]; then
    echo "slangc $version ist schon da."
else
    mkdir -p tools
    tmp=$(mktemp -d tools/neu-XXXXXX)
    trap 'rm -rf "$tmp"' EXIT
    echo "Lade $name (etwa 30 MB) …"
    curl -fL --retry 3 --progress-bar -o "$tmp/slang.tar.gz" "https://github.com/shader-slang/slang/releases/download/v$version/$name"
    echo "$sum  $tmp/slang.tar.gz" | sha256sum -c --quiet || { echo "Prüfsumme stimmt nicht, nichts installiert." >&2; exit 1; }
    mkdir "$tmp/slang"
    tar -xzf "$tmp/slang.tar.gz" -C "$tmp/slang"
    rm -rf tools/slang
    mv "$tmp/slang" tools/slang
    [ "$(have)" = "$version" ] || { echo "slangc startet nicht: $exe" >&2; exit 1; }
    echo "slangc $version liegt in tools/slang."
fi

command -v cargo >/dev/null || echo "Es fehlt noch Rust: https://rustup.rs"
if ! command -v c++ >/dev/null || ! command -v pkg-config >/dev/null || ! pkg-config --exists alsa libudev; then
    echo "Es fehlen noch Pakete. Debian/Ubuntu: sudo apt install build-essential pkg-config libasound2-dev libudev-dev"
fi
cat <<'T'

Weiter mit:
  cargo build --release
  target/release/skald new meinspiel
  target/release/skald --game meinspiel dev
T
