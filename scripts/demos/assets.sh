#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) exec powershell -NoProfile -ExecutionPolicy Bypass -File scripts/demos/assets.ps1 ;;
esac
base=https://github.com/skaldengine/skald/releases/download/v0.0.1
command -v unzip >/dev/null || { echo "unzip is missing" >&2; exit 1; }
mkdir -p cache/download
curl -fL --retry 5 -o cache/download/SHA256SUMS "$base/SHA256SUMS"
for name in skald-assets-models.zip skald-assets-textures.zip; do
    (cd cache/download && grep " $name\$" SHA256SUMS | sha256sum -c --quiet 2>/dev/null) || {
        echo "Downloading $name …"
        curl -fL --retry 5 -C - -o "cache/download/$name" "$base/$name"
        (cd cache/download && grep " $name\$" SHA256SUMS | sha256sum -c --quiet) || {
            rm -f "cache/download/$name"
            echo "Wrong checksum, nothing installed: $name" >&2
            exit 1
        }
    }
    echo "Unpacking $name …"
    unzip -qo "cache/download/$name" 'cache/art/*' -d .
    rm "cache/download/$name"
done
rm -r cache/download
echo "Done. The first start prepares the models, which takes a few minutes:"
echo "  target/release/skald --game weltenflug play"
