use super::*;
use crate::{
    bits::{Reader, Writer},
    line::Dice,
};
use glam::{Quat, Vec3};
use std::collections::VecDeque;

fn plans() -> Vec<Plan> {
    let mut a = Plan::new("body");
    let p = a.add("pos", Kind::Grid(0.004));
    let v = a.add("vel", Kind::Grid(1.0 / 64.0));
    a.drift = Some((p, v));
    a.add("turn", Kind::Turn);
    a.add("yaw", Kind::Angle);
    a.add("health", Kind::parse("0..100").unwrap());
    a.range = 60.0;
    let mut b = Plan::new("state");
    b.add("score", Kind::parse("0..999").unwrap());
    b.add("name", Kind::parse("text 20").unwrap());
    vec![a, b]
}
fn any(d: &mut Dice, k: &Kind) -> Value {
    let f = |d: &mut Dice| (d.unit() * 200.0 - 100.0) as f32;
    match k {
        Kind::Bool => Value::Bool(d.chance(0.5)),
        Kind::Whole(a, b) => Value::Number((*a as f64 + d.unit() * (*b - *a) as f64).round()),
        Kind::Step(a, s, n) => Value::Number(a + s * (d.unit() * *n as f64).round()),
        Kind::Word(w) => Value::Text(w[d.below(w.len() as u32) as usize].clone()),
        Kind::Number => Value::Number(f(d) as f64),
        Kind::Direction | Kind::Grid(_) | Kind::Vector => Value::Vector(Vec3::new(f(d), f(d), f(d))),
        Kind::Thing => {
            if d.chance(0.2) {
                Value::None
            } else {
                Value::Thing(d.below(60000) as u16)
            }
        }
        Kind::Player => {
            if d.chance(0.2) {
                Value::None
            } else {
                Value::Player(1 + d.below(64) as u8)
            }
        }
        Kind::Text(n) => Value::Text("aö".repeat(d.below(*n as u32 / 3) as usize)),
        Kind::Turn => Value::Turn(Quat::from_xyzw(f(d), f(d), f(d), f(d)).normalize()),
        Kind::Angle => Value::Number(f(d) as f64 * 7.0),
    }
}
#[test]
fn every_kind_survives_the_trip() {
    let names = "yes/no; 0..100; -90..90 step 0.5; red|blue|none; number; direction; position; vector; entity; player; \
                 text 40; text; -5..5; 0..1 step 0.001";
    let mut kinds: Vec<Kind> = names.split(';').map(|n| Kind::parse(n).unwrap()).collect();
    kinds.extend([Kind::Turn, Kind::Angle]);
    let mut d = Dice(1);
    for k in &kinds {
        let (mut t, mut u) = (Texts::default(), Texts::default());
        let (mut old, mut new) = (vec![0; k.cells()], vec![0; k.cells()]);
        k.blank(&mut old);
        for _ in 0..500 {
            let v = any(&mut d, k);
            k.pack(&v, &mut t, &mut new).unwrap();
            let mut w = Writer::new();
            k.write(&mut w, &old, &new, &t);
            let b = w.done();
            let mut got = vec![0; k.cells()];
            k.read(&mut Reader::new(&b), &old, &mut got, &mut u).unwrap();
            let back = k.unpack(&got, &u);
            let near = match (&v, &back) {
                (Value::Vector(a), Value::Vector(b)) if *k == Kind::Direction => a.angle_between(*b) < 0.002,
                (Value::Vector(a), Value::Vector(b)) => a.distance(*b) < 0.005,
                (Value::Turn(a), Value::Turn(b)) => a.angle_between(*b) < 0.002,
                (Value::Number(a), Value::Number(b)) if *k == Kind::Angle => {
                    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() < 0.05
                }
                (Value::Number(a), Value::Number(b)) => (a - b).abs() < 1e-3,
                (a, b) => a == b,
            };
            assert!(near, "{k:?}: {v:?} {back:?}");
            // Texte haben auf beiden Seiten andere Nummern
            if !matches!(k, Kind::Text(_)) {
                assert_eq!(got, new);
                old.clone_from(&new);
            }
        }
    }
    for bad in ["", "0..", "5..1", "red|", "0..1.5", "texts", "text 0", "0..1 step 0"] {
        assert!(Kind::parse(bad).is_err(), "{bad}");
    }
    let k = Kind::parse("0..100").unwrap();
    let mut c = [0];
    assert!(k.pack(&Value::Text("x".into()), &mut Texts::default(), &mut c).is_err());
    k.pack(&Value::Number(300.0), &mut Texts::default(), &mut c).unwrap();
    assert_eq!(c, [100]);
}
struct Show {
    shelf: Shelf,
    ids: Vec<(u16, f32)>,
}
impl Show {
    fn new(n: usize) -> Self {
        let mut shelf = Shelf::new(plans(), 60.0);
        shelf.add(1, Birth::State);
        let ids = (0..n).map(|k| (shelf.add(0, Birth::Scene(k as u32 + 1)).unwrap(), k as f32)).collect();
        Self { shelf, ids }
    }
    fn write(&mut self, id: u16, k: f32, active: bool) {
        let t = if active { self.shelf.now as f32 / 60.0 } else { 0.0 };
        let c = |t: f32| Vec3::new((t * 0.7 + k).sin() * 5.0 + k * 0.5, 1.0, (t + k).cos() * 5.0);
        let p = &self.shelf.plans[0].clone();
        let mut cells = p.blank();
        let v = if active { (c(t + 0.01) - c(t)) / 0.01 } else { Vec3::ZERO };
        let all = [
            Value::Player(if k == 0.0 { 1 } else { 0 }),
            Value::Vector(c(t)),
            Value::Vector(v),
            Value::Turn(Quat::from_rotation_y(t)),
            Value::Number(t as f64 * 50.0),
            Value::Number((t * 3.0) as f64 % 100.0),
        ];
        for (f, v) in p.fields.iter().zip(&all) {
            f.kind.pack(v, &mut self.shelf.texts, &mut cells[f.span()]).unwrap();
        }
        self.shelf.put(id, &cells);
        self.shelf.get_mut(id).unwrap().pos = c(t);
    }
}
/// Verlust, Vertauschung, Kommen und Gehen: Am Ende stimmt alles, und dazwischen gab es nie ein unlesbares Paket
#[test]
fn mirrors_follow_the_shelf_over_a_bad_line() {
    let mut s = Show::new(120);
    let mut d = Dice(6);
    let (mut view, mut m) = (View::new(0), Mirror::new(plans(), 60.0));
    let mut air: VecDeque<(u32, u32, Vec<u8>)> = VecDeque::new();
    let mut acks: VecDeque<(u32, u32, bool)> = VecDeque::new();
    let mut eye = Vec3::ZERO;
    for step in 1..3000u32 {
        s.shelf.now = step * 2;
        let calm = step > 2900;
        for (id, k) in s.ids.clone() {
            s.write(id, k, !calm && (k as u32 % 5 == 0 || step / 60 % 3 == k as u32 % 3));
        }
        if !calm && d.chance(0.05) {
            let k = d.below(s.ids.len() as u32) as usize;
            let (id, x) = s.ids.swap_remove(k);
            s.shelf.remove(id);
            s.ids.push((s.shelf.add(0, Birth::Made(step)).unwrap(), x));
            let (id, x) = *s.ids.last().unwrap();
            s.write(id, x, true);
        }
        if !calm {
            eye.x = 30.0 + 60.0 * (step as f32 / 97.0).sin();
        }
        for (tag, data) in view.pack(&s.shelf, eye, b"me", 1500) {
            let late = d.below(8);
            if d.chance(0.15) && !calm {
                acks.push_back((step + 8, tag, false));
            } else {
                air.push_back((step + 2 + late, tag, data));
            }
        }
        let (now, later) = air.drain(..).partition(|p| p.0 <= step);
        air = later;
        let now: VecDeque<_> = now;
        for (_, tag, data) in now {
            m.read(&data).unwrap_or_else(|e| panic!("step {step}: {e}"));
            acks.push_back((step + 3, tag, !d.chance(0.1)));
        }
        let (now, later) = acks.drain(..).partition(|p| p.0 <= step);
        acks = later;
        let now: VecDeque<_> = now;
        now.into_iter().for_each(|(_, tag, ok)| view.fate(tag, ok));
    }
    let there: Vec<_> = m.alive().map(|(i, _)| i).collect();
    let near: Vec<_> = s.shelf.things.iter().enumerate().filter_map(|(i, t)| Some((i as u16, t.as_ref()?))).collect();
    let sure = |t: &Thing| t.birth == Birth::State || t.owner == Some(0) || t.pos.distance(eye) < 60.0;
    let must: Vec<_> = near.iter().filter(|(_, t)| sure(t)).map(|(i, _)| *i).collect();
    assert!(must.len() > 40 && must.iter().all(|i| there.contains(i)), "{} {}", must.len(), there.len());
    assert!(there.len() < must.len() + 30);
    for i in &must {
        assert_eq!(m.get(*i).unwrap().last().unwrap(), s.shelf.get(*i).unwrap().now(), "{i}");
    }
    println!("{:?}", view.tally);
}
#[test]
fn nonsense_does_not_crash_the_mirror() {
    let mut s = Show::new(30);
    s.ids.clone().iter().for_each(|(i, k)| s.write(*i, *k, true));
    let good = View::new(0).pack(&s.shelf, Vec3::ZERO, b"x", 1100).remove(0).1;
    let mut d = Dice(3);
    let mut m = Mirror::new(plans(), 60.0);
    for _ in 0..40_000 {
        let mut p = good.clone();
        for _ in 0..1 + d.below(6) {
            let k = d.below(p.len() as u32) as usize;
            p[k] = d.next() as u8;
        }
        p.truncate(d.below(p.len() as u32 + 1) as usize);
        if m.read(&p).is_err() {
            m.reset();
        }
        (m.came.clear(), m.went.clear());
    }
}
/// So viel kostet eine Partie mit 64 Figuren und 3000 Dingen, von denen 200 sich bewegen
#[test]
fn a_full_game_fits_the_budget() {
    let mut s = Show::new(3000);
    let mut views: Vec<View> = (0..64).map(View::new).collect();
    let mut m = Mirror::new(plans(), 60.0);
    let (mut bytes, mut most, mut time) = (0, 0, std::time::Duration::ZERO);
    for step in 1..300u32 {
        s.shelf.now = step * 2;
        for (id, k) in s.ids.clone() {
            s.write(id, k, k < 200.0);
        }
        let t = std::time::Instant::now();
        for (k, v) in views.iter_mut().enumerate() {
            let out = v.pack(&s.shelf, Vec3::new(k as f32 * 0.4, 0.0, 0.0), b"", 64_000 / 30);
            for (tag, data) in out {
                if k == 5 {
                    (bytes, most) = (bytes + data.len(), most.max(data.len()));
                    m.read(&data).unwrap();
                }
                v.fate(tag, true);
            }
        }
        time += t.elapsed();
    }
    println!("{} kB/s, largest {most}, {:?} per snapshot for 64", bytes as f32 / 10.0 / 1000.0, time / 300);
    println!("{:?} starved {}", views[5].tally, views[5].starved);
    assert!(bytes < 650_000);
}
#[test]
fn presses_arrive_and_time_is_not_a_gift() {
    let mut d = Dice(2);
    let mut old = Press::default();
    let mut list = VecDeque::new();
    for n in 1..90 {
        old = Press {
            n,
            dt: Press::units(1.0 / 60.0),
            mv: if d.chance(0.2) { [d.next() as i8 / 2, 100] } else { old.mv },
            yaw: old.yaw.wrapping_add(d.below(900) as u16),
            pitch: (d.below(9000) as i16) - 4500,
            down: if d.chance(0.3) { old.down ^ (1 << d.below(128)) } else { old.down },
            wheel: -(d.below(3) as i8),
            seen: old.seen + 16,
            ..old
        };
        list.push_back(old);
    }
    let mut w = Writer::new();
    write_presses(&mut w, &list);
    println!("{} bytes for {} presses", w.len(), 60);
    let b = w.done();
    let got = read_presses(&mut Reader::new(&b)).unwrap();
    assert!(got.iter().eq(list.range(29..)));
    // Doppelt so schnell wie die Uhr: Die Hälfte geht nicht
    let mut q = Queue::default();
    let mut n = 0;
    for step in 0..600u32 {
        q.push(
            (0..2).map(|k| Press { n: step * 2 + k + 1, dt: Press::units(1.0 / 60.0), ..Default::default() }).collect(),
        );
        q.earn(1.0 / 60.0);
        n += std::iter::from_fn(|| q.next()).count();
    }
    assert!((595..620).contains(&n), "{n}");
    for _ in 0..30_000 {
        let p: Vec<u8> = (0..d.below(60)).map(|_| d.next() as u8).collect();
        let _ = read_presses(&mut Reader::new(&p));
    }
}
#[test]
fn the_clock_runs_evenly_in_spite_of_jitter() {
    let (mut c, mut d) = (Clock::new(60.0, 30.0), Dice(5));
    let mut last: Option<f64> = None;
    let mut air: Vec<_> = (0..900).map(|k| (k * 33_333 + 40_000 + d.tail(8000.0) as u64, k as u32 * 2)).collect();
    air.sort();
    let (mut late, mut n, mut newest) = (0, 0, 0);
    for f in 0..144 * 28u64 {
        let now = f * 1_000_000 / 144 + 50_000;
        while let Some((_, t)) = air.first().copied().filter(|a| a.0 <= now) {
            air.remove(0);
            c.hear(t, now);
            newest = newest.max(t);
        }
        let Some(s) = c.show(now, 0.0) else { continue };
        if f > 300 {
            let step: f64 = s - last.unwrap();
            assert!((step - 60.0 / 144.0).abs() < 0.02, "{step}");
            (late, n) = (late + (s > newest as f64) as u32, n + 1);
        }
        last = Some(s);
    }
    assert!(late * 50 < n && c.delay < 90_000.0, "{late} of {n}, {} us", c.delay);
}
