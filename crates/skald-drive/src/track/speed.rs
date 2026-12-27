use super::line::Line;
use crate::{CarDesc, G, along, desc::TyreDesc};

#[derive(Clone, Debug)]
pub struct Skill {
    pub side: f32,
    pub brake: f32,
    pub drive: f32,
    pub mass: f32,
    pub drag: f32,
    pub down: f32,
    pub fast: Vec<[f32; 2]>,
    pub pull: Vec<[f32; 2]>,
    pub single: bool,
}
impl Skill {
    pub fn of(d: &CarDesc, t: &[TyreDesc; 2], wet: f32) -> Self {
        let share = d.balance;
        let side = Self::corner(d, t, 0.0);
        let mu = t[0].grip * share + t[1].grip * (1.0 - share);
        let damp = 1.0 - (1.0 - (t[0].wet + t[1].wet) * 0.5) * wet.clamp(0.0, 1.0);
        let one = d.lean.map(|l| l.most.to_radians().tan());
        let shift = |arm: f32| (1.0 - (t[0].load + t[1].load) * 0.5 * (mu * d.centre / arm).min(1.0) * 0.8).max(0.5);
        let front = d.drive.share();
        let split = match front {
            f if f >= 1.0 => (share - mu * 0.5 * d.centre / d.wheelbase).max(0.2),
            f if f <= 0.0 => (1.0 - share + mu * 0.7 * d.centre / d.wheelbase).min(1.0),
            _ => 0.95,
        };
        let brake = mu * damp * shift(d.wheelbase) * 0.96;
        let (side, brake, split) = match one {
            None => (side, brake, split),
            Some(most) => {
                let brake = brake.min((1.0 - share) * d.wheelbase / d.centre * 0.85);
                let lift = share * d.wheelbase / d.centre * 0.85;
                ((mu * 0.9).min(most * 0.97), brake, split.min(lift / brake))
            }
        };
        let radius = d.front.radius * front + d.rear.radius * (1.0 - front);
        let (e, g) = (&d.engine, &d.gearbox);
        let pull = (0..=60)
            .map(|k| {
                let v = k as f32 * 2.0;
                let best = (1..=g.gears.len() as i32).map(|n| {
                    let rpm = v / radius * g.ratio(n) * 60.0 / std::f32::consts::TAU;
                    let rpm = if n == 1 { rpm.max(e.limit * 0.45) } else { rpm };
                    if rpm > e.limit { 0.0 } else { along(&e.torque, rpm) * g.ratio(n) * g.efficiency / radius }
                });
                [v, best.fold(0.0, f32::max)]
            })
            .collect();
        Self {
            side: side * damp,
            brake,
            drive: split,
            mass: d.mass,
            drag: 0.6 * d.aero.drag,
            down: 0.6 * (d.aero.front + d.aero.rear),
            fast: if one.is_some() { vec![[0.0, 1.0]] } else { Self::fast(d, t) },
            pull,
            single: one.is_some(),
        }
    }
    pub fn keeps(&self, v: f32) -> f32 {
        along(&self.fast, v)
    }
    fn fast(d: &CarDesc, t: &[TyreDesc; 2]) -> Vec<[f32; 2]> {
        let still = Self::corner(d, t, 0.0);
        let press = |v: f32| (1.0 + 0.6 * (d.aero.front + d.aero.rear) * v * v / (d.mass * G)).max(0.1);
        let part = |v: f32| (Self::corner(d, t, v) / (still * press(v))).min(1.0);
        (0..=24).map(|k| k as f32 * 5.0).map(|v| [v, part(v)]).collect()
    }
    fn corner(d: &CarDesc, t: &[TyreDesc; 2], v: f32) -> f32 {
        let axles = [&d.front, &d.rear];
        let share = [d.balance, 1.0 - d.balance];
        let stiff = axles.map(|a| (a.spring + a.bar) * a.track * a.track);
        let wing = [d.aero.front, d.aero.rear].map(|a| 0.6 * a * v * v / (d.mass * G));
        let most = 4.0 * (1.0 + (wing[0] + wing[1]).max(0.0));
        let arm = d.centre - axles[0].roll_centre * share[0] - axles[1].roll_centre * share[1];
        let holds = |a: f32| {
            (0..2).all(|i| {
                let (x, own) = (axles[i], share[i] * 0.5);
                let roll = arm * stiff[i] / (stiff[0] + stiff[1]) + share[i] * x.roll_centre;
                let load = (1.0 + wing[i] / share[i]).max(0.1);
                let moved = (a * roll / x.track).min(own * load) / own;
                let mu = |l: f32| l * (1.0 - t[i].load * (l - 1.0).min(3.0) * if l > 1.0 { 1.0 } else { 0.7 });
                t[i].grip * (mu(load + moved) + mu(load - moved)) * 0.5 >= a
            })
        };
        let (mut low, mut high) = (0.1, most);
        for _ in 0..20 {
            let mid = (low + high) * 0.5;
            if holds(mid) { low = mid } else { high = mid }
        }
        low * 0.95
    }
}
#[derive(Clone, Debug, Default)]
pub struct Pace {
    pub v: Vec<f32>,
    pub time: Vec<f32>,
    pub lap: f32,
}
pub fn pace(l: &Line, c: &Skill, level: f32, grip: &dyn Fn(usize) -> f32) -> Pace {
    let n = l.t.len();
    let top = c.pull.last().map_or(100.0, |p| p[0]);
    let part = |i: usize| grip(i) * level;
    let mut v: Vec<f32> = (0..n)
        .map(|i| {
            let (k, b) = (l.k[i].abs(), l.bank[i] * l.k[i].signum());
            let holds = |v: f32| {
                let mu = c.side * c.keeps(v) * part(i);
                let need = k * (1.0 - mu * b) - mu * (l.up[i] + c.down / c.mass);
                if need < 1e-5 { top } else { (G * (mu + b).max(0.05) / need).sqrt().min(top) }
            };
            let (mut low, mut high) = (0.0, holds(0.0));
            if holds(high) >= high {
                return high;
            }
            for _ in 0..14 {
                let mid = (low + high) * 0.5;
                if holds(mid) >= mid { low = mid } else { high = mid }
            }
            low
        })
        .collect();
    (0..n).for_each(|i| {
        if l.up[i] < -1e-4 {
            v[i] = v[i].min((G * 0.85 * level.min(1.0) / -l.up[i]).sqrt());
        }
    });
    let hold = |i: usize, v: f32, mu: f32| {
        let press = (G + v * v * (l.up[i] + c.down / c.mass)).max(0.5);
        let side =
            (v * v * l.k[i].abs() - G * l.bank[i] * l.k[i].signum()).max(0.0) / (c.side * c.keeps(v) * part(i) * press);
        let round = (1.0 - side * side).max(0.0).sqrt();
        let left = if c.single { (round + (1.0 - side).max(0.0)) * 0.5 } else { round };
        mu * part(i) * press * left
    };
    let turns = if l.closed { 2 } else { 1 };
    if !l.closed {
        v[0] = v[0].min(3.0);
    }
    for k in (0..n * turns).rev() {
        let i = k % n;
        let j = if i + 1 < n {
            i + 1
        } else if l.closed {
            0
        } else {
            continue;
        };
        let a = hold(i, v[j].min(v[i]), c.brake) + c.drag * v[j] * v[j] / c.mass + G * l.slope[i];
        v[i] = v[i].min((v[j] * v[j] + 2.0 * a.max(0.3) * l.dist[i]).sqrt());
    }
    for k in 0..n * turns {
        let i = k % n;
        let j = if i + 1 < n {
            i + 1
        } else if l.closed {
            0
        } else {
            continue;
        };
        let a = (along(&c.pull, v[i]) / c.mass).min(hold(i, v[i], c.brake * c.drive));
        let a = a - c.drag * v[i] * v[i] / c.mass - G * l.slope[i];
        v[j] = v[j].min((v[i] * v[i] + 2.0 * a * l.dist[i]).max(4.0).sqrt());
    }
    let mut p = Pace { v, time: vec![0.0], lap: 0.0 };
    for i in 0..n {
        let j = if i + 1 < n { i + 1 } else { 0 };
        if i + 1 < n || l.closed {
            p.lap += 2.0 * l.dist[i] / (p.v[i] + p.v[j]).max(0.5);
        }
        if i + 1 < n {
            p.time.push(p.lap);
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Surfaces,
        track::{Road, TrackDesc, line},
    };

    #[test]
    fn short_bends_stay_as_quick_as_they_were() {
        for text in [include_str!("../../tests/ring.toml"), include_str!("../../tests/loop.toml")] {
            let r = Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
            for name in ["hatchback", "muscle", "gt", "rally", "kart", "truck", "bike"] {
                let (d, t) = CarDesc::preset(name).unwrap();
                let l = line::best(&r, d.lane() * 0.5 + 0.35);
                let new = Skill::of(&d, &t, 0.0);
                let old = Skill { fast: vec![[0.0, 1.0]], ..new.clone() };
                let [new, old] = [new, old].map(|s| pace(&l, &s, 0.95, &|_| 1.0).lap);
                println!("{name}: {old:.2} s, now {new:.2} s");
                assert!((0.9999..1.015).contains(&(new / old)), "{name}: {old:.2} s, now {new:.2} s");
            }
        }
    }
    #[test]
    fn a_wing_is_worth_less_than_its_weight() {
        let (mut d, t) = CarDesc::preset("gt").unwrap();
        assert!((0.9..0.99).contains(&Skill::of(&d, &t, 0.0).keeps(60.0)));
        (d.aero.front, d.aero.rear) = (1.8, 2.8);
        let s = Skill::of(&d, &t, 0.0);
        assert!(s.keeps(0.0) == 1.0 && s.keeps(20.0) > 0.95 && s.keeps(70.0) < 0.85);
        (d.aero.front, d.aero.rear) = (0.0, 0.0);
        assert!(Skill::of(&d, &t, 0.0).keeps(90.0) == 1.0);
    }
}
