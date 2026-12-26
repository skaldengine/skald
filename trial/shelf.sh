set -e
S=$1; OUT=$2
cd "$RUNNER_TEMP"
$S new shelf --kind empty > /dev/null
cd shelf
$S object delete cube > /dev/null
for m in coin key heart lever plate; do $S model new $m --like $m --px 512 | grep triangles; done
cat prefabs/coin.toml prefabs/lever.toml prefabs/plate.toml
cat >> scenes/start.toml <<'T'

[[object]]
prefab = "coin"
pos = [-1.5, 0.25, 0]
rot = [160, 0, 0]
pickup = { spin = 0 }
[[object]]
prefab = "key"
pos = [-0.95, 0.2, 0]
rot = [160, 0, 0]
pickup = { spin = 0 }
[[object]]
prefab = "heart"
pos = [-0.4, 0.25, 0]
rot = [165, 0, 0]
pickup = { spin = 0 }
[[object]]
name = "pull"
prefab = "lever"
pos = [0.25, 0, 0]
rot = [120, 0, 0]
[[object]]
name = "floor_switch"
prefab = "plate"
pos = [1.3, 0, 0]
rot = [10, 0, 0]
T
$S check
timeout 900 $S shot --size 1280x720 --cam 0,1.3,2.9 --target 0,0.3,0 --fov 42 -o $OUT
