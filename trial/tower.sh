S=$1; cd $2
$S new tower > /dev/null; cd tower
sed -i '1i nav = { area = [-8, 8, 10, 26] }' scenes/start.toml
cat >> scenes/start.toml <<'T'

[[object]]
name = "guard"
character = "wanderer"
pos = [-2, 0, 15]
ground = true
mind = { is = "guard", team = "ruin", route = [[-2, 0, 15], [3, 0, 16]], set = { attacks = [{ clip = "stand", damage = 5, reach = [0, 1.3] }] } }
T
$S dev --headless --no-gpu > dev.txt 2>&1 &
while [ ! -f cache/dev.json ]; do sleep 0.1; done
r() { echo "### $*"; $S "$@" | cut -c1-1500 | head -c 2500; echo "exit ${PIPESTATUS[0]}"; }
r state; r describe; r inspect; r query guard; r step --seconds 4; r query guard; r ai why guard; r ai squads; r ai show paths
r anim explain hero; r story; r query; r perf cpu; r eval "return(2+3)"; r look; r variants env.fog 0.1,0.2
sed -i 's/pos = \[1.2, 0, 21\]/pos = [2.5, 0, 20]/' scenes/start.toml
r change; r describe; r quit; sleep 1; ls cache/dev.json; cat dev.txt
