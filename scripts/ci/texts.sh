#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
python=python3
"$python" -c "" 2>/dev/null || python=python
"$python" scripts/next_release.py --check
"$python" scripts/next_release.py scripts/demos/apart/list.toml --check
