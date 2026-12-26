#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
base=$(git ls-remote origin refs/heads/main | cut -f 1)
git fetch -q --depth 1 origin "$base"
python3 scripts/compare_shaders.py "$base" > "$out/shaders.txt" 2>&1
tail -n 1 "$out/shaders.txt" | tee -a "$GITHUB_STEP_SUMMARY"
scene=$PWD/scripts/try_effects.toml surfaces=$PWD/scripts/try_effects_materials.toml
pond=$PWD/scripts/try_pond.toml spots=$PWD/scripts/try_spots.py
sudo apt-get install -y gdb > /dev/null
cd "$RUNNER_TEMP/games" || exit 1
"$skald" new duel --kind cards > /dev/null
cd duel || exit 1
cp "$scene" scenes/try.toml
echo 'function tick(dt) end' > scripts/try.luau
cat "$surfaces" >> materials.toml
cd ..
"$skald" new pond --kind empty > /dev/null
cat "$pond" >> pond/scenes/start.toml
"$skald" new land --kind thirdperson > /dev/null
(cd land && "$skald" land sketch "river from the north, small lake in the west, forest in the east" --land valley --scene) > "$out/sketch.txt" 2>&1
(cd land && "$skald" land describe valley) > "$out/describe.json" 2>&1
python3 "$spots" "$out/describe.json" > spots.txt
take() {
    local name=$1 card=$2 scene=$3 start=$SECONDS result=ok check=
    shift 3
    [ -n "$card" ] && check=--validate
    SKALD_AS=$card timeout 1500 "$skald" $check shot --scene "$scene" --size 960x540 -o "$out/$name.png" "$@" \
        || { result=FAILED; failed=1; }
    echo "- $name: $result, $((SECONDS - start)) s" | tee -a "$GITHUB_STEP_SUMMARY"
}
fight='local h = world:spawn({ character = "fighter", pos = v3(-1.2, 0, 0), rot = { -60, 0, 0 } }) h:play("strike") fx:trail({ who = h, life = 0.3, color = { 5, 7, 12, 1 } })'
fight="$fight fx:ring({ pos = v3(1.6, 0.05, 0), from = 0.4, to = 1.6, life = 1.2 }) fx:bolt({ from = v3(3, 3, -1), to = v3(1.6, 0, 0), life = 1.5 })"
fight="$fight fx:play('sparks', { pos = v3(-0.2, 1, 0.4) })"
blast='fx:play("explosion", { pos = v3(-20, 0.4, 0) })'
all() {
    local card=$1 way=${1:-rays}
    cp -r duel "duel-$way"
    cd "duel-$way" || return 1
    take "marks-$way" "$card" try --cam 0,3.6,7.2 --target 0,0.2,0
    take "fires-$way" "$card" try --at 2 --cam 14,1.6,5 --target 14,0.9,-1
    take "fight-$way" "$card" try --frames 23 --cam 0.6,1.7,4.4 --target 0.4,0.9,0 --eval "$fight"
    take "blast-$way" "$card" try --frames 16 --cam=-20,2.2,11 --target=-20,1.6,0 --eval "$blast"
    take "cloud-$way" "$card" try --at 1 --frames 16 --cam=-20,2.2,11 --target=-20,1.8,0 --eval "$blast"
    take "smoke-$way" "$card" try --at 7 --cam 32,3,10 --target 33,5,-10
    [ -z "$failed" ]
}
lakes() {
    local card=$1 way=${1:-rays}
    cp -r pond "pond-$way" && cp -r land "land-$way"
    cd "pond-$way" || return 1
    take "pond-$way" "$card" start --cam 0,4.2,5 --target 1,1,-9
    take "fall-$way" "$card" start --cam 5,3.4,-5 --target 11.5,2,-13
    take "under-$way" "$card" start --cam 0,0.6,-8 --target 6,1.2,-14
    [ -n "$card" ] || gdb -batch -ex run -ex bt --args "$skald" shot --size 320x180 -o under.png --cam 0,0.6,-8 --target 6,1.2,-14 > "$out/under.txt" 2>&1
    take "rapids-$way" "$card" start --cam=-10,9,-40 --target=-28,5,-105
    cd "../land-$way" || return 1
    read -r name cam target < <(grep river ../spots.txt)
    take "$name-$way" "$card" valley --cam="$cam" --target="$target"
    [ -z "$failed" ]
}
ways=()
for card in hd620 gtx1060 ""; do
    all "$card" &
    ways+=($!)
    lakes "$card" &
    ways+=($!)
done
for way in "${ways[@]}"; do wait "$way" || failed=1; done
[ -z "$failed" ]
