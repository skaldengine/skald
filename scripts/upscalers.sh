#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) exec powershell -NoProfile -ExecutionPolicy Bypass -File scripts/upscalers.ps1 ;;
esac
echo "Skald's own upscaler and AMD FSR 3.1 are built in and work everywhere."
echo "XeSS and DLSS are only connected on Windows."
