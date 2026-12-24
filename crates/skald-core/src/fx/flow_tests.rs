//! Rauch, der in der Nähe strömt: wer einen Kasten bekommt, und was die Teilchen derweil tun.
use super::*;
use crate::effects::{EffectDesc, EmitterDesc, FlowDesc, PushDesc};
use skald_render::FlowView;
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

fn fire(id: u32, x: f32, seconds: f32) -> Source {
    let e = EmitterDesc { rate: 60.0, duration: seconds, life: [0.5, 0.5], ..Default::default() };
    let flow = FlowDesc { size: 4.0, linger: 3.0, seconds, ..Default::default() };
    let d = EffectDesc { emitter: vec![e], flow: Some(flow), ..Default::default() };
    let mut s = Source::new(id, Arc::new(d), Vec3::X * x);
    s.name = "fire".into();
    s
}
fn world(most: usize, all: Vec<Source>) -> Fx {
    let mut fx = Fx::default();
    (fx.flows.most, fx.flows.eyes) = (most, vec![Vec3::Z * 3.0]);
    fx.sources = all;
    fx
}
fn run(fx: &mut Fx, seconds: f32) {
    // Leer: Die Effekte hier stehen in keiner Bibliothek und werden deshalb auch nicht ausgetauscht
    let l = Library::default();
    (0..(seconds * 60.0) as usize).for_each(|_| fx.step(&l, DT));
}
fn flows(fx: &Fx) -> Vec<FlowView> {
    fx.view(&Scenery { cams: &[Vec3::ZERO], share: 1.0, wind: Vec3::ZERO, row: &|id| id }).flows
}
#[test]
fn particles_make_room_for_smoke_that_flows() {
    let mut off = world(0, vec![fire(1, 0.0, 0.0)]);
    run(&mut off, 2.0);
    assert!(flows(&off).is_empty() && off.count() > 25);
    let mut on = world(1, vec![fire(1, 0.0, 0.0)]);
    run(&mut on, 2.0);
    let f = flows(&on);
    assert_eq!((f.len(), f[0].share, f[0].sources.len(), on.count()), (1, 1.0, 1, 0));
    // Wer weggeht, sieht wieder Teilchen
    on.flows.eyes = vec![Vec3::Z * 200.0];
    run(&mut on, 3.0);
    assert!(flows(&on).is_empty() && on.count() > 25);
}
#[test]
fn smoke_stays_until_it_has_cleared() {
    let mut fx = world(1, vec![fire(1, 0.0, 0.5)]);
    run(&mut fx, 2.0);
    assert!(fx.sources.is_empty() && fx.busy());
    let f = flows(&fx);
    assert!(f.len() == 1 && f[0].sources.is_empty() && f[0].share > 0.5);
    run(&mut fx, 5.0);
    assert!(flows(&fx).is_empty() && !fx.busy());
}
#[test]
fn neighbours_share_a_box_and_the_nearest_come_first() {
    let mut fx = world(2, vec![fire(1, 16.0, 0.0), fire(2, 0.0, 0.0), fire(3, 0.8, 0.0), fire(4, 9.0, 0.0)]);
    run(&mut fx, 4.0);
    let f = flows(&fx);
    assert_eq!(f.iter().map(|f| f.sources.len()).collect::<Vec<_>>(), [2, 1]);
    assert!(f[0].wide > 4.5 && (f[0].foot.x - 0.4).abs() < 1e-3 && (f[1].foot.x - 9.0).abs() < 1e-3);
    // Kommt die Kamera dem vierten näher, räumt der fernste seinen Platz
    fx.flows.eyes = vec![Vec3::new(18.0, 0.0, 1.0)];
    run(&mut fx, 6.0);
    assert!(flows(&fx).iter().any(|f| (f.foot.x - 16.0).abs() < 0.1));
}
#[test]
fn two_torches_that_part_get_a_box_each() {
    let mut fx = world(2, vec![fire(1, 0.0, 0.0), fire(2, 1.0, 0.0)]);
    run(&mut fx, 2.0);
    assert_eq!(flows(&fx).len(), 1);
    for _ in 0..120 {
        fx.sources[1].pos.x += 0.1;
        run(&mut fx, 1.5 * DT);
    }
    let f = flows(&fx);
    assert_eq!(f.iter().map(|f| f.sources.len()).collect::<Vec<_>>(), [1, 1]);
    assert!(f.iter().all(|f| f.wide < 9.0) && f[0].foot.x.abs() < 1e-3 && (f[1].foot.x - 13.0).abs() < 1e-2);
}
#[test]
fn an_explosion_does_not_blow_away_its_own_smoke() {
    let mut boom = fire(1, 0.0, 0.3);
    let mut d = (*boom.effect).clone();
    d.push = Some(PushDesc { life: 1.0, ..Default::default() });
    boom.effect = Arc::new(d);
    let mut fx = world(2, vec![boom, fire(2, 5.0, 0.0)]);
    run(&mut fx, 0.2);
    let hits: Vec<_> = flows(&fx).iter().map(|f| f.gusts.len()).collect();
    assert_eq!(hits, [0, 1]);
}
