#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed= base=4534c16fa
mkdir -p "$out" "$RUNNER_TEMP/games"
base=$(git ls-remote origin refs/heads/ci-train-17 | cut -f 1)
git fetch -q --depth 1 origin "$base"
python3 scripts/compare_shaders.py "$base" > "$out/shaders.txt" 2>&1
tail -n 1 "$out/shaders.txt" | tee -a "$GITHUB_STEP_SUMMARY"
pond=$PWD/scripts/try_pond.toml spots=$PWD/scripts/try_spots.py
cd "$RUNNER_TEMP/games" || exit 1
"$skald" new pond --kind empty > /dev/null
cat "$pond" >> pond/scenes/start.toml
"$skald" new land --kind thirdperson > /dev/null
(cd land && "$skald" land sketch "river from the north, small lake in the west, forest in the east" --land valley --scene) > "$out/sketch.txt" 2>&1
(cd land && "$skald" land describe valley) > "$out/describe.json" 2>&1
cp land/scenes/valley.toml "$out/valley.toml"
python3 "$spots" "$out/describe.json" > spots.txt
cat spots.txt
take() {
    local name=$1 card=$2 kind=$3
    shift 3
    cd "$RUNNER_TEMP/games/$kind" || return
    local start=$SECONDS result=ok check=
    [ -n "$card" ] && check=--validate
    SKALD_AS=$card timeout 900 "$skald" $check shot --size 960x540 -o "$out/$name.png" "$@" || { result=FAILED; failed=1; }
    echo "- $name: $result, $((SECONDS - start)) s" | tee -a "$GITHUB_STEP_SUMMARY"
}
for card in hd620 gtx1060 ""; do
    way=${card:-rays}
    take "pond-$way" "$card" pond --cam 0,3.2,7 --target 1,1,-9
    take "under-$way" "$card" pond --cam 0,0.6,-8 --target 6,1.2,-14
    take "fall-$way" "$card" pond --cam 4,2.4,-3 --target 11,2,-13
    while read -r name cam target; do
        take "$name-$way" "$card" land --scene valley --cam="$cam" --target="$target"
    done < "$RUNNER_TEMP/games/spots.txt"
done
[ -z "$failed" ]
