use super::*;
use crate::{
    assets::Assets,
    net::{
        FINE,
        cells::{F, value},
        rules::Rules,
        stage::Name,
    },
    scene::{EntityDesc, SceneDesc},
    world::AttachTo,
};
use glam::Vec3;
use skald_net::share::{Birth, Mirror, Shelf, View};
use std::sync::Arc;

struct Guest {
    w: World,
    stage: Stage,
    rules: Arc<Rules>,
    ids: Vec<u32>,
}
impl Guest {
    fn new() -> Self {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let d = EntityDesc { tags: vec!["part".into()], pos: Vec3::Y, ..Default::default() };
        let ids: Vec<u32> = (0..3).map(|_| w.spawn(&d).unwrap()).collect();
        let rules = Arc::new(Rules::parse("[thing.part]\nmatch = \"tag:part\"").unwrap());
        let mut stage = Stage::new(&rules, &mut w, false);
        for (net, id) in ids.iter().enumerate() {
            stage.enter(*id, net as u16, 0, Birth::Scene(*id), Vec3::ZERO);
        }
        Self { w, stage, rules, ids }
    }
    fn hear(&mut self, ent: u32, link: Link, up: Option<Name>) -> Hold {
        let tie = Tie::of((link, link.parent.is_some()), None, |_| up);
        let mut shelf = Shelf::new(self.rules.plans.clone(), FINE);
        let net = shelf.add(0, Birth::Scene(ent)).unwrap();
        let (plan, sort) = (&self.rules.plans[0], &self.rules.sorts[0]);
        let mut cells = plan.blank();
        for f in F::ALL {
            let Some(at) = sort.parts[f as usize].map(|k| &plan.fields[k]) else { continue };
            if let Some(v) = value(f, self.w.get(ent).unwrap(), &tie, (Vec3::ZERO, 0), 0.0, &|_| None) {
                let _ = at.kind.pack(&v, &mut shelf.texts, &mut cells[at.span()]);
            }
        }
        shelf.put(net, &cells);
        let mut mirror = Mirror::new(self.rules.plans.clone(), FINE);
        for (_, data) in View::new(0).pack(&shelf, Vec3::ZERO, &[], 4000) {
            mirror.read(&data).unwrap();
        }
        let copy = mirror.get(net).unwrap();
        let span = copy.at(1e9, FINE).unwrap();
        let hold =
            hang(&mut self.w, &self.stage, ent, &Seen { mirror: &mirror, copy, span: &span, parts: &sort.parts });
        keep_sound(&mut self.w, &self.stage);
        assert!(self.w.entities.iter().all(|e| is_sound(e.world_place())));
        hold
    }
}
fn below(local: Place, socket: AttachTo) -> Link {
    Link { parent: Some(77), local, socket, active: true }
}
fn plain(pos: Vec3) -> Link {
    below(Place::at(pos), AttachTo::Root)
}

#[test]
fn a_child_waits_for_its_parent_and_then_hangs_at_its_place() {
    let mut g = Guest::new();
    let [a, b, _] = g.ids[..] else { panic!() };
    assert_eq!(g.hear(b, plain(Vec3::X), Some(Name::Net(9))), Hold::Waits);
    assert!(!g.w.get(b).unwrap().is_child());
    g.stage.enter(a, 9, 0, Birth::Scene(a), Vec3::ZERO);
    assert_eq!(g.hear(b, plain(Vec3::X), Some(Name::Net(9))), Hold::Carried);
    assert_eq!(g.w.tree.parent(b), Some(a));
    assert!(g.w.get(b).unwrap().pos.abs_diff_eq(Vec3::new(1.0, 1.0, 0.0), 1e-3));
    let off = Link { active: false, ..plain(Vec3::X) };
    g.hear(b, off, Some(Name::Net(9)));
    assert!(g.w.get(b).unwrap().is_off());
    assert_eq!(g.hear(b, Link::default(), None), Hold::Free);
    assert!(!g.w.get(b).unwrap().is_child() && !g.w.get(b).unwrap().is_off());
}
#[test]
fn what_makes_no_sense_changes_nothing() {
    let mut g = Guest::new();
    let [a, b, c] = g.ids[..] else { panic!() };
    g.hear(b, plain(Vec3::X), Some(Name::Scene(a)));
    g.hear(c, plain(Vec3::X), Some(Name::Scene(b)));
    let tree = |g: &Guest| [a, b, c].map(|id| g.w.tree.parent(id));
    let good = [None, Some(a), Some(b)];
    assert_eq!(tree(&g), good);
    g.hear(a, plain(Vec3::X), Some(Name::Scene(c)));
    g.hear(b, plain(Vec3::X), Some(Name::Scene(b)));
    for missing in [Name::Scene(4000), Name::Scene(u32::MAX), Name::Scene(1 << 31 | 3 << 20 | 5), Name::Net(65_534)] {
        assert_eq!(g.hear(b, plain(Vec3::X), Some(missing)), Hold::Waits, "{missing:?}");
    }
    assert_eq!(tree(&g), good);
    for socket in [AttachTo::Hand(1), AttachTo::Bone(900), AttachTo::Fixed] {
        g.hear(c, below(Place::at(Vec3::X), socket), Some(Name::Scene(b)));
    }
    for size in [Vec3::ZERO, Vec3::splat(-1.0), Vec3::splat(2e6)] {
        for id in [b, c] {
            let up = if id == b { a } else { b };
            let local = Place { pos: Vec3::splat(8e6), scale: size, ..Place::default() };
            g.hear(id, below(local, AttachTo::Root), Some(Name::Scene(up)));
        }
    }
}
#[test]
fn a_child_outlives_a_parent_that_only_leaves_the_sight_of_this_guest() {
    let mut g = Guest::new();
    let [a, b, _] = g.ids[..] else { panic!() };
    g.hear(b, plain(Vec3::X), Some(Name::Scene(a)));
    spare(&mut g.w, &g.stage, a);
    g.w.remove(a);
    assert!(g.w.get(b).is_some_and(|e| !e.is_child()));
}
