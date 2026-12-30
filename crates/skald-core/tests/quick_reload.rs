mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, files::Workspace, script::Game};
use std::{collections::HashSet, sync::Arc};
use support::{game, place, run};

const SCENE: &str = "land = \"l\"\n[env]\nfog = 0.1\n[env.glare]\n[camera]\npos = [0, 9, 0]\n[[entity]]\n\
    name = \"box\"\npos = [8, 5.3, 8]\nmass = 9\ncollider = { shape = \"box\", size = [0.3, 0.3, 0.3] }\n";
const LAND: &str = "size = 256\nseed = 1\nbase = 5\n[[ground]]\nname = \"soil\"\nmaterial = {}\n\
    [[biome]]\nfile = \"wood\"\n";
const WOOD: &str = "[[plant]]\nname = \"pine\"\nmodels = [\"pine\"]\nspacing = 5\ncollide = 0.3\nfar = 900\n";
const TRUNKS: &str = "local all = {}
for x = -20, 36, 0.25 do for z = -20, 36, 0.25 do
    local h = world:ray(v3(x, 60, z), v3(0, -1, 0), 100)
    if h and h.plant then all[tostring(h.plant)] = true end
end end
local names = {}
for n in all do table.insert(names, n) end
table.sort(names)
return table.concat(names, ' ')";

fn begun(name: &str, script: &str) -> (Assets, Game) {
    let files =
        [("lands/l.toml", LAND), ("biomes/wood.toml", WOOD), ("scenes/s.toml", SCENE), ("scripts/s.luau", script)];
    let a = known(game(name, &files));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn known(mut a: Assets) -> Assets {
    for m in ["pine", "fir"] {
        a.models.insert(m.into(), Arc::new(MeshInfo::default()));
    }
    a
}
fn anew(name: &str) -> (Assets, Game) {
    let a = known(Assets::open(&Workspace::flat(place(name)), "t").unwrap());
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn write(name: &str, file: &str, text: impl AsRef<str>) {
    std::fs::write(place(name).join("games/t").join(file), text.as_ref()).unwrap();
}
fn env(g: &Game) -> (String, String, Vec<String>) {
    let mut w = g.world.borrow_mut();
    let things = w.entities.iter().map(|e| format!("{} {:?} {:?}", e.id, e.name, w.whence(e))).collect();
    (format!("{:?}", w.env()), format!("{:?}", w.kept(true).get("_here").map(|h| h["env"].clone())), things)
}
type Grown = (Vec<(u64, String)>, Vec<f32>, Vec<String>, Vec<String>, f32);
fn wood(g: &Game) -> Grown {
    let w = g.world.borrow();
    let c = &w.scape.as_ref().unwrap().country;
    let half = glam::Vec2::splat(128.0);
    let all = c.flora.plants(&c.land, -half, half, 0.0, &HashSet::new());
    let plants = all.iter().map(|p| (p.id, format!("{:?} {} {}", p.pos, p.scale, p.yaw))).collect();
    (plants, c.land.maps.cover.v.clone(), w.scene.grown.clone(), w.scene.firm.clone(), w.ground(3.0, 4.0))
}

#[test]
fn a_new_environment_goes_into_the_running_world() {
    let (a, mut g) = begun("quick_env", "");
    let renewed = |g: &Game| g.world.borrow_mut().renew_env(&a).unwrap();
    g.eval("world:env_pin('fog', 0.7)").unwrap();
    write("quick_env", "scenes/s.toml", SCENE.replace("0.1", "0.3"));
    let frames = g.replay.frames.len();
    assert!(renewed(&g));
    assert_eq!(env(&g), env(&anew("quick_env").1));
    assert_eq!((g.world.borrow().env().fog, g.replay.frames.len()), (0.3, frames));
    write("quick_env", "scenes/s.toml", SCENE.replace("0.1", "0.4"));
    assert!(renewed(&g), "a second time");
    assert_eq!(env(&g), env(&anew("quick_env").1));
    for other in [SCENE.replace("9, 0]", "8, 0]"), SCENE.replace("fog = 0.1", "fog = 0.1\nwind = 2")] {
        write("quick_env", "scenes/s.toml", other);
        assert!(!renewed(&g), "that needs a new world");
    }
    assert_eq!(g.world.borrow().env().fog, 0.4);
}
#[test]
fn a_script_that_asks_for_the_environment_needs_a_new_world() {
    for (k, script) in ["local f = world.env.fog", "world.env.fog = 0.5"].iter().enumerate() {
        let name = format!("quick_asked_{k}");
        let (a, g) = begun(&name, script);
        write(&name, "scenes/s.toml", SCENE.replace("0.1", "0.3"));
        assert!(!g.world.borrow_mut().renew_env(&a).unwrap(), "{script}");
    }
}
#[test]
fn new_plants_grow_in_the_running_world_as_after_a_fresh_start() {
    let (a, mut g) = begun("quick_wood", "");
    let old = (wood(&g), g.eval(TRUNKS).unwrap());
    assert!(!old.1.is_empty(), "there are trunks around the box");
    let more = WOOD.replace("spacing = 5", "spacing = 4").replace("[\"pine\"]", "[\"pine\", \"fir\"]");
    for text in [&more[..], "", WOOD] {
        write("quick_wood", "biomes/wood.toml", text);
        assert!(g.world.borrow_mut().replant(&a).unwrap());
        run(&mut g, &a, 1);
        let mut fresh = anew("quick_wood").1;
        assert!(wood(&g) == wood(&fresh), "the same plants");
        assert_eq!(g.eval(TRUNKS).unwrap(), fresh.eval(TRUNKS).unwrap());
        assert_eq!(wood(&g) == old.0, text == WOOD);
    }
    assert_eq!(a.land_reads().parsed, 1);
}
#[test]
fn what_hangs_on_the_plants_or_a_new_ground_needs_a_new_world() {
    let more = WOOD.replace("spacing = 5", "spacing = 4");
    let (a, g) = begun("quick_plants", "world:plants(v3(0, 5, 0), 20)");
    write("quick_plants", "biomes/wood.toml", &more);
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "a script has asked for plants");

    let (a, g) = begun("quick_ground", "");
    write("quick_ground", "biomes/wood.toml", &more);
    write("quick_ground", "lands/l.toml", LAND.replace("base = 5", "base = 6"));
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "another height");

    let shy = LAND
        .replace("[[biome]]", "[[ground]]\nname = \"moss\"\nmaterial = {}\nwhere = { cover = [0.5, 1] }\n[[biome]]");
    write("quick_ground", "lands/l.toml", &shy);
    write("quick_ground", "biomes/wood.toml", WOOD);
    let (a, g) = anew("quick_ground");
    write("quick_ground", "biomes/wood.toml", &more);
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "a ground that lies under trees");
}
#[test]
fn a_replay_that_is_stopped_tells_how_far_it_came() {
    let (a, g) = begun("quick_replay", "");
    let e = g.resimulate(&a, 5, std::time::Duration::ZERO).err().unwrap();
    let long = e.downcast_ref::<skald_core::script::TooLong>().unwrap();
    assert_eq!((long.frames, g.frames_to_replay()), (0, 5));
}
