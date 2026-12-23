use super::*;
use crate::effects::{EffectDesc, EmitterDesc, PushDesc, Shape};
use glam::Quat;
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

fn torch(rate: f32) -> Source {
    let e = EmitterDesc { rate, life: [1.0, 1.0], ..Default::default() };
    Source::new(1, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::ZERO)
}
/// Alle Dinge sind zu sehen, ihre Zeile ist ihre Nummer
fn seen(fx: &Fx) -> EffectsView {
    fx.view(&Scenery { cams: &[Vec3::ZERO], share: 1.0, wind: Vec3::ZERO, row: &|id| id })
}
#[test]
fn a_source_keeps_its_rate() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    fx.sources.push(torch(90.0));
    (0..240).for_each(|_| fx.step(&l, DT));
    assert!((88..=92).contains(&fx.count()), "{}", fx.count());
    fx.stop(1);
    (0..70).for_each(|_| fx.step(&l, DT));
    assert_eq!(fx.count(), 0);
}
#[test]
fn a_trail_is_as_dense_at_any_speed() {
    let l = Library::plain();
    let run = |speed: f32| {
        let mut fx = Fx::default();
        let e = EmitterDesc { per_metre: 5.0, inherit: 0.5, life: [20.0, 20.0], ..Default::default() };
        fx.sources.push(Source::new(1, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::ZERO));
        fx.sources[0].vel = Vec3::X * speed;
        while fx.sources[0].pos.x < 20.0 {
            fx.sources[0].pos.x += speed * DT;
            fx.step(&l, DT);
        }
        (fx.count() as i32, seen(&fx).batches[0].vel)
    };
    let (slow, fast) = (run(2.0), run(60.0));
    assert!((slow.0 - 100).abs() < 6 && (fast.0 - 100).abs() < 6, "{slow:?} {fast:?}");
    assert_eq!(fast.1, [30.0, 0.0, 0.0]);
}
#[test]
fn the_card_gets_every_burst_once() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    fx.burst(&l, &FxDesc { count: 12, life: 2.0, ..Default::default() }, 12).unwrap();
    let total = |fx: &Fx| seen(fx).batches.iter().map(|b| b.count).sum::<u32>();
    fx.step(&l, 0.5);
    let v = seen(&fx);
    assert_eq!((v.batches.len(), v.batches[0].count), (1, 12));
    assert!((v.batches[0].age - 0.5).abs() < 1e-5, "unseen time has to be caught up");
    fx.step(&l, DT);
    assert_eq!(total(&fx), 0);
    // Was niemand sah, bevor es verging, kommt nie auf die Karte
    fx.burst(&l, &FxDesc::default(), 5).unwrap();
    (0..120).for_each(|_| fx.step(&l, DT));
    assert_eq!(total(&fx), 0);
}
#[test]
fn a_seam_keeps_what_flies() {
    let (mut a, mut b, l) = (Fx::default(), Fx::default(), Library::plain());
    a.burst(&l, &FxDesc { pos: Vec3::X, ..Default::default() }, 3).unwrap();
    b.inherit(&mut a, Vec3::Y);
    let v = seen(&b);
    assert_eq!((v.batches[0].pos, v.batches[0].count), ([1.0, 1.0, 0.0], 3));
    assert_eq!(b.count(), 3);
}
#[test]
fn colors_do_not_make_new_kinds() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    for i in 0..50 {
        let d = FxDesc { color: [i as f32, 1.0, 1.0, 1.0], size: 0.01 + i as f32, ..Default::default() };
        fx.burst(&l, &d, 1).unwrap();
    }
    assert_eq!(seen(&fx).kinds.len(), 1);
}
#[test]
fn a_corrected_step_shows_only_what_was_missing() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    let shot =
        |fx: &mut Fx, x: f32| fx.burst(&l, &FxDesc { pos: Vec3::X * x, life: 2.0, ..Default::default() }, 4).unwrap();
    fx.sources.push(torch(60.0));
    let kept = fx.sources.clone();
    let count = |fx: &Fx| seen(fx).batches.iter().filter(|b| b.span == 0.0).count();
    shot(&mut fx, 0.0);
    (0..6).for_each(|_| fx.step(&l, DT));
    assert_eq!(count(&fx), 1);
    // Zurück: Der alte Schuss fällt etwas daneben, ein zweiter kam zu spät an
    fx.go_back(kept, 6.0 * DT);
    fx.muted = true;
    shot(&mut fx, 0.1);
    fx.step(&l, DT);
    shot(&mut fx, 9.0);
    (0..5).for_each(|_| fx.step(&l, DT));
    fx.muted = false;
    assert_eq!(fx.sources.len(), 1);
    let v = seen(&fx);
    assert_eq!((v.batches.len(), v.batches[0].pos[0]), (1, 9.0));
    assert!((v.batches[0].age - 5.0 * DT).abs() < 1e-3, "{}", v.batches[0].age);
    // Ohne Weg zurück bleibt alles Wiederholte still
    fx.step(&l, DT);
    count(&fx);
    fx.muted = true;
    shot(&mut fx, 20.0);
    assert_eq!(count(&fx), 0);
}
#[test]
fn particles_know_where_their_source_went() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    let e = EmitterDesc { rate: 60.0, pull: 5.0, life: [0.5, 0.5], ..Default::default() };
    fx.sources.push(Source::new(7, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::X));
    (0..3).for_each(|_| fx.step(&l, DT));
    let v = seen(&fx);
    assert_eq!((v.homes.len(), v.homes[0].nr, v.homes[1].pos), (2, 0, Vec3::X));
    assert!(v.batches.iter().all(|b| b.home == 1));
    (fx.sources[0].pos, fx.sources[0].rot) = (Vec3::Y, Quat::from_rotation_y(1.0));
    fx.step(&l, DT);
    assert_eq!((seen(&fx).homes[1].pos, seen(&fx).homes[1].nr), (Vec3::Y, v.homes[1].nr));
    // Sind alle ihre Teilchen vergangen, bekommt eine andere Quelle den Platz
    fx.stop(7);
    (0..60).for_each(|_| fx.step(&l, DT));
    let e = EmitterDesc { burst: 1, follow: 1.0, ..Default::default() };
    fx.sources.push(Source::new(8, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::Z));
    fx.step(&l, DT);
    let w = seen(&fx);
    assert_eq!((w.homes.len(), w.homes[1].pos), (2, Vec3::Z));
    assert_ne!(w.homes[1].nr, v.homes[1].nr);
}
#[test]
fn nothing_comes_off_a_thing_that_nobody_sees() {
    let l = Library::plain();
    let run = |row: &dyn Fn(u32) -> u32| {
        let mut fx = Fx::default();
        let e = EmitterDesc { burst: 5, shape: Shape::Surface, ..Default::default() };
        let mut s = Source::new(1, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::ZERO);
        s.follow = Some(40);
        fx.sources.push(s);
        fx.step(&l, DT);
        let v = fx.view(&Scenery { cams: &[Vec3::ZERO], share: 1.0, wind: Vec3::ZERO, row });
        v.batches.iter().map(|b| b.thing).collect::<Vec<_>>()
    };
    assert_eq!(run(&|id| id - 37), [3]);
    assert!(run(&|_| 0).is_empty());
}
#[test]
fn a_push_runs_out_and_calms_down() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    let push = Some(PushDesc { radius: 10.0, power: 20.0, life: 0.5, at: Vec3::Y });
    fx.sources.push(Source::new(1, Arc::new(EffectDesc { push, ..Default::default() }), Vec3::ZERO));
    let mut last = (0.0, 20.0);
    for _ in 0..25 {
        fx.step(&l, DT);
        let g = seen(&fx).gusts[0];
        assert!(g.front > last.0 && g.front < 10.0 && g.power < last.1, "{g:?}");
        assert_eq!(g.pos, [0.0, 1.0, 0.0]);
        last = (g.front, g.power);
    }
    (0..10).for_each(|_| fx.step(&l, DT));
    assert!(seen(&fx).gusts.is_empty() && fx.sources.is_empty());
}
#[test]
fn a_source_with_its_own_values_changes_what_flies() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    let shade = |v: f32| -> skald_render::Shade { [("heat".to_string(), skald_render::Given::Number(v))].into() };
    let e = EmitterDesc { rate: 60.0, shader: "ember".into(), values: shade(1.0), ..Default::default() };
    let mut s = Source::new(7, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::ZERO);
    s.values = shade(2.0);
    fx.sources.push(s);
    fx.step(&l, 0.1);
    let v = seen(&fx);
    assert_eq!((v.looks.len(), v.kinds[0].own), (1, 1));
    assert_eq!(v.looks[0].values, shade(2.0));
    fx.shade(|id, _| id == 7, &shade(3.0));
    fx.step(&l, 0.1);
    let v = seen(&fx);
    assert_eq!((v.looks.len(), v.kinds.len()), (1, 1));
    assert_eq!(v.looks[0].values, shade(3.0));
    fx.shade(|id, _| id == 7, &Default::default());
    assert_eq!(seen(&fx).looks[0].values, shade(1.0));
}
