use super::{heat::Flame, *};
use crate::{assets::Assets, scene::SceneDesc, world::NAMED};
use skald_asset::MeshInfo;

/// Kisten von einem Meter in einer Reihe, `gap` Meter Luft dazwischen
fn row(n: usize, gap: f32, burns: BurnDesc) -> World {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    w.scene.env.wind = 0.0;
    let half = Vec3::splat(0.5);
    let info = MeshInfo { min: -half, max: half, materials: vec!["wood".into()], ..Default::default() };
    w.models.insert("crate".into(), Arc::new(info));
    w.fires.learn(Arc::new(BTreeMap::from([("wood".to_string(), burns)])));
    for i in 0..n {
        let id = w.add(&format!("c{i}"), "crate");
        w.get_mut(id).unwrap().pos = Vec3::new(i as f32 * (1.0 + gap), 0.5, 0.0);
    }
    w
}
fn quick() -> BurnDesc {
    BurnDesc { after: 1.0, seconds: 6.0, spread: 0.5, ..Default::default() }
}
fn run(w: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        w.dt = 1.0 / 60.0;
        w.time += f64::from(w.dt);
        w.tend_fires();
    }
}
fn told(w: &World, what: &str) -> usize {
    w.events.iter().filter(|e| matches!(e, Event::Note { kind, .. } if *kind == what)).count()
}
fn id(w: &World, k: usize) -> u32 {
    w.find(&format!("c{k}")).unwrap()
}
#[test]
fn fire_runs_along_a_row_and_leaves_it_black() {
    let mut w = row(4, 0.2, quick());
    let first = id(&w, 0);
    assert!(w.ignite(first, None) && w.fires.lit() == 1);
    run(&mut w, 3.5);
    let lit = w.fires.lit();
    assert!((2..4).contains(&lit), "after a few seconds {lit} of 4 burn");
    run(&mut w, 60.0);
    assert_eq!((w.fires.lit(), told(&w, "ignite"), told(&w, "burnt")), (0, 4, 4));
    let e = w.get(first).unwrap();
    assert!(e.tint[0] < 0.25 && e.tint[3] == 1.0 && e.visible, "{:?}", e.tint);
    assert!(!w.ignite(first, None), "what is burnt does not burn again");
    w.set_burnt(first, 0.0);
    assert_eq!(w.get(first).unwrap().tint, [1.0, 1.0, 1.0, 0.0]);
    assert!(w.ignite(first, None));
}
#[test]
fn a_wide_gap_stops_it() {
    let mut w = row(2, 4.0, quick());
    let first = id(&w, 0);
    w.ignite(first, None);
    run(&mut w, 30.0);
    assert_eq!((told(&w, "ignite"), told(&w, "burnt")), (1, 1));
    assert!(w.fires.get(id(&w, 1)).is_none());
}
#[test]
fn hay_is_gone_afterwards_and_a_bucket_saves_it() {
    let mut w = row(2, 6.0, BurnDesc { away: true, ..quick() });
    let (a, b) = (id(&w, 0), id(&w, 1));
    (w.ignite(a, None), w.ignite(b, None));
    run(&mut w, 2.0);
    let at = w.get(b).unwrap().pos;
    assert_eq!(w.quench(at, 2.0, 5.0), 1);
    run(&mut w, 30.0);
    assert!(!w.get(a).unwrap().visible && w.get(b).unwrap().visible);
    let left = w.fires.get(b).unwrap();
    assert!(!left.lit && left.burnt > 0.0 && left.burnt < 0.5, "{left:?}");
    assert_eq!((told(&w, "doused"), told(&w, "burnt")), (1, 1));
}
#[test]
fn a_flash_only_warms_what_is_near_and_it_cools_down() {
    let mut w = row(2, 5.0, BurnDesc { after: 10.0, ..quick() });
    let first = w.get(id(&w, 0)).unwrap().pos;
    w.scorch(first, 2.0, 4.0);
    let warm = w.fires.get(id(&w, 0)).unwrap().heat;
    assert!((0.3..0.6).contains(&warm) && w.fires.list.len() == 1, "{warm}");
    w.quench(first, 2.0, -9.0);
    assert_eq!(w.fires.get(id(&w, 0)).unwrap().heat, warm, "water below nothing does not heat");
    run(&mut w, 20.0);
    assert!(w.fires.list.is_empty());
    w.scorch(first, 2.0, 40.0);
    assert_eq!(w.fires.lit(), 1);
}
#[test]
fn a_warm_thing_gets_back_the_colour_a_script_gave_it() {
    let mut w = row(1, 1.0, BurnDesc { after: 10.0, ..quick() });
    let one = id(&w, 0);
    let at = w.get(one).unwrap().pos;
    w.scorch(at, 2.0, 4.0);
    let red = [1.0, 0.2, 0.2, 1.0];
    w.get_mut(one).unwrap().tint = red;
    assert!(w.ignite(one, None));
    run(&mut w, 2.0);
    assert!(w.get(one).unwrap().tint != red && w.put_out(one));
    w.set_burnt(one, 0.0);
    assert_eq!(w.get(one).unwrap().tint, red);
}
#[test]
fn what_is_gone_is_forgotten_and_what_comes_along_burns_on() {
    let (mut old, mut new) = (row(2, 5.0, quick()), row(2, 5.0, quick()));
    let (a, b) = (id(&old, 0), id(&old, 1));
    assert!(old.ignite(a, None) && old.ignite(b, None));
    run(&mut old, 2.0);
    old.remove(b);
    assert!(old.fires.get(b).is_none() && old.fires.lit() == 1);
    let burnt = old.fires.get(a).unwrap().burnt;
    let to = id(&new, 1);
    new.fires.inherit(&mut old.fires, a, to);
    run(&mut new, 1.0);
    assert!(old.fires.list.is_empty() && new.fires.lit() == 1 && new.fires.get(to).unwrap().burnt > burnt);
}
#[test]
fn flames_reach_up_and_with_the_wind() {
    let one = Vec3::splat(0.1);
    let spot = |p: Vec3| Bulk { pos: p, rot: Quat::IDENTITY, mid: Vec3::ZERO, half: one };
    let f = Flame { id: 0, bulk: None, at: Vec3::ZERO, reach: 0.0, long: 1.0, push: 1.0 };
    let felt = |p: Vec3, wind: Vec3| f.warms(&spot(p), wind).map_or(0.0, |w| w.0);
    let calm = Vec3::ZERO;
    assert!(
        felt(Vec3::Y * 1.2, calm) > 0.4 && felt(Vec3::X * 1.2, calm) == 0.0 && felt(Vec3::NEG_Y * 0.8, calm) == 0.0
    );
    let gale = Vec3::X * 10.0;
    assert!(felt(Vec3::X * 1.2, gale) > 0.3);
    assert!(felt(Vec3::NEG_X * 0.6, gale) < felt(Vec3::NEG_X * 0.6, calm));
}
#[test]
fn going_back_in_time_brings_the_same_fire() {
    let mut w = row(3, 0.2, quick());
    let first = id(&w, 0);
    w.ignite(first, None);
    run(&mut w, 1.0);
    let k = w.keep();
    let all = |w: &World| {
        let tints: Vec<_> = w.entities.of(NAMED).map(|e| e.tint).collect();
        (w.fires.list.clone(), tints)
    };
    run(&mut w, 4.0);
    let then = all(&w);
    w.go_back(&k);
    assert_eq!(w.fires.lit(), 1);
    run(&mut w, 4.0);
    assert!(all(&w) == then);
}
