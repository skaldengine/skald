use crate::{
    assets::Assets,
    scene::{SceneDesc, object::Place},
    world::{AttachTo, World},
};
use glam::{Mat4, Vec3};
use skald_render::{Instance, Still};
use std::collections::HashMap;

type Mesh = HashMap<String, u32>;
struct Luck(u32);
impl Luck {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as usize % n
    }
}
fn meshes(names: &[&str]) -> Mesh {
    names.iter().zip(3..).map(|(n, k)| (n.to_string(), k)).collect()
}
fn world(n: usize) -> World {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    (0..n).for_each(|i| _ = w.add("", ["road", "", "house", "late"][i % 4]));
    for k in (0..n).step_by(9) {
        w.entities[k].far = 50.0;
    }
    w
}
fn look(w: &World, mesh: &Mesh, moves: Option<u64>) -> (Vec<Instance>, Still) {
    let (all, still, _) = w.instances(mesh, &HashMap::new(), moves);
    (all, still)
}
fn text(all: &[Instance]) -> Vec<String> {
    all.iter().map(|i| format!("{i:?}")).collect()
}
fn kept(new: &Still, old: &Still) -> usize {
    (0..new.stamps.len()).filter(|k| new.is_same(old, *k)).count()
}
fn change(w: &mut World, luck: &mut Luck) {
    let n = w.entities.len();
    let k = luck.below(n);
    let id = w.entities[k].id;
    match luck.below(9) {
        0 => w.entities[k].pos += Vec3::X,
        1 => w.entities[k].visible ^= true,
        2 => w.remove(id),
        3 => _ = w.add("", "house"),
        4 => w.entities[k].dissolve = luck.below(3) as f32 * 0.5,
        5 => w.entities[k].far = luck.below(2) as f32 * 30.0,
        6 => {
            let up = w.entities[luck.below(n)].id;
            let _ = w.hang_below(id, Some(up).filter(|u| *u != id), Place::at(Vec3::Y), AttachTo::Root);
        }
        7 => w.scene.env.snow_cover = luck.below(4) as f32 * 0.25,
        _ => (w.entities[k].snow, w.entities[k].tint[0]) = (-1.0, 0.25),
    }
}

#[test]
fn what_was_kept_is_what_would_be_made_anew() {
    let (mut w, mut luck) = (world(300), Luck(5));
    let mut mesh = meshes(&["road", "house"]);
    let mut moves = 1;
    for turn in 0..400 {
        w.entities.begin();
        for _ in 0..luck.below(4) {
            change(&mut w, &mut luck);
        }
        if turn % 90 == 50 {
            let late = mesh.len() == 2;
            mesh = meshes(if late { &["late", "house", "road"] } else { &["house", "road"] });
            moves += 1;
        }
        if turn % 70 == 60 {
            w.entities.lent()[3].pos.z += 1.0;
        }
        w.settle();
        let (all, still) = look(&w, &mesh, Some(moves));
        assert_eq!(text(&all), text(&look(&w, &mesh, None).0), "picture {turn}");
        w.spare.give((all, still));
    }
}
#[test]
fn only_what_moves_is_made_anew() {
    let (mut w, mesh) = (world(400), meshes(&["road", "house"]));
    let mut before = Still::default();
    let mut turn = |w: &mut World| {
        w.entities.begin();
        w.entities[20].pos += Vec3::X;
        let (_, still) = look(w, &mesh, Some(1));
        let same = kept(&still, &before);
        before = still;
        (same, before.stamps.len())
    };
    turn(&mut w);
    turn(&mut w);
    let (same, all) = turn(&mut w);
    assert_eq!(same + 1, all);
    assert!(all > 170, "{all}");
    w.scene.env.snow_cover = 1.0;
    assert_eq!(turn(&mut w).0, 0, "fresh snow lies on everything");
}
#[test]
fn a_kept_thing_is_not_touched_at_all() {
    let (mut w, mesh) = (world(40), meshes(&["road", "house"]));
    (0..2).for_each(|_| w.entities.begin());
    let (mut all, still) = look(&w, &mesh, Some(1));
    all[2].prev = Mat4::ZERO;
    w.spare.give((all, still));
    assert_eq!(look(&w, &mesh, Some(1)).0[2].prev, Mat4::ZERO);
    assert_ne!(look(&w, &mesh, Some(1)).0[2].prev, Mat4::ZERO);
}
