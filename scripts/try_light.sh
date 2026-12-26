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
git fetch -q --depth 1 origin 9379b05453417541ce37484bd09f11f6cf7e239b
python3 scripts/compare_shaders.py 9379b05453417541ce37484bd09f11f6cf7e239b > "$out/shaders.txt" 2>&1
tail -n 1 "$out/shaders.txt" | tee -a "$GITHUB_STEP_SUMMARY"
"$skald" --version
cd "$RUNNER_TEMP/games"
"$skald" new night --kind empty > /dev/null
printf '[sky]\ntime = 23.5\nday = 200\nlatitude = 46\nmoon_phase = 0.0\n[weather]\nstate = "fair"\n' > night/sky.txt
sed -i -e '/^# Ground, sky/r night/sky.txt' night/scenes/start.toml
"$skald" new thick --kind thirdperson > /dev/null
sed -i -e 's/^fog = .*/fog = 0.05/' thick/scenes/start.toml
take town-rain-hd620 hd620 town --at 3 --eval "$rain" --cam 18,3,34 --target 4,1,6
for card in hd620 ""; do
    way=${card:-rays}
    take "night-$way" "$card" night --cam 0,2,8 --target 0,8,0
    take "thick-$way" "$card" thick
done
take town-rain-gtx1060 gtx1060 town --at 3 --eval "$rain" --cam 18,3,34 --target 4,1,6
take firstperson-hd620 hd620 firstperson
take thirdperson-hd620 hd620 thirdperson
take survival-hd620 hd620 survival
take survival-rays "" survival
take town-night-hd620 hd620 town --eval "$night" --cam 18,3,34 --target 4,1,6
take town-night-rays "" town --eval "$night" --cam 18,3,34 --target 4,1,6
[ -z "$failed" ]
