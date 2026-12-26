#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
rain='world.weather:set("rain", 0) world.weather.wet = 0.9 world.weather.puddles = 0.8'
snow='world.weather:set("snow", 0) world.weather.snow_depth = 0.6'
night='world.sky.time = 23.5'
take() {
    local name=$1 card=$2 kind=$3
    shift 3
    cd "$RUNNER_TEMP/games" || return
    [ -d "$kind" ] || "$skald" new "$kind" --kind "$kind" > /dev/null
    cd "$kind" || return
    local start=$SECONDS result=ok check=
    [ -n "$card" ] && check=--validate
    SKALD_AS=$card timeout 900 "$skald" $check shot --size 960x540 -o "$out/$name.png" "$@" || { result=FAILED; failed=1; }
    echo "- $name: $result, $((SECONDS - start)) s" | tee -a "$GITHUB_STEP_SUMMARY"
}
for card in hd620 ""; do
    way=${card:-rays}
    take "town-rain-$way" "$card" town --at 3 --eval "$rain" --cam 18,3,34 --target 4,1,6
    take "survival-snow-$way" "$card" survival --at 3 --eval "$snow"
    take "firstperson-$way" "$card" firstperson
    take "factory-night-$way" "$card" factory --eval "$night" --cam 0,3,40 --target 0,18,0
done
take town-rain-above-low-hd620 hd620 town --at 3 --eval "$rain" --quality low
[ -z "$failed" ]
