set -u
mkdir -p out
touch crates/skald-core/tests/names.rs
cargo test --no-run --locked --profile fast $PACKAGES -vv 2>&1 | tee /tmp/vv.log | grep -aE 'crate-name names ' | sed -E 's/^ *Running `//; s/`$//' > /tmp/names.cmd
wc -c /tmp/names.cmd; cut -c1-1500 /tmp/names.cmd
try() { for i in 1 2; do s=$(date +%s.%N); (cd . && RUSTC_BOOTSTRAP=1 bash -c "$(cat /tmp/names.cmd) $2") > "out/link-$1-$i.txt" 2>&1; echo "$1: $(echo "$(date +%s.%N) - $s" | bc) s, $(grep -E 'rss.*(link_binary|run_linker|codegen_crate|total|LLVM_passes)' "out/link-$1-$i.txt" | tr -s ' ' | tr '\n' ';')"; done; }
try default "-Ztime-passes"
sudo apt-get install -y mold > /dev/null 2>&1; mold --version
try mold "-Ztime-passes -Clink-arg=-fuse-ld=mold"
try nogc "-Ztime-passes -Clink-dead-code"
try strip "-Ztime-passes -Cstrip=debuginfo"
ls -la $(find target/fast -type f -perm -u+x -size +20M -printf '%s %p\n' | sort -rn | head -40 | cut -d' ' -f2) | awk '{print $5,$9}'
