use super::*;
use crate::effects::{EffectDesc, EmitterDesc};
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

fn torch(rate: f32) -> Source {
    let e = EmitterDesc { rate, life: [1.0, 1.0], ..Default::default() };
    Source::new(1, Arc::new(EffectDesc { emitter: vec![e], ..Default::default() }), Vec3::ZERO)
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
        (fx.count() as i32, fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO).batches[0].vel)
    };
    let (slow, fast) = (run(2.0), run(60.0));
    assert!((slow.0 - 100).abs() < 6 && (fast.0 - 100).abs() < 6, "{slow:?} {fast:?}");
    assert_eq!(fast.1, [30.0, 0.0, 0.0]);
}
#[test]
fn the_card_gets_every_burst_once() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    fx.burst(&l, &FxDesc { count: 12, life: 2.0, ..Default::default() }, 12).unwrap();
    let total = |fx: &Fx| fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO).batches.iter().map(|b| b.count).sum::<u32>();
    fx.step(&l, 0.5);
    let v = fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO);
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
    let v = b.view(&[Vec3::ZERO], 1.0, Vec3::ZERO);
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
    assert_eq!(fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO).kinds.len(), 1);
}
#[test]
fn a_corrected_step_shows_only_what_was_missing() {
    let (mut fx, l) = (Fx::default(), Library::plain());
    let shot =
        |fx: &mut Fx, x: f32| fx.burst(&l, &FxDesc { pos: Vec3::X * x, life: 2.0, ..Default::default() }, 4).unwrap();
    fx.sources.push(torch(60.0));
    let kept = fx.sources.clone();
    let count = |fx: &Fx| fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO).batches.iter().filter(|b| b.span == 0.0).count();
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
    let v = fx.view(&[Vec3::ZERO], 1.0, Vec3::ZERO);
    assert_eq!((v.batches.len(), v.batches[0].pos[0]), (1, 9.0));
    assert!((v.batches[0].age - 5.0 * DT).abs() < 1e-3, "{}", v.batches[0].age);
    // Ohne Weg zurück bleibt alles Wiederholte still
    fx.step(&l, DT);
    count(&fx);
    fx.muted = true;
    shot(&mut fx, 20.0);
    assert_eq!(count(&fx), 0);
}
