#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
base=$(git ls-remote origin refs/heads/ci-train-17 | cut -f 1)
git fetch -q --depth 1 origin "$base"
python3 scripts/compare_shaders.py "$base" > "$out/shaders.txt" 2>&1
tail -n 1 "$out/shaders.txt" | tee -a "$GITHUB_STEP_SUMMARY"
scene=$PWD/scripts/try_effects.toml surfaces=$PWD/scripts/try_effects_materials.toml
cd "$RUNNER_TEMP/games" || exit 1
"$skald" new duel --kind cards > /dev/null
cd duel || exit 1
cp "$scene" scenes/try.toml
echo 'function tick(dt) end' > scripts/try.luau
cat "$surfaces" >> materials.toml
take() {
    local name=$1 card=$2 start=$SECONDS result=ok check=
    shift 2
    [ -n "$card" ] && check=--validate
    SKALD_AS=$card timeout 1500 "$skald" $check shot --scene try --size 960x540 -o "$out/$name.png" "$@" \
        || { result=FAILED; failed=1; }
    echo "- $name: $result, $((SECONDS - start)) s" | tee -a "$GITHUB_STEP_SUMMARY"
}
fight='local h = world:spawn({ character = "fighter", pos = v3(-1.2, 0, 0), rot = { -60, 0, 0 } }) h:play("strike") fx:trail({ who = h, life = 0.3, color = { 5, 7, 12, 1 } })'
fight="$fight fx:ring({ pos = v3(1.6, 0.05, 0), from = 0.4, to = 1.6, life = 1.2 }) fx:bolt({ from = v3(3, 3, -1), to = v3(1.6, 0, 0), life = 1.5 })"
fight="$fight fx:play('sparks', { pos = v3(-0.2, 1, 0.4) })"
blast='fx:play("explosion", { pos = v3(-20, 0.4, 0) })'
cd ..
all() {
    local card=$1 way=${1:-rays}
    cp -r duel "duel-$way"
    cd "duel-$way" || return 1
    take "marks-$way" "$card" --cam 0,2.6,5.4 --target 0,0.2,0
    take "fires-$way" "$card" --at 2 --cam 14,1.6,5 --target 14,0.9,-1
    take "fight-$way" "$card" --frames 23 --cam 0.6,1.7,4.4 --target 0.4,0.9,0 --eval "$fight"
    take "blast-$way" "$card" --frames 16 --cam=-20,2.2,11 --target=-20,1.6,0 --eval "$blast"
    take "cloud-$way" "$card" --at 1 --frames 16 --cam=-20,2.2,11 --target=-20,1.8,0 --eval "$blast"
    take "smoke-$way" "$card" --at 7 --cam 32,3,10 --target 33,5,-10
    [ -z "$failed" ]
}
ways=()
for card in hd620 gtx1060 ""; do
    all "$card" &
    ways+=($!)
done
for way in "${ways[@]}"; do wait "$way" || failed=1; done
[ -z "$failed" ]
