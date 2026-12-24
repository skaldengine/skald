//! Wie schnell es auf einer Linie geht: in jeder Kurve so schnell, wie die Reifen halten, davor rechtzeitig bremsen,
//! danach so stark beschleunigen, wie Motor und Reifen hergeben.
use super::line::Line;
use crate::{CarDesc, G, along, desc::TyreDesc};

/// Was ein Auto kann, auf das Nötigste gebracht
#[derive(Clone, Debug)]
pub struct Skill {
    /// Reibung quer und beim Bremsen
    pub side: f32,
    pub brake: f32,
    /// Reibung der angetriebenen Räder als Anteil des Ganzen
    pub drive: f32,
    pub mass: f32,
    /// Luft: Bremse und Abtrieb je v²
    pub drag: f32,
    pub down: f32,
    /// Zugkraft in N über m/s
    pub pull: Vec<[f32; 2]>,
    /// Auf einer Spur: Wer bremst, macht das Hinterrad leicht, und das muss trotzdem seinen Teil der Kurve halten
    pub single: bool,
}
impl Skill {
    pub fn of(d: &CarDesc, t: &[TyreDesc; 2], wet: f32) -> Self {
        let share = d.balance;
        let side = Self::corner(d, t);
        let mu = t[0].grip * share + t[1].grip * (1.0 - share);
        let damp = 1.0 - (1.0 - (t[0].wet + t[1].wet) * 0.5) * wet.clamp(0.0, 1.0);
        // In Kurven und beim Bremsen verliert, wer viel Last verlagert
        let one = d.lean.map(|l| l.most.to_radians().tan());
        let shift = |arm: f32| (1.0 - (t[0].load + t[1].load) * 0.5 * (mu * d.centre / arm).min(1.0) * 0.8).max(0.5);
        let front = d.drive.share();
        let split = match front {
            f if f >= 1.0 => (share - mu * 0.5 * d.centre / d.wheelbase).max(0.2),
            f if f <= 0.0 => (1.0 - share + mu * 0.7 * d.centre / d.wheelbase).min(1.0),
            _ => 0.95,
        };
        // Ein Motorrad legt sich so weit, wie Reifen und Rasten es lassen, und steigt oder überschlägt sich vorher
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
            pull,
            single: one.is_some(),
        }
    }
    /// Querbeschleunigung in g, bis die erste Achse aufgibt: Wer außen mehr Last trägt, verliert Haftung
    fn corner(d: &CarDesc, t: &[TyreDesc; 2]) -> f32 {
        let axles = [&d.front, &d.rear];
        let share = [d.balance, 1.0 - d.balance];
        let stiff = axles.map(|a| (a.spring + a.bar) * a.track * a.track);
        let arm = d.centre - axles[0].roll_centre * share[0] - axles[1].roll_centre * share[1];
        let holds = |a: f32| {
            (0..2).all(|i| {
                let (x, own) = (axles[i], share[i] * 0.5);
                let roll = arm * stiff[i] / (stiff[0] + stiff[1]) + share[i] * x.roll_centre;
                let moved = (a * roll / x.track).min(own) / own;
                let mu = |l: f32| l * (1.0 - t[i].load * (l - 1.0) * if l > 1.0 { 1.0 } else { 0.7 });
                t[i].grip * (mu(1.0 + moved) + mu(1.0 - moved)) * 0.5 >= a
            })
        };
        let (mut low, mut high) = (0.1, 4.0);
        for _ in 0..20 {
            let mid = (low + high) * 0.5;
            if holds(mid) { low = mid } else { high = mid }
        }
        // Sturz, Vorspur und der Antrieb kosten auch etwas
        low * 0.95
    }
}
#[derive(Clone, Debug, Default)]
pub struct Pace {
    /// Tempo je Punkt der Linie, m/s
    pub v: Vec<f32>,
    /// Sekunden bis zu jedem Punkt und für die ganze Runde
    pub time: Vec<f32>,
    pub lap: f32,
}
/// `level`: 1 = alles, was die Reifen hergeben. `grip`: Haftung des Belags je Punkt
pub fn pace(l: &Line, c: &Skill, level: f32, grip: &dyn Fn(usize) -> f32) -> Pace {
    let n = l.t.len();
    let top = c.pull.last().map_or(100.0, |p| p[0]);
    let part = |i: usize| grip(i) * level;
    let mut v: Vec<f32> = (0..n)
        .map(|i| {
            let (k, b) = (l.k[i].abs(), l.bank[i] * l.k[i].signum());
            let mu = c.side * part(i);
            let need = k * (1.0 - mu * b) - mu * (l.up[i] + c.down / c.mass);
            if need < 1e-5 { top } else { (G * (mu + b).max(0.05) / need).sqrt().min(top) }
        })
        .collect();
    // Über Kuppen nicht abheben, und wer vorsichtig fährt, bleibt weiter davon weg
    (0..n).for_each(|i| {
        if l.up[i] < -1e-4 {
            v[i] = v[i].min((G * 0.85 * level.min(1.0) / -l.up[i]).sqrt());
        }
    });
    let hold = |i: usize, v: f32, mu: f32| {
        let press = (G + v * v * (l.up[i] + c.down / c.mass)).max(0.5);
        let side = (v * v * l.k[i].abs() - G * l.bank[i] * l.k[i].signum()).max(0.0) / (c.side * part(i) * press);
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
