//! Ein Fahrer allein auf einer Strecke, zum Nachsehen: `cargo run --example lap -- tests/ring.toml gt 1.0 [ab bis]`
use skald_drive::{
    Air, Car, CarDesc, Surfaces,
    car::Help,
    pilot::{Mood, Pilot},
    track::{Lane, Road, Skill, TrackDesc, line, pace},
};
use std::time::{Duration, Instant};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let all = Surfaces::default();
    let desc = TrackDesc::parse(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let r = Road::new(&desc, &all, &|_, _| 0.0).unwrap();
    let (d, t) = CarDesc::preset(&a[1]).unwrap();
    let mood = Mood { level: a.get(2).map_or(1.0, |l| l.parse().unwrap()), mistakes: 0.0, ..Default::default() };
    println!("side {:.3} g", Skill::of(&d, &t, 0.0).side);
    let l = line::best(&r, d.size[1] * 0.5 + 0.35);
    let pace = pace(&l, &Skill::of(&d, &t, 0.0), mood.use_of_grip(), &|_| 1.0);
    let part = |i: usize, or: f32| a.get(i).map_or(or, |v| v.parse().unwrap());
    let (from, to) = (part(3, 0.0), part(4, 1e9));
    println!("{:.0} m, planned {:.2} s", r.len, pace.lap);
    if a.get(5).is_some() {
        for i in 0..l.t.len() {
            let s = i as f32 * l.step;
            println!(
                "{s:7.1} mid {:7.4} line {:7.4} at {:5.2} of {:4.1} v {:5.1}",
                r.at(s).k,
                l.k[i],
                l.t[i],
                r.at(s).half,
                pace.v[i] * 3.6
            );
        }
        return;
    }
    let (pos, rot) = r.pose(r.wrap(from - 60.0), l.read(&l.t, r.wrap(from - 60.0)));
    let mut car = Car::new(std::sync::Arc::new(d), &t, pos, rot);
    car.place(pos, rot, if from > 0.0 { l.read(&pace.v, from) * 0.8 } else { 0.0 });
    car.help = Help { abs: 1.0, traction: 1.0, stability: 0.4, steer: 0.0 };
    let mut pilot = Pilot::new(mood, 1);
    let (mut way, mut was) = (0.0, None::<f32>);
    // Was Fahrer und Auto je Bild kosten
    let (mut think, mut roll, mut n) = (Duration::ZERO, Duration::ZERO, 0);
    for k in 0..60 * 240 {
        let t = Instant::now();
        car.pedals = pilot.drive(&car, &r, &l, &pace, &[], 1.0 / 60.0);
        let half = t.elapsed();
        car.step(1.0 / 60.0, &Lane::new(&r), &all, &Air::default());
        (think, roll, n) = (think + half, roll + t.elapsed() - half, n + 1);
        let Some(p) = r.place(car.origin()) else {
            println!("lost at {way:.0}");
            return;
        };
        way += was.map_or(0.0, |w| r.gap(w, p.s));
        was = Some(p.s);
        if way > to - from + 60.0 || way > r.len * 2.0 {
            break;
        }
        if k % 12 == 0 {
            let (o, q) = (&car.out, &car.pedals);
            println!(
                "{:5.1}s {:6.1} t{:6.2} line{:6.2} v{:6.1} of{:6.1} k{:7.4} st{:5.2} g{:4.2} b{:4.2} slip {:4.2} {:4.2} {:4.2} {:4.2} gear{} g{:5.2} {:5.2}",
                k as f32 / 60.0,
                p.s,
                p.t,
                l.read(&l.t, p.s),
                car.speed() * 3.6,
                l.read(&pace.v, p.s) * 3.6,
                l.read(&l.k, p.s),
                q.steer,
                q.throttle,
                q.brake,
                o.wheels[0].slip,
                o.wheels[1].slip,
                o.wheels[2].slip,
                o.wheels[3].slip,
                car.s.gear,
                o.g.x,
                o.g.z
            );
        }
    }
    let us = |t: Duration| t.as_secs_f64() * 1e6 / n as f64;
    println!("driver {:.1} µs, car {:.1} µs per frame, {n} frames", us(think), us(roll));
}
