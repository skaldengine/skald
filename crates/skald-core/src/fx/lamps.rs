//! Einige Teilchen leuchten wirklich: brennende Brocken, Sterne eines Feuerwerks. Was auf der Karte fliegt, kennt hier
//! niemand, also fliegen ein paar Lampen dieselbe Bahn wie die Teilchen ihres Stoßes, im Mittel an derselben Stelle.
use super::ribbon::Glow;
use crate::{effects::EmitterDesc, scene::Rng};
use glam::{Quat, Vec3};
use skald_render::{EffectBatch, EffectKind};

/// Mehr Lampen aus Teilchen zugleich hat eine Welt nicht
const MOST: usize = 32;

struct Lamp {
    nr: u64,
    born: f64,
    life: f32,
    pos: Vec3,
    vel: Vec3,
    kind: EffectKind,
    /// Farbe dieses einen Teilchens, so gewichtet, dass die hellste Stelle ihres Verlaufs 1 ist
    shade: [f32; 3],
    power: f32,
    range: f32,
    fog: f32,
}
#[derive(Default)]
pub(super) struct Lamps {
    all: Vec<Lamp>,
    nr: u64,
}
impl Lamps {
    /// `b` ist gerade entstanden, zur Zeit `born`
    pub fn add(&mut self, e: &EmitterDesc, kind: EffectKind, b: &EffectBatch, born: f64, r: &mut Rng) {
        let Some(d) = e.light.as_ref().filter(|_| b.count > 0) else { return };
        // Ein Stoß bekommt alle auf einmal, ein Strom so viele, dass im Mittel `count` zugleich brennen
        let want = if b.span > 0.0 {
            (b.span / (e.life[0] + e.life[1]) * 2.0 * d.count as f32 + r.f()) as usize
        } else {
            d.count as usize
        };
        let peak = (0..=15).map(|i| bright(&kind, i as f32 / 15.0)).fold(1e-3, f32::max);
        for _ in 0..want.min(b.count as usize).min(MOST - self.all.len()) {
            let ((pos, vel), own) = (thrown(b, r), kind.shade(r.f()));
            self.nr += 1;
            self.all.push(Lamp {
                nr: self.nr,
                born,
                life: r.range(e.life[0], e.life[1]),
                pos,
                vel,
                kind,
                shade: std::array::from_fn(|i| own[i] * b.tint[i] / peak),
                power: d.power / d.count.max(1) as f32,
                range: d.range,
                fog: d.fog,
            });
        }
    }
    pub fn step(&mut self, now: f64) {
        self.all.retain(|l| now - l.born < l.life as f64);
    }
    pub fn inherit(&mut self, old: &mut Lamps, by: Vec3) {
        *self = std::mem::take(old);
        self.all.iter_mut().for_each(|l| l.pos += by);
    }
    /// Dazu, wie sehr sie den Nebel erhellen, und eine Zahl, an der man sie wiedererkennt. `floor`: Höhe des Bodens
    pub fn glows(&self, now: f64, floor: &dyn Fn(f32, f32) -> f32) -> impl Iterator<Item = (Glow, f32, u64)> {
        self.all.iter().map(move |l| {
            let t = (now - l.born) as f32;
            let mut p = l.pos + flown(l.vel, l.kind.gravity, l.kind.drag, t);
            // Dort bliebe das Teilchen liegen oder spränge wieder hoch
            p.y = p.y.max(floor(p.x, p.z) + 0.05);
            let (c, _) = l.kind.over(t / l.life);
            ((p, std::array::from_fn(|i| c[i] * c[3] * l.shade[i]), l.power, l.range), l.fog, l.nr)
        })
    }
}
/// Wo ein Teilchen des Stoßes beginnt und wohin es fliegt, so verteilt wie auf der Karte
pub(super) fn thrown(b: &EffectBatch, r: &mut Rng) -> (Vec3, Vec3) {
    let mut cube = || Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
    let ball = |v: Vec3| v.normalize_or_zero() * v.length().min(1.0);
    let (at, any) = (cube(), ball(cube()));
    let at = match b.shape {
        0 => at,
        2 => at.with_y(0.0).normalize_or(Vec3::X).with_y(at.y),
        _ => ball(at),
    };
    let (from, rot) = (at * Vec3::from(b.area), Quat::from_array(b.rot));
    // Beginnen alle an einem Punkt, zeigt ihr Zufall, wo außen ist
    let out = from.normalize_or(at.normalize_or_zero()) * b.outward * r.range(0.5, 1.2);
    let vel = Vec3::from(b.vel) * r.range(0.72, 1.22) + any * b.spread + out;
    (Vec3::from(b.pos) + rot * from - Vec3::from(b.step) * r.f(), rot * vel)
}
/// Hellster Kanal zu einer Zeit ihres Lebens
fn bright(k: &EffectKind, q: f32) -> f32 {
    let (c, _) = k.over(q);
    c[0].max(c[1]).max(c[2]) * c[3]
}
/// Weg eines Teilchens nach `t` Sekunden mit Schwere und Luftwiderstand
pub fn flown(vel: Vec3, gravity: f32, drag: f32, t: f32) -> Vec3 {
    let g = Vec3::Y * -gravity;
    if drag < 1e-3 {
        return vel * t + g * t * t * 0.5;
    }
    let end = g / drag;
    end * t + (vel - end) * (1.0 - (-drag * t).exp()) / drag
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::LampsDesc;
    #[test]
    fn falls_like_the_steps_of_the_card() {
        let (v, g, k) = (Vec3::new(3.0, 5.0, 0.0), 9.8, 1.4);
        let (mut p, mut s, dt) = (Vec3::ZERO, v, 1.0 / 2000.0);
        for _ in 0..2000 {
            s.y -= g * dt;
            s *= (-k * dt).exp();
            p += s * dt;
        }
        assert!(p.distance(flown(v, g, k, 1.0)) < 0.02, "{p} {}", flown(v, g, k, 1.0));
        assert!(flown(v, g, 0.0, 1.0).distance(Vec3::new(3.0, 0.1, 0.0)) < 1e-4);
    }
    #[test]
    fn a_burst_shares_its_light_and_a_stream_keeps_it_up() {
        let light = Some(LampsDesc { count: 4, power: 100.0, ..Default::default() });
        let e = EmitterDesc {
            color: [8.0, 4.0, 1.0, 1.0],
            fade: [0.0, 0.0],
            life: [1.0, 1.0],
            light,
            ..Default::default()
        };
        let (mut l, mut r, kind) = (Lamps::default(), Rng(1), e.kind(None));
        l.add(&e, kind, &EffectBatch { count: 200, ..e.batch(0) }, 0.0, &mut r);
        let all: Vec<_> = l.glows(0.5, &|_, _| 7.0).collect();
        let sum: f32 = all.iter().map(|((_, c, power, _), ..)| c[0] * power).sum();
        assert!(all.len() == 4 && (sum - 100.0).abs() < 1.0, "{sum}");
        assert!(all.iter().all(|((p, ..), ..)| p.y >= 7.0));
        let mut most = 0;
        for i in 0..600 {
            let now = i as f64 / 60.0;
            l.add(&e, kind, &EffectBatch { count: 9, span: 1.0 / 60.0, ..e.batch(0) }, now, &mut r);
            l.step(now);
            most = most.max(l.all.len());
        }
        assert!((3..=14).contains(&most), "{most}");
    }
}
