use super::{Body, Space, shape};
use crate::see::{
    find::{
        Finding, Ground,
        cross::overlaps,
        floor::floor,
        stand::{figures, floats},
    },
    walk::{Walk, Walker},
};
use glam::{Mat4, Vec3};
use skald_asset::{Bone, MeshInfo};
use skald_core::{
    assets::Assets,
    files::Workspace,
    input::Input,
    scene::{ColliderDesc, EntityDesc, SceneDesc},
    world::World,
};
use std::{collections::BTreeSet, path::PathBuf, sync::Arc};

const SPINE: [(&str, &str, f32); 5] = [
    ("hips", "", 0.96),
    ("spine", "hips", 0.12),
    ("chest", "spine", 0.18),
    ("neck", "chest", 0.24),
    ("head", "neck", 0.1),
];
const LIMBS: [(&str, &str, [f32; 3]); 8] = [
    ("clav", "chest", [0.03, 0.18, 0.0]),
    ("arm", "clav", [0.15, 0.0, 0.0]),
    ("fore", "arm", [0.18, -0.23, 0.0]),
    ("hand", "fore", [0.16, -0.21, 0.0]),
    ("fingers", "hand", [0.05, -0.07, 0.0]),
    ("leg", "hips", [0.1, -0.03, 0.0]),
    ("shin", "leg", [0.0, -0.43, 0.0]),
    ("foot", "shin", [0.0, -0.41, 0.02]),
];
const MAN: &str = "model = \"man\"\nanims = \"a\"\nidle = \"still\"\nradius = 0.3\nheight = 1.8\n";
const STILL: &str = "[still]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";

fn bones() -> Vec<Bone> {
    let mut all: Vec<(String, String, Vec3)> =
        SPINE.iter().map(|(name, up, y)| (name.to_string(), up.to_string(), Vec3::Y * *y)).collect();
    for (side, x) in [("l", -1.0), ("r", 1.0)] {
        for (name, up, at) in LIMBS {
            let up = if ["chest", "hips"].contains(&up) { up.to_string() } else { format!("{up}_{side}") };
            all.push((format!("{name}_{side}"), up, Vec3::from(at) * Vec3::new(x, 1.0, 1.0)));
        }
    }
    let find = |name: &str| all.iter().position(|b| b.0 == name).map_or(-1, |i| i as i32);
    all.iter()
        .map(|(n, up, pos)| Bone { name: n.clone(), parent: find(up), pos: *pos, rot: Default::default() })
        .collect()
}
fn body(id: u32, at: Vec3, size: f32, material: &str) -> Body {
    let mut shape = shape::tests::cube(0.5);
    shape.materials = vec![material.into()];
    Body::new(id, Arc::new(shape), Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size)))
}

struct Yard {
    dir: PathBuf,
    w: World,
    folder: u32,
    cart: u32,
}
impl Drop for Yard {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}
impl Yard {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-carried-{name}-{}", std::process::id()));
        let files = [
            ("games/t/game.toml", "title = \"t\"\nstart = \"s\"\n"),
            ("games/t/materials.toml", ""),
            ("games/t/characters/man.toml", MAN),
            ("games/t/anims/a.toml", STILL),
            ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
        ];
        for (f, t) in files {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), t).unwrap();
        }
        let mut a = Assets::open(&Workspace::flat(dir.clone()), "t").unwrap();
        a.models.insert("man".into(), Arc::new(MeshInfo { bones: bones(), ..Default::default() }));
        let mut w = World::new(&a, "s", SceneDesc::default(), 7).unwrap();
        let block = |half: [f32; 3]| ColliderDesc { shape: "box".into(), size: half.to_vec(), ..Default::default() };
        let ground = EntityDesc { pos: Vec3::NEG_Y, collider: Some(block([20.0, 1.0, 20.0])), ..Default::default() };
        w.spawn(&ground).unwrap();
        let cart = EntityDesc { pos: Vec3::X * 60.0, mass: 5.0, collider: Some(block([0.5; 3])), ..Default::default() };
        let cart = w.spawn(&cart).unwrap();
        let folder = w.spawn(&EntityDesc { name: "folder".into(), ..Default::default() }).unwrap();
        w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
        w.step();
        Self { dir, w, folder, cart }
    }
    fn thing(&mut self, name: &str, pos: Vec3) -> u32 {
        self.w.spawn(&EntityDesc { name: name.into(), pos, ..Default::default() }).unwrap()
    }
    fn found(&self, all: Vec<Body>, rule: impl Fn(&Ground) -> Vec<Finding>) -> Vec<(&'static str, u32)> {
        let space = Space::of(all, None);
        let g = Ground { w: &self.w, space: &space, moving: &BTreeSet::new() };
        rule(&g).iter().map(|f| (f.kind, f.thing)).collect()
    }
    fn hang(&mut self, id: u32, up: u32) {
        self.w.hang_in_place(id, Some(up)).unwrap();
    }
}

#[test]
fn what_floats_in_a_folder_is_reported_and_what_is_carried_is_not() {
    let mut y = Yard::new("floats");
    let at = Vec3::Y * 4.0;
    let lamp = y.thing("lamp", at);
    y.hang(lamp, y.folder);
    assert_eq!(y.found(vec![body(lamp, at, 1.0, "tin")], floats), [("floats", lamp)]);
    y.hang(lamp, y.cart);
    assert!(y.found(vec![body(lamp, at, 1.0, "tin")], floats).is_empty());
}
#[test]
fn what_sticks_in_a_wall_is_reported_from_a_folder_and_not_from_a_cart() {
    let mut y = Yard::new("overlaps");
    let at = Vec3::Y * 2.0;
    let (wall, lamp) = (y.thing("wall", at), y.thing("lamp", at));
    let all = || vec![body(wall, at, 4.0, "stone"), body(lamp, at, 1.0, "tin")];
    y.hang(lamp, y.folder);
    assert_eq!(y.found(all(), overlaps), [("overlaps", lamp)]);
    y.hang(lamp, y.cart);
    assert!(y.found(all(), overlaps).is_empty());
}
#[test]
fn what_one_walks_through_is_reported_from_a_folder_and_not_from_a_cart() {
    let mut y = Yard::new("floor");
    let at = Vec3::X * 2.0;
    let rock = y.thing("rock", at);
    let walk = Walk::new(&y.w, Walker::default(), Vec3::ZERO, 5.0);
    let rule = |g: &Ground| floor(g, &walk, 5.0).into_iter().filter(|f| f.kind == "no_collider").collect::<Vec<_>>();
    y.hang(rock, y.folder);
    assert_eq!(y.found(vec![body(rock, at, 2.0, "stone")], rule), [("no_collider", rock)]);
    y.hang(rock, y.cart);
    assert!(y.found(vec![body(rock, at, 2.0, "stone")], rule).is_empty());
}
#[test]
fn a_figure_in_a_folder_has_to_stand_and_one_that_is_attached_does_not() {
    let mut y = Yard::new("figures");
    let man = EntityDesc { name: "man".into(), character: Some("man".into()), pos: Vec3::Y, ..Default::default() };
    let man = y.w.spawn(&man).unwrap();
    for up in [y.folder, y.cart] {
        y.hang(man, up);
        assert_eq!(y.found(vec![], figures), [("floats", man)]);
    }
    y.w.hang_on(man, y.cart, None, Vec3::Y, Vec3::ZERO).unwrap();
    assert!(y.found(vec![], figures).is_empty());
}
