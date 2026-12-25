use super::*;
use crate::{
    assets::Assets,
    net::cells::{Seen, Way},
    scene::{SceneDesc, object::Place},
    world::AttachTo,
};
use skald_net::share::{Mirror, View};

const NET: &str = "[thing.part]\nmatch = \"tag:part\"\n[thing.folder]\nmatch = \"name:folder\"";
const COUNT: usize = 40;
const LEVELS: usize = 3;

struct Line {
    w: World,
    stage: Stage,
    view: View,
    mirror: Mirror,
    parts: Vec<u32>,
    folder: u32,
}
impl Line {
    fn new(below: bool) -> Self {
        let one = |k: usize| EntityDesc {
            name: format!("part{k}"),
            pos: Vec3::new(k as f32, 0.5, 0.25),
            tags: vec!["part".into()],
            ..Default::default()
        };
        let folder = EntityDesc { name: "folder".into(), ..Default::default() };
        let scene =
            SceneDesc { entity: [folder].into_iter().chain((0..COUNT).map(one)).collect(), ..Default::default() };
        let mut w = World::new(&Assets::bare(), "bare", scene, 7).unwrap();
        let folder = w.find("folder").unwrap();
        let parts: Vec<u32> = (0..COUNT).map(|k| w.find(&format!("part{k}")).unwrap()).collect();
        for (k, id) in parts.iter().enumerate().filter(|_| below) {
            let up = if k % LEVELS == 0 { folder } else { parts[k - 1] };
            w.hang_in_place(*id, Some(up)).unwrap();
        }
        w.settle();
        let born = w.entities.iter().map(|e| (e.id, e.name.clone())).collect();
        w.watch("bare", born);
        let rules = Arc::new(Rules::parse(NET).unwrap());
        let stage = Stage::new(&rules, &mut w, true);
        assert_eq!(stage.live.len(), COUNT + 1);
        let (view, mirror) = (View::new(0), Mirror::new(rules.plans.clone(), FINE));
        Self { w, stage, view, mirror, parts, folder }
    }
    fn run(&mut self, steps: usize, mut each: impl FnMut(&mut World, usize)) -> usize {
        let mut bytes = 0;
        for k in 0..steps {
            each(&mut self.w, k);
            self.w.settle();
            self.stage.secs += 1.0 / 30.0;
            self.stage.collect(&self.w, &[]);
            for (tag, data) in self.view.pack(&self.stage.shelf, Vec3::ZERO, &[], 60_000) {
                bytes += data.len();
                self.mirror.read(&data).unwrap();
                self.view.fate(tag, true);
            }
        }
        bytes
    }
}

#[test]
fn what_rests_in_a_folder_costs_no_more_than_at_the_top() {
    let (mut top, mut below) = (Line::new(false), Line::new(true));
    let first = [&mut top, &mut below].map(|l| l.run(10, |_, _| {}));
    let rest = [&mut top, &mut below].map(|l| l.run(120, |_, _| {}));
    println!("{COUNT} things, top and folder: {first:?} bytes to begin with, {rest:?} bytes in 120 steps of rest");
    assert!(first[1] <= first[0], "{first:?}");
    assert_eq!(rest[1], rest[0]);
    assert_eq!(below.mirror.alive().count(), COUNT + 2);
}
#[test]
fn a_folder_that_moves_costs_what_one_thing_costs() {
    let (mut top, mut below) = (Line::new(false), Line::new(true));
    for l in [&mut top, &mut below] {
        l.run(10, |_, _| {});
    }
    let step = |k: usize| Vec3::new((k as f32 * 0.7).sin(), 0.0, (k as f32 * 0.4).cos());
    let (folder, parts) = (below.folder, top.parts.clone());
    let one = below.run(60, |w, k| w.get_mut(folder).unwrap().pos += step(k));
    let all = top.run(60, |w, k| parts.iter().for_each(|id| w.get_mut(*id).unwrap().pos += step(k)));
    let empty = below.run(60, |_, _| {});
    println!("60 steps, a folder of {COUNT} moves: {one} bytes, each by itself: {all} bytes");
    assert!(one > empty && one * 10 < all, "{one} against {all}, {empty} at rest");
}
#[test]
fn a_child_that_moves_in_its_folder_costs_about_as_much_as_at_the_top() {
    let (mut top, mut below) = (Line::new(false), Line::new(true));
    for l in [&mut top, &mut below] {
        l.run(10, |_, _| {});
    }
    let last = top.parts[COUNT - 1];
    let step = |k: usize| Vec3::new((k as f32 * 0.7).sin(), 0.0, (k as f32 * 0.4).cos());
    let free = top.run(60, |w, k| w.get_mut(last).unwrap().pos += step(k));
    let hung = below.run(60, |w, k| {
        let local = w.tree.link(last).local;
        w.place_locally(last, Place { pos: local.pos + step(k), ..local });
    });
    println!("60 steps, one thing moves: {free} bytes at the top, {hung} bytes in a folder");
    let calm = [&mut top, &mut below].map(|l| {
        l.run(5, |_, _| {});
        l.run(60, |_, _| {})
    });
    assert_eq!(calm[0], calm[1]);
    let [free, hung] = [free, hung].map(|bytes| bytes - calm[0]);
    assert!(free > 60 && hung > 60 && hung < free * 3 / 2, "{hung} against {free}");
}
#[test]
fn a_child_a_script_made_names_its_parent_also_if_that_came_later() {
    let mut l = Line::new(true);
    l.run(5, |_, _| {});
    let d = |name: &str, tag: &str| EntityDesc { name: name.into(), tags: vec![tag.into()], ..Default::default() };
    let [leaf, twig, ghost] =
        [("leaf", "part"), ("twig", "part"), ("ghost", "")].map(|(n, t)| l.w.spawn(&d(n, t)).unwrap());
    for (id, up) in [(leaf, twig), (twig, l.parts[0])] {
        l.w.hang_below(id, Some(up), Place::at(Vec3::Y), AttachTo::Root).unwrap();
    }
    let flag = l.w.spawn(&d("flag", "part")).unwrap();
    l.w.hang_below(flag, Some(ghost), Place::at(Vec3::Z), AttachTo::Root).unwrap();
    l.stage.adopt(&mut l.w);
    l.run(5, |_, _| {});
    let parts = l.stage.rules.sorts[l.stage.live[&leaf].sort].parts;
    let tie = |id: u32| {
        let c = l.mirror.get(l.stage.live[&id].net).unwrap();
        let span = c.at(1e9, FINE).unwrap();
        Seen { mirror: &l.mirror, copy: c, span: &span, parts: &parts }.tie().unwrap().way
    };
    assert_eq!(tie(leaf), Way::Below(Name::Net(l.stage.live[&twig].net)));
    assert_eq!(tie(twig), Way::Below(Name::Scene(l.parts[0])));
    assert_eq!((tie(flag), tie(l.parts[1])), (Way::Nowhere, Way::Home));
}
