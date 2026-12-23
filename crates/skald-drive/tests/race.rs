//! Fahrer auf einer Strecke: Runde schaffen, auf der Straße bleiben, überholen.
use glam::{Quat, Vec2, Vec3};
use skald_drive::{
    Air, Car, CarDesc, Surfaces,
    car::Help,
    pilot::{Mood, Other, Pilot},
    track::{Lap, Line, Mark, Pace, Road, Skill, TrackDesc, line, pace},
};
use std::sync::Arc;

const RING: &str = include_str!("ring.toml");
const DT: f32 = 1.0 / 60.0;
struct Racer {
    car: Car,
    pilot: Pilot,
    lap: Lap,
    pace: Pace,
    laps: Vec<f32>,
    off: f32,
}
fn racer(name: &str, mood: Mood, seed: u64, r: &Road, l: &Line) -> Racer {
    let (d, t) = CarDesc::preset(name).unwrap();
    let skill = Skill::of(&d, &t, 0.0);
    let pace = pace(l, &skill, mood.use_of_grip(), &|_| 1.0);
    let mut car = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
    car.help = Help { abs: 1.0, traction: 1.0, stability: 0.4, steer: 0.0 };
    let (s, x) = r.slot(seed as u32);
    let (pos, rot) = r.pose(s - 3.0, x);
    car.place(pos, rot, 0.0);
    Racer { car, pilot: Pilot::new(mood, seed), lap: Lap::default(), pace, laps: vec![], off: 0.0 }
}
fn run(all: &mut [Racer], r: &Road, l: &Line, seconds: f32) {
    let s = Surfaces::default();
    for _ in 0..(seconds / DT) as usize {
        let at: Vec<_> = all
            .iter()
            .map(|c| {
                let p = r.place(c.car.origin()).unwrap_or_default();
                let v = Vec2::new(c.car.s.vel.x, c.car.s.vel.z).dot(r.at(p.s).t);
                Other { s: p.s, t: p.t, v, half: Vec2::new(c.car.desc.size[0], c.car.desc.size[1]) * 0.5 }
            })
            .collect();
        for (i, c) in all.iter_mut().enumerate() {
            let near: Vec<Other> = at.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| *o).collect();
            c.car.pedals = c.pilot.drive(&c.car, r, l, &c.pace, &near, DT);
            c.car.step(DT, r, &s, &Air::default());
            let p = r.place(c.car.origin());
            c.off = c.off.max(p.map_or(99.0, |p| p.t.abs() - r.at(p.s).half));
            c.lap.step(r, p, c.car.speed(), DT, &mut |m| {
                if let Mark::Lap(t, _) = m {
                    c.laps.push(t);
                }
            });
        }
    }
}
#[test]
fn every_car_gets_round() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(RING).unwrap(), &all, &|_, _| 0.0).unwrap();
    let mut wrong = vec![];
    for name in ["hatchback", "muscle", "gt", "rally", "kart", "truck"] {
        let l = line::best(&r, CarDesc::preset(name).unwrap().0.size[1] * 0.5 + 0.35);
        let mood = Mood { level: 1.0, mistakes: 0.0, ..Default::default() };
        let mut c = [racer(name, mood, 0, &r, &l)];
        let should = c[0].pace.lap;
        run(&mut c, &r, &l, should * 2.6 + 12.0);
        println!("{name}: {} m, planned {should:.2} s, driven {:?}, off by {:.2} m", r.len, c[0].laps, c[0].off);
        // Der Plan kennt keine Schaltpausen, und davon hat der Lkw mit zwölf Gängen viele
        let slack = if name == "truck" { 1.12 } else { 1.08 };
        if c[0].laps.len() < 2 || c[0].off > 1.0 || c[0].laps[1] > should * slack {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
#[test]
fn the_faster_one_overtakes() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(RING).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, 1.25);
    let mood = |level| Mood { level, mistakes: 0.0, brave: 0.7, ..Default::default() };
    let mut c = [racer("hatchback", mood(0.5), 0, &r, &l), racer("gt", mood(0.9), 1, &r, &l)];
    run(&mut c, &r, &l, 110.0);
    println!("{:?} {:?}", c.each_ref().map(|c| c.lap.total), c.each_ref().map(|c| c.off));
    assert!(c[1].lap.total > c[0].lap.total + 50.0);
}
