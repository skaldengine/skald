#![cfg(feature = "dev")]
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game, tally};
use skald_work::{Clock, Part};
use std::{collections::BTreeMap, path::Path, sync::Arc, time::Instant};

fn open(kind: &str, place: &str) -> Assets {
    let root = std::env::temp_dir().join(format!("skald_scenes_{place}"));
    let game = root.join("games").join(kind);
    if !game.exists() {
        skald_start::create(&game, kind, skald_start::kind(kind).unwrap()).unwrap();
        let font = root.join("cache/cooked/font.json");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(font, r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
    }
    bring_packages(&game);
    let mut a = Assets::open(&Workspace::flat(root), kind).unwrap();
    let models = a.all_models().unwrap();
    a.load_infos(&models).unwrap();
    a
}
fn bring_packages(game: &Path) {
    let info: toml::Table = toml::from_str(&std::fs::read_to_string(game.join("game.toml")).unwrap()).unwrap();
    let Some(needs) = info.get("packages").and_then(|p| p.as_table()) else { return };
    for name in needs.keys() {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages").join(name);
        assert!(from.is_dir(), "packages/{name} is missing. Run: python scripts/packages.py");
        copy(&from, &game.join("packages").join(name));
    }
}
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().map(|e| e.unwrap().path()) {
        let to = to.join(e.file_name().unwrap());
        match e.is_dir() {
            true => copy(&e, &to),
            false => drop(std::fs::copy(&e, to).unwrap()),
        }
    }
}
fn step(g: &mut Game, a: &Assets) {
    g.tick(a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap();
}
fn change(g: &mut Game, a: &Assets, scene: &str) -> (f32, Vec<Part>) {
    g.eval(&format!("world:load('{scene}')")).unwrap();
    skald_work::begin(Clock::default());
    step(g, a);
    let parts = skald_work::end();
    (parts[0].ms, parts)
}

#[test]
fn a_change_of_scene_compiles_nothing_twice() {
    let a = open("rpg2d", "twice");
    let mut g = Game::new(&a, "start", Default::default()).unwrap();
    step(&mut g, &a);
    change(&mut g, &a, "vault");
    step(&mut g, &a);
    let ((), all) = tally::during(|| {
        change(&mut g, &a, "start");
        change(&mut g, &a, "vault");
    });
    assert_eq!(all.get("script compiled"), None, "{all:?}");
    assert_eq!(g.world.borrow().scene_name, "vault");
}

#[test]
fn a_change_of_scene_lays_no_track_twice() {
    let a = open("racing", "track");
    let _ = std::fs::remove_file(a.game.join("surfaces.toml"));
    let model = "track_loop";
    let mut g = Game::new(&a, "start", Default::default()).unwrap();
    step(&mut g, &a);
    let laid = |g: &Game| {
        let w = g.world.borrow();
        let track = w.garage.as_ref().and_then(|g| g.track.clone()).unwrap();
        (track, w.phys.meshes[model].tri.clone().unwrap())
    };
    let old = laid(&g);
    let ((), all) = tally::during(|| {
        change(&mut g, &a, "start");
    });
    let new = laid(&g);
    assert_eq!(all.get("track laid out"), None, "{all:?}");
    assert!(Arc::ptr_eq(&old.0, &new.0) && Arc::ptr_eq(&old.1, &new.1));
    std::fs::write(a.game.join("surfaces.toml"), "[asphalt]\ngrip = 0.5\n").unwrap();
    let ((), all) = tally::during(|| {
        change(&mut g, &a, "start");
    });
    assert_eq!(all.get("track laid out"), Some(&1), "{all:?}");
}

const WORK: &str = r#"
local M, men, seed = {}, {}, 7
local function rand(a, b)
    seed = (seed * 16807) % 2147483647
    return a + (b - a) * seed / 2147483647
end
for k = 1, COUNT do men[k] = { at = vector.create(rand(-40, 40), 0, rand(-40, 40)), v = vector.zero, hp = 100, id = k } end
local function push(m)
    local sum, near = vector.zero, 0
    for _, o in men do
        local d = m.at - o.at
        local l = vector.magnitude(d)
        if l > 0 and l < 6 then
            sum += d / (l * l)
            near += 1
        end
    end
    return sum, near
end
local function choose(m)
    local best, score = nil, -math.huge
    for k = 1, 12 do
        local a = k / 12 * math.pi * 2
        local to = m.at + vector.create(math.cos(a), 0, math.sin(a)) * 3
        local s = -vector.magnitude(to) + math.noise(to.x * 0.1, to.z * 0.1) * 4 - m.hp * 0.01
        if s > score then best, score = to, s end
    end
    return best
end
local function order()
    local list = table.clone(men)
    table.sort(list, function(a, b) return if a.hp == b.hp then a.id < b.id else a.hp < b.hp end)
    return list
end
local function say(m) return string.format("%d:%d", m.id, m.hp // 1) end
function M.step()
    for _, m in men do
        local away, near = push(m)
        m.v = m.v * 0.9 + (choose(m) - m.at) * 0.02 + away * 0.05
        m.hp = if near > 5 then math.max(m.hp - 0.1, 1) else math.min(m.hp + 0.05, 100)
    end
    for _, m in men do m.at += m.v * 0.016 end
    local text = {}
    for k, m in order() do
        if k <= 20 then table.insert(text, say(m)) end
    end
    M.text = table.concat(text, " ")
    return men[1].at.x
end
return M
"#;

#[test]
#[ignore = "measures, run it alone"]
fn how_fast_much_script_runs() {
    let how = std::env::var("SKALD_JIT").unwrap_or("hot".into());
    for (name, files, count) in [("one", 1, 200), ("many", 40, 24)] {
        let a = open("empty", name);
        for k in 0..files {
            let text = WORK.replace("COUNT", &count.to_string());
            std::fs::write(a.game.join(format!("scripts/work{k}.luau")), text).unwrap();
        }
        let first = Instant::now();
        let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
        g.eval(&format!("for k = 0, {} do require('work' .. k) end", files - 1)).unwrap();
        let first = first.elapsed().as_secs_f32() * 1e3;
        let code = format!("local s = 0 for k = 0, {} do s += require('work' .. k).step() end return s", files - 1);
        let (mut each, mut last) = (vec![], String::new());
        for _ in 0..900 {
            let at = Instant::now();
            last = g.eval(&code).unwrap();
            step(&mut g, &a);
            each.push(at.elapsed().as_secs_f32() * 1e3);
        }
        let mean = |e: &[f32]| e.iter().sum::<f32>() / e.len() as f32;
        let (begin, end) = (mean(&each[..60]), mean(&each[600..]));
        println!("MEASURED {how} script {name} first {first:.1} begin {begin:.2} later {end:.2} result {last}");
    }
}

#[test]
#[ignore = "measures, run it alone"]
fn how_long_a_change_of_scene_takes() {
    let how = std::env::var("SKALD_JIT").unwrap_or("hot".into());
    let mut sum = [0.0; 4];
    for k in skald_start::KINDS.iter() {
        let a = open(k.name, "time");
        let first = Instant::now();
        let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
        let first = first.elapsed().as_secs_f32() * 1e3;
        (0..5).for_each(|_| step(&mut g, &a));
        let mut best = (f32::MAX, vec![], 0.0);
        for _ in 0..5 {
            let new = change(&mut g, &a, &a.info.start.clone());
            let at = Instant::now();
            step(&mut g, &a);
            let next = at.elapsed().as_secs_f32() * 1e3;
            (0..5).for_each(|_| step(&mut g, &a));
            if new.0 < best.0 {
                best = (new.0, new.1, next);
            }
        }
        let mut each: Vec<f32> = vec![];
        for _ in 0..600 {
            let at = Instant::now();
            step(&mut g, &a);
            each.push(at.elapsed().as_secs_f32() * 1e3);
        }
        let mean = each.iter().sum::<f32>() / each.len() as f32;
        each.sort_by(f32::total_cmp);
        let worst = each[each.len() - 2];
        for (s, v) in sum.iter_mut().zip([first, best.0, mean, worst]) {
            *s += v;
        }
        println!(
            "MEASURED {how} {} first {first:.1} change {:.1} next {:.1} step {mean:.2} worst {worst:.1}",
            k.name, best.0, best.2
        );
        let mut own = BTreeMap::new();
        best.1.iter().for_each(|p| *own.entry(p.name).or_insert(0.0) += p.own_ms);
        let mut own: Vec<_> = own.into_iter().filter(|p| p.1 > 0.3).collect();
        own.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("PARTS {how} {} {own:.1?}", k.name);
    }
    println!("MEASURED {how} all first {:.0} change {:.0} step {:.2} worst {:.0}", sum[0], sum[1], sum[2], sum[3]);
}
