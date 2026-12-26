#![cfg(feature = "dev")]
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use std::time::Instant;

fn open(kind: &str) -> Assets {
    let root = std::env::temp_dir().join("skald_script_speed");
    let game = root.join("games").join(kind);
    if !game.exists() {
        skald_start::create(&game, kind, skald_start::kind(kind).unwrap()).unwrap();
        let font = root.join("cache/cooked/font.json");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(font, r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
    }
    if kind == "empty" {
        std::fs::write(game.join("scripts/work.luau"), WORK).unwrap();
    }
    let mut a = Assets::open(&Workspace::flat(root), kind).unwrap();
    let models = a.all_models().unwrap();
    a.load_infos(&models).unwrap();
    a
}
fn step(g: &mut Game, a: &Assets) {
    g.tick(a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap();
}

const WORK: &str = r#"
local C, men = {}, {}
for k = 1, 200 do men[k] = world:spawn({ name = "m" .. k, pos = v3(k % 20 * 2, 0, k // 20 * 2) }) end
local hero = world:spawn({ name = "hero", pos = v3(9, 0, 9) })
local state = {}
for k, m in men do state[m] = { hp = 100, home = m.pos, wait = 0, yaw = 0 } end

function C.nothing()
    local n = 0
    for _ = 1, 20 do for _, m in men do n += 1 end end
    return n, 4000
end
function C.read_pos()
    local s = 0
    for _ = 1, 20 do for _, m in men do s += m.pos.x end end
    return s, 4000
end
function C.write_pos()
    for _ = 1, 20 do for k, m in men do m.pos = v3(k, 0, 1) end end
    for k, m in men do m.pos = state[m].home end
    return 0, 4200
end
function C.read_yaw()
    local s = 0
    for _ = 1, 20 do for _, m in men do s += m.yaw end end
    return s, 4000
end
function C.read_name()
    local s = 0
    for _ = 1, 20 do for _, m in men do s += #m.name end end
    return s, 4000
end
function C.read_id()
    local s = 0
    for _ = 1, 20 do for _, m in men do s += m.id end end
    return s, 4000
end
function C.read_time()
    local s = 0
    for _ = 1, 4000 do s += time.dt end
    return s > 0, 4000
end
function C.find()
    local s = 0
    for _ = 1, 10 do for k = 1, 200 do if world:find("hero") == hero then s += 1 end end end
    return s, 2000
end
function C.dist()
    local s, p = 0, v3(1, 2, 3)
    for k = 1, 4000 do s += dist(p, v3(k, 0, k)) end
    return s, 4000
end
function C.numbers()
    local s = 0
    for _, a in men do
        for _, b in men do
            local x, z = state[a].hp - state[b].wait, state[b].hp * 0.5
            local l = math.sqrt(x * x + z * z)
            if l > 0 and l < 600 then s += x / l end
        end
    end
    return s, 40000
end
function C.vectors()
    local s = vector.zero
    for _, a in men do
        local p: vector = state[a].home
        for _, b in men do
            local d = p - (state[b].home :: vector)
            local l = vector.magnitude(d)
            if l > 0 and l < 6 then s += d / (l * l) end
        end
    end
    return s.x, 40000
end
function C.think()
    local dt = time.dt
    for _ = 1, 5 do
        for _, m in men do
            local s = state[m]
            local to = flat(hero.pos - m.pos)
            local far = vector.magnitude(to)
            s.wait = math.max(s.wait - dt, 0)
            if far > 1 and s.hp > 0 then
                local want = yaw_to(m.pos, hero.pos)
                m.yaw = m.yaw + clamp(wrap(want - m.yaw), -200 * dt, 200 * dt)
                m.pos = m.pos + to / far * (dt * 0.001)
            elseif s.wait == 0 then
                s.wait = 1
            end
        end
    end
    return men[1].pos.x, 1000
end
return C
"#;

#[test]
#[ignore = "measures, run it alone"]
fn what_a_call_costs() {
    let how = std::env::var("SKALD_JIT").unwrap_or("hot".into());
    let a = open("empty");
    let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
    g.eval("work = require('work') time_of = work").unwrap();
    let only = std::env::var("SKALD_CASE").ok();
    let names = ["nothing", "read_pos", "write_pos", "read_yaw", "read_name", "read_id", "read_time", "find", "dist"];
    for name in
        names.into_iter().chain(["think", "numbers", "vectors"]).filter(|n| only.as_deref().is_none_or(|o| o == *n))
    {
        let count: f64 = g.eval(&format!("local _, n = work.{name}() return n")).unwrap().parse().unwrap();
        let code = format!("work.{name}()");
        let mut each = vec![];
        for _ in 0..if only.is_some() { 1500 } else { 400 } {
            let at = Instant::now();
            g.eval(&code).unwrap();
            each.push(at.elapsed().as_secs_f64() * 1e9 / count);
            step(&mut g, &a);
        }
        let mut late = each[each.len() / 2..].to_vec();
        late.sort_by(f64::total_cmp);
        println!("NS {how} engine {name} {:.0}", late[late.len() / 4]);
    }
}
#[test]
#[ignore = "measures, run it alone"]
fn games_run_for_a_while() {
    let how = std::env::var("SKALD_JIT").unwrap_or("hot".into());
    let (mut sum, mut worst, mut steady) = (0.0, 0.0, 0.0);
    let kinds = skald_start::KINDS.iter().count() as f64;
    for k in skald_start::KINDS.iter() {
        let a = open(k.name);
        let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
        let mut each = vec![];
        for _ in 0..1500 {
            let at = Instant::now();
            step(&mut g, &a);
            each.push(at.elapsed().as_secs_f64() * 1e6);
        }
        let mean = each.iter().sum::<f64>() / each.len() as f64;
        let high = each[2..].iter().copied().fold(0.0, f64::max);
        let mut late = each[750..].to_vec();
        late.sort_by(f64::total_cmp);
        println!("NS {how} game {} mean {mean:.1} worst {high:.0} middle {:.1}", k.name, late[late.len() / 2]);
        (sum, worst, steady) = (sum + mean, worst + high, steady + late[late.len() / 2]);
    }
    println!("NS {how} games mean {:.1} worst {:.0} middle {:.1}", sum / kinds, worst / kinds, steady / kinds);
}
