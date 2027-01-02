set -euo pipefail
mkdir -p out
B="cargo test --no-run --locked --profile fast --workspace --timings"
build() { local s=$(date +%s); SHOW=$PWD/out/$1.info "${@:2}" 2>&1 | tail -2; echo "RESULT $WAY $1 $(($(date +%s)-s)) s"; cp target/cargo-timings/cargo-timing.html out/$1.html; }
trivial() { echo "pub const SPEED_LAB_$2: u32 = 1;" >> crates/$1/src/lib.rs; }
kept=$(python3 -c "import json;print(len(json.load(open('target/stamps.json'))))")
echo "kept $kept files"
case $WAY in
  exact)
    git checkout -q f17ce8ee1089c8e1094d47938afedad2e64a229e -- crates Cargo.toml Cargo.lock shaders docs assets scripts/packages.txt
    python3 scripts/ci/stamp.py restore
    export RUSTC_WRAPPER=$PWD/lab/wrap.sh
    build nothing $B
    trivial skald-work 1; build work1 $B
    trivial skald-work 2; build work2 $B
    trivial skald-core 1; build core1 $B ;;
  branch)
    python3 scripts/ci/stamp.py restore
    export RUSTC_WRAPPER=$PWD/lab/wrap.sh
    build branch $B
    trivial skald-work 1; build work1 $B ;;
  plain)
    python3 scripts/ci/bundle.py; python3 scripts/ci/stamp.py restore
    trivial skald-work 1; rm -rf target/fast/incremental
    export CARGO_INCREMENTAL=0
    build plain $B ;;
  check)
    git checkout -q f17ce8ee1089c8e1094d47938afedad2e64a229e -- crates Cargo.toml Cargo.lock shaders docs assets scripts/packages.txt
    python3 scripts/ci/bundle.py; python3 scripts/ci/stamp.py restore
    C="cargo check --tests --locked --profile fast --workspace --timings"
    trivial skald-work 1; build kept $C
    trivial skald-work 2; build again $C
    rm -rf target/fast/incremental; trivial skald-work 3; build fresh $C
    export RUSTC_WORKSPACE_WRAPPER=$PWD/lab/wrap.sh EXTRA=-Zthreads=4 CARGO_INCREMENTAL=0
    trivial skald-work 4; build threads $C
    export EXTRA=; trivial skald-work 5; build one $C ;;
esac
