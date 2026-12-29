mod support;

use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{assets::Assets, files::Workspace, script::Game, world::Entity};
use std::{
    collections::{BTreeSet, HashSet},
    fmt::Write,
};
use support::{game, place, run};

const LAND: &str =
    "size = 512\nseed = 4\nbase = 5\n[[ground]]\nname = \"meadow\"\nmaterial = {}\n[[biome]]\nfile = \"wood\"\n";
const WOOD: &str = r#"
[[plant]]
name = "fir"
models = ["fir"]
spacing = 5
share = 0.8
scale = [0.7, 1.4]
collide = 0.3
far = 2000
[[plant]]
name = "fern"
models = ["fern"]
spacing = 1.6
of = "fir"
within = [0.5, 4]
far = 60
[[plant]]
name = "stone"
models = ["stone"]
spacing = 3
shy = { fir = 1 }
far = 150
"#;
const GAME: &str = "title = \"t\"\nstart = \"s\"\npreload = [\"house\", \"hall\"]\n";
const HOUSE: Vec3 = Vec3::new(5.0, 3.0, 4.0);
const HALL: Vec3 = Vec3::new(65.0, 5.0, 20.0);
const HOUSES: usize = 300;

fn block(half: Vec3) -> RawMesh {
    let mut m = RawMesh { materials: vec!["stone".into()], ..Default::default() };
    for k in 0..6 {
        let (a, s) = (k / 2, if k % 2 == 0 { 1.0 } else { -1.0 });
        let n = Vec3::AXES[a] * s;
        let (u, v) = (Vec3::AXES[(a + 1) % 3], Vec3::AXES[(a + 2) % 3] * s);
        let i = m.vertices.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = half * (n + u * x + v * y) + half * Vec3::Y;
            m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(n), ..Default::default() });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        m.tri_material.extend([0, 0]);
    }
    m
}
fn town() -> String {
    let mut out = String::from("land = \"l\"\n");
    for k in 0..HOUSES {
        let at = Vec2::new((k as f32 * 0.618_034).fract(), (k as f32 * 0.754_878).fract()) * 460.0 - 230.0;
        let y = if k % 10 == 0 { 9.0 } else { 4.5 + (k % 3) as f32 * 0.5 };
        let (x, z, yaw) = (at.x, at.y, k * 37 % 360);
        let [a, b, c] = HOUSE.to_array();
        writeln!(
            out,
            "[[entity]]\nname = \"h{k}\"\nmodel = \"house\"\npos = [{x}, {y}, {z}]\nrot = [{yaw}, 0, 0]\n\
             collider = {{ shape = \"box\", size = [{a}, {b}, {c}], offset = [0, {b}, 0] }}"
        )
        .unwrap();
    }
    out
}
fn world(name: &str, scene: &str) -> (Assets, Game) {
    let files = [
        ("game.toml", GAME),
        ("lands/l.toml", LAND),
        ("biomes/wood.toml", WOOD),
        ("scenes/s.toml", scene),
        ("scripts/s.luau", ""),
    ];
    drop(game(name, &files));
    let own = place(name).join("games/t");
    std::fs::create_dir_all(own.join("models")).unwrap();
    let models =
        [("house", HOUSE), ("hall", HALL), ("fir", Vec3::ONE), ("fern", Vec3::splat(0.2)), ("stone", Vec3::splat(0.4))];
    models.iter().for_each(|(n, half)| block(*half).save(&own.join(format!("models/{n}.skraw"))).unwrap());
    std::fs::write(own.join("breakables.toml"), "[house]\npieces = 20\n").unwrap();
    let mut a = Assets::open(&Workspace::flat(place(name)), "t").unwrap();
    let all = a.all_models().unwrap();
    a.load_infos(&all).unwrap();
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn missing(g: &Game) -> BTreeSet<u64> {
    let w = g.world.borrow();
    let s = w.scape.as_ref().unwrap();
    let (land, half) = (&s.country.land, Vec2::splat(256.0));
    let all = s.country.flora.plants(land, -half, half, 0.0, &HashSet::new());
    all.iter().filter(|p| !s.grows(p)).map(|p| p.id).collect()
}
fn searched(g: &Game) -> BTreeSet<u64> {
    let w = g.world.borrow();
    let s = w.scape.as_ref().unwrap();
    let (land, flora) = (&s.country.land, &s.country.flora);
    let around = |e: &Entity| {
        let (mid, right) = (e.pos + e.rot * (Vec3::Y * HOUSE.y), (e.rot * Vec3::X).xz().normalize());
        let y = w.ground(mid.x, mid.z);
        if mid.y - HOUSE.y >= y + 1.5 || mid.y + HOUSE.y <= y + 0.5 {
            return vec![];
        }
        let near = (0..flora.kinds.len()).flat_map(|k| {
            let r = right.abs() * HOUSE.x + right.perp().abs() * HOUSE.z + flora.widest(k);
            let own = |o: &skald_land::flora::Kind| std::ptr::eq(o, &flora.kinds[k]);
            flora.some(land, mid.xz() - r, mid.xz() + r, &own, &HashSet::new())
        });
        let hit = |p: &skald_land::Plant| {
            let d = p.pos.xz() - mid.xz();
            let own = Vec2::new(d.dot(right), d.dot(right.perp()));
            (own.abs() - HOUSE.xz()).max(Vec2::ZERO).length() < flora.crown(p)
        };
        near.filter(hit).map(|p| p.id).collect::<Vec<_>>()
    };
    let stands = |e: &&Entity| e.model == "house" && e.body.as_ref().is_some_and(|b| b.on);
    w.entities.iter().filter(stands).flat_map(around).collect()
}

#[test]
fn a_town_clears_the_same_plants_as_a_search_around_every_house() {
    let (a, mut g) = world("yards_town", &town());
    let first = missing(&g);
    assert!(first.len() > 1000, "{} plants are missing", first.len());
    assert_eq!(first, searched(&g), "at the start");
    run(&mut g, &a, 5);
    assert_eq!(first, missing(&g), "nothing has moved");

    g.eval("world:find('h1').pos = v3(200, 5, 200); world:find('h2').yaw = 45").unwrap();
    run(&mut g, &a, 60);
    let moved = missing(&g);
    assert!(moved != first && moved == searched(&g), "a house has moved, another one has turned");

    g.eval("for k = 3, 40 do world:find('h' .. k):remove() end").unwrap();
    run(&mut g, &a, 60);
    let fewer = missing(&g);
    assert!(fewer.is_subset(&moved) && fewer.len() + 100 < moved.len() && fewer == searched(&g), "houses have gone");

    g.eval("world:find('h41'):crumble()").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(g.eval("return world:find('h41').broken").unwrap(), "true");
    assert_eq!(missing(&g), fewer, "nothing grows through the rubble");
    g.eval("world:find('h41'):remove()").unwrap();
    run(&mut g, &a, 60);
    let last = missing(&g);
    assert!(last.len() < fewer.len() && last == searched(&g), "the rubble has gone");
}
#[test]
fn plants_come_back_when_the_rubble_has_faded() {
    let (a, mut g) = world("yards_faded", &format!("{}[physics]\ndebris = 0\n", town()));
    let first = missing(&g);
    g.eval("world:find('h41'):crumble()").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(missing(&g), first, "the rubble still lies there");
    run(&mut g, &a, 600);
    assert_eq!(g.eval("return world:find('h41').broken").unwrap(), "true");
    let last = missing(&g);
    assert!(last.len() < first.len() && last == searched(&g), "{} of {} are missing", last.len(), first.len());
}
#[test]
fn a_house_that_keeps_moving_changes_nothing_until_it_rests() {
    let (a, mut g) = world("yards_moving", &town());
    let first = missing(&g);
    for k in 0..50 {
        g.eval(&format!("world:find('h1').pos = v3({k}, 5, 200)")).unwrap();
        run(&mut g, &a, 1);
        assert!(k % 10 != 9 || missing(&g) == first, "after {k} steps");
    }
    run(&mut g, &a, 30);
    assert!(missing(&g) != first && missing(&g) == searched(&g));
}
#[test]
fn a_hall_of_130_metres_clears_its_ground() {
    let hall = "land = \"l\"\n[[entity]]\nname = \"hall\"\nmodel = \"hall\"\npos = [10, 5, -20]\nrot = [30, 0, 0]\n\
                collider = { shape = \"box\", size = [65, 5, 20], offset = [0, 5, 0] }\n";
    let (_, g) = world("yards_hall", hall);
    let gone = missing(&g);
    let w = g.world.borrow();
    let s = w.scape.as_ref().unwrap();
    let all = s.country.flora.plants(&s.country.land, Vec2::splat(-256.0), Vec2::splat(256.0), 0.0, &HashSet::new());
    let turn = Quat::from_rotation_y(-30f32.to_radians());
    let mut inside = 0;
    for p in &all {
        let own = (turn * (p.pos - Vec3::new(10.0, 5.0, -20.0))).xz().abs();
        let away = (own - HALL.xz()).max(Vec2::ZERO).length();
        inside += u32::from(away == 0.0);
        assert!(away > 0.0 || gone.contains(&p.id), "a plant stands {own} from the middle of the hall");
        assert!(away < 8.0 || !gone.contains(&p.id), "a plant {away} m from the hall is missing");
    }
    assert!(inside > 200, "{inside} plants would stand in the hall");
}
