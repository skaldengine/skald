use glam::{Quat, Vec2, Vec3};
use skald_drive::{
    Air, Car, CarDesc, Surfaces,
    car::Help,
    pilot::{Mood, Other, Pilot, Stop},
    track::{Lap, Line, Mark, Pace, Road, Skill, TrackDesc, line, pace},
};
use std::sync::Arc;

const RING: &str = include_str!("ring.toml");
const LOOP: &str = r#"
width = 8.5
start = 22
columns = "x z"
points = """
0 48
0 8
0 -34
9 -56
30 -61
45 -45
40 -22
50 -4
70 5
76 25
60 39
40 32
26 42
27 62
14 74
2 66
"""
[grid]
slots = 8
gap = 4
"#;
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
    car.help = Help::level(0.5);
    let (s, x) = r.slot(seed as u32);
    let (pos, rot) = r.pose(s - 3.0, x);
    car.place(pos, rot, 0.0);
    Racer { car, pilot: Pilot::new(mood, seed), lap: Lap::default(), pace, laps: vec![], off: 0.0 }
}
fn run(all: &mut [Racer], r: &Road, l: &Line, seconds: f32) {
    drive(all, r, l, seconds, false);
}
fn drive(all: &mut [Racer], r: &Road, l: &Line, seconds: f32, held: bool) {
    let s = Surfaces::default();
    for _ in 0..(seconds / DT) as usize {
        let total: Vec<f32> = all.iter().map(|c| c.lap.total).collect();
        let at: Vec<_> = all
            .iter()
            .map(|c| {
                let p = r.place(c.car.origin()).unwrap_or_default();
                let v = Vec2::new(c.car.s.vel.x, c.car.s.vel.z).dot(r.at(p.s).t);
                let half = Vec2::new(c.car.desc.size[0], c.car.desc.size[1]) * 0.5;
                Other { s: p.s, t: p.t, v, half, lead: c.lap.total }
            })
            .collect();
        for (i, c) in all.iter_mut().enumerate() {
            let near = at.iter().enumerate().filter(|(j, _)| *j != i);
            let near: Vec<Other> = near.map(|(_, o)| Other { lead: o.lead - total[i], ..*o }).collect();
            if held {
                c.pilot.waits();
            }
            c.car.pedals = c.pilot.drive(&c.car, r, l, &c.pace, &near, DT);
            if held {
                continue;
            }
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
        let l = line::best(&r, CarDesc::preset(name).unwrap().0.lane() * 0.5 + 0.35);
        let mood = Mood { level: 1.0, mistakes: 0.0, ..Default::default() };
        let mut c = [racer(name, mood, 0, &r, &l)];
        let should = c[0].pace.lap;
        run(&mut c, &r, &l, should * 2.6 + 12.0);
        println!("{name}: {} m, planned {should:.2} s, driven {:?}, off by {:.2} m", r.len, c[0].laps, c[0].off);
        let slack = if name == "truck" { 1.12 } else { 1.08 };
        if c[0].laps.len() < 2 || c[0].off > 1.0 || c[0].laps[1] > should * slack {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
#[test]
fn a_driver_stops_at_the_pit_and_goes_on() {
    let all = Surfaces::default();
    let pit = "[[patch]]\nfrom = 20\nto = 340\nside = 'left'\nwidth = 14\nsurface = 'asphalt'\n\
               [pit]\nfrom = 90\nto = 250\nside = 'left'\nstands = 6";
    let r = Road::new(&TrackDesc::parse(&format!("{RING}\n{pit}")).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, 1.25);
    let mut c = [racer("gt", Mood { mistakes: 0.0, ..Default::default() }, 0, &r, &l)];
    run(&mut c, &r, &l, 12.0);
    c[0].pilot.stop = Some(Stop { stand: 3, ..Default::default() });
    let mut waited = 0;
    while !c[0].pilot.stop.is_some_and(|s| s.there) {
        run(&mut c, &r, &l, 0.5);
        waited += 1;
        let car = &c[0].car;
        assert!(waited < 300, "never got to the pit: {:?}, {:.1} m/s", r.place(car.origin()), car.speed());
    }
    let at = r.place(c[0].car.origin()).unwrap();
    assert!(r.in_pit(at) && (at.t.abs() - r.at(at.s).half - 9.0).abs() < 1.5, "{at:?}");
    c[0].pilot.stop.as_mut().unwrap().go = true;
    run(&mut c, &r, &l, 25.0);
    let at = r.place(c[0].car.origin()).unwrap();
    assert!(c[0].pilot.stop.is_none() && at.t.abs() < r.at(at.s).half, "{at:?}");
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
#[test]
fn a_standing_car_is_driven_round() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(RING).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, 1.25);
    let mut c = racer("gt", Mood { mistakes: 0.0, ..Default::default() }, 0, &r, &l);
    let from = r.place(c.car.origin()).unwrap();
    let half = Vec2::new(c.car.desc.size[0], c.car.desc.size[1]) * 0.5;
    let o = Other { s: r.wrap(from.s + half.x * 2.0 + 1.5), t: from.t, v: 0.0, half, lead: 0.0 };
    let (mut past, mut hit) = (None, false);
    for i in 0..(30.0 / DT) as usize {
        c.car.pedals = c.pilot.drive(&c.car, &r, &l, &c.pace, &[o], DT);
        c.car.step(DT, &r, &all, &Air::default());
        let p = r.place(c.car.origin()).unwrap();
        let (d, side) = (r.gap(p.s, o.s), (p.t - o.t).abs());
        hit |= d.abs() < half.x * 1.8 && side < half.y * 1.5;
        if d < -20.0 {
            past = Some(i as f32 * DT);
            break;
        }
    }
    println!("past after {past:?} s, touched: {hit}");
    assert!(past.is_some() && !hit, "{past:?} {hit}");
}
#[test]
fn nobody_stops_at_the_start() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(LOOP).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, CarDesc::preset("kart").unwrap().0.lane() * 0.5 + 0.35);
    let mut wrong = vec![];
    for round in 0..12u64 {
        let brave = |i: u64| 0.3 + 0.1 * ((round * 5 + i * 3) % 6) as f32;
        let mood = |i, level, pace| Mood { level, pace, brave: brave(i), mistakes: 0.0, ..Default::default() };
        let field = [(0.6, None), (0.35, None), (0.2, Some(16.0)), (0.8, None)];
        let mut c: Vec<Racer> =
            (0..4).zip(field).map(|(i, (level, pace))| racer("kart", mood(i, level, pace), i, &r, &l)).collect();
        c.iter_mut().zip(1..).for_each(|(c, i)| c.pilot = Pilot::new(c.pilot.mood.clone(), round * 11 + i));
        let across = |c: &[Racer]| -> Vec<f32> { c.iter().map(|c| r.place(c.car.origin()).unwrap().t).collect() };
        let from = across(&c);
        drive(&mut c, &r, &l, 5.5, true);
        run(&mut c, &r, &l, 1.0);
        let left = across(&c).iter().zip(&from).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        run(&mut c, &r, &l, 1.0);
        let mut slowest = [f32::MAX; 4];
        for _ in 0..60 {
            run(&mut c, &r, &l, 0.101);
            c.iter().zip(&mut slowest).for_each(|(c, v)| *v = v.min(c.car.speed()));
        }
        let off = c.iter().map(|c| c.off).fold(f32::MIN, f32::max);
        println!("round {round}: {left:.2} m beside the lane, slowest {slowest:.1?} m/s, {off:.2} m off the road");
        if left > 0.6 || off > 1.0 || slowest.iter().any(|v| *v < 10.0 / 3.6) {
            wrong.push(round);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
#[test]
fn a_driver_who_gets_away_does_not_back_up() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(LOOP).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, CarDesc::preset("kart").unwrap().0.lane() * 0.5 + 0.35);
    let mood = |pace| Mood { mistakes: 0.0, pace, ..Default::default() };
    let mut c = [racer("kart", mood(None), 2, &r, &l), racer("kart", mood(Some(0.0)), 3, &r, &l)];
    let at = r.place(c[1].car.origin()).unwrap();
    let behind = [Other { s: at.s, t: at.t, half: Vec2::new(0.9, 0.7), ..Default::default() }];
    for _ in 0..(5.5 / DT) as usize {
        let c = &mut c[0];
        c.pilot.drive(&c.car, &r, &l, &c.pace, &behind, DT);
    }
    let mut last = 0.0;
    for _ in 0..30 {
        run(&mut c, &r, &l, 0.101);
        let v = c[0].car.speed();
        assert!(v > last - 0.5, "from {last:.1} to {v:.1} m/s");
        last = v;
    }
    assert!(last > 8.0, "{last:.1} m/s after 3 s");
}
#[test]
fn a_motorcycle_gets_round() {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(RING).unwrap(), &all, &|_, _| 0.0).unwrap();
    let l = line::best(&r, CarDesc::preset("bike").unwrap().0.lane() * 0.5 + 0.35);
    let mut c = [racer("bike", Mood { level: 0.7, mistakes: 0.0, ..Default::default() }, 0, &r, &l)];
    let (mut deep, mut fell) = (0.0f32, false);
    let mut last = std::collections::VecDeque::new();
    for _ in 0..(c[0].pace.lap * 28.0) as usize {
        run(&mut c, &r, &l, 0.101);
        let car = &c[0].car;
        deep = deep.max(car.slant().abs());
        if fell || c[0].off > 2.0 {
            continue;
        }
        let p = r.place(car.origin()).unwrap_or_default();
        let (o, w) = (&car.out, &car.out.wheels);
        last.push_back(format!(
            "s {:.0} t {:.1} v {:.1} lean {:.0} wants {:.0} steer {:.3} gas {:.2} brake {:.2} slip {:.2} {:.2} \
             angle {:.1} {:.1} load {:.0} {:.0}",
            p.s,
            p.t,
            car.speed(),
            car.slant().to_degrees(),
            car.s.lean.to_degrees(),
            car.s.steer,
            o.throttle,
            o.brake,
            w[0].slip,
            w[2].slip,
            w[0].angle,
            w[2].angle,
            w[0].load + w[1].load,
            w[2].load + w[3].load,
        ));
        if last.len() > 12 {
            last.pop_front();
        }
        fell = car.s.down;
        if fell || c[0].off > 2.0 {
            last.iter().for_each(|l| println!("{l}"));
        }
    }
    println!("planned {:.1}, driven {:?}, {:.0} degrees", c[0].pace.lap, c[0].laps, deep.to_degrees());
    assert!(!fell && c[0].laps.len() >= 2 && c[0].off < 2.0 && deep > 0.4, "{fell} {:?} {}", c[0].laps, c[0].off);
}
