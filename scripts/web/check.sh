#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source scripts/web/tools.sh
target=wasm32-unknown-unknown
core=(--locked -p skald-core --no-default-features --target "$target")

tree=$(cargo tree "${core[@]}" -e normal --prefix none)
if found=$(grep -E '^(intel_tex_2|libloading|socket2) ' <<< "$tree" | sort -u); then
    echo "This does not exist in a browser. Find out who asks for it with cargo tree --target $target -i NAME:"
    echo "$found"
    exit 1
fi

rustup target add "$target"
web_tools "${1:-${RUNNER_TEMP:-cache}/web}"
LUAU_CXXFLAGS=$WEB_LUAU_CXXFLAGS cargo check "${core[@]}" --config 'profile.dev.package."*".opt-level=0'

cargo test --locked --profile fast -p skald-asset --no-default-features --lib not_prepared
