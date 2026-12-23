//! Keime nach einem Muster, für Scheiben: Fensterglas springt in Strahlen um eine Mitte, gehärtetes zerfällt in Krümel.
use super::{
    Dice,
    solid::{Solid, flat},
};
use glam::{DVec2, DVec3};
use std::f64::consts::{PI, TAU};

/// Die Scheibe als Rechteck in ihrer Ebene
struct Plate {
    mid: DVec3,
    x: DVec3,
    y: DVec3,
    lo: DVec2,
    hi: DVec2,
}
impl Plate {
    fn of(s: &Solid) -> Self {
        let cross = |k: usize| (s[k].v[1].o - s[k].v[0].o).cross(s[k].v[2].o - s[k].v[0].o);
        // Vorder- und Rückseite heben sich auf: Alles zählt in Richtung des größten Dreiecks
        let big = (0..s.len()).map(cross).max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let big = big.unwrap_or(DVec3::Z);
        let n = (0..s.len()).map(cross).map(|c| if c.dot(big) < 0.0 { -c } else { c }).sum::<DVec3>();
        let (x, y) = flat(n.normalize_or(DVec3::Z));
        let area = s.iter().map(|t| t.area()).sum::<f64>().max(1e-12);
        let mid = s.iter().map(|t| t.mid() * t.area()).sum::<DVec3>() / area;
        let spots = s.iter().flat_map(|t| &t.v).map(|c| DVec2::new((c.o - mid).dot(x), (c.o - mid).dot(y)));
        let (lo, hi) = spots.fold((DVec2::MAX, DVec2::MIN), |(l, h), p| (l.min(p), h.max(p)));
        Self { mid, x, y, lo, hi }
    }
    fn at(&self, p: DVec2) -> DVec3 {
        self.mid + self.x * p.x + self.y * p.y
    }
    fn holds(&self, p: DVec2, over: f64) -> bool {
        p.cmpge(self.lo - over).all() && p.cmple(self.hi + over).all()
    }
}

/// Lange Splitter in Ringen um eine Mitte, nach außen immer größer
pub(super) fn star(s: &Solid, n: usize, dice: &mut Dice) -> Vec<DVec3> {
    let e = Plate::of(s);
    let half = (e.hi - e.lo).max(DVec2::splat(1e-6)) * 0.5;
    let c = (e.lo + e.hi) * 0.5 + half * DVec2::new(dice.next() - 0.5, dice.next() - 0.5) * 0.5;
    let far = (e.hi - c).max(c - e.lo).length();
    // Der Kreis um die Ecken ist größer als die Scheibe, was daneben liegt, fällt weg
    let all = n as f64 * (PI * far * far / (4.0 * half.x * half.y)).clamp(1.0, 1.5);
    let rings = (all / 5.0).sqrt().round().clamp(1.0, 9.0);
    let rays = (all / rings).round().max(5.0);
    // Risse laufen gerade durch alle Ringe, deshalb behält ein Strahl seine Richtung
    let ways: Vec<f64> = (0..rays as usize).map(|k| (k as f64 + (dice.next() - 0.5) * 0.7) / rays * TAU).collect();
    let mut out = vec![e.at(c)];
    for k in 0..rings as usize {
        for w in &ways {
            let r = far * ((k as f64 + 0.6 + (dice.next() - 0.5) * 0.5) / rings).powf(1.7);
            let p = c + DVec2::from_angle(w + (dice.next() - 0.5) * 0.2 / rays * TAU) * r;
            if e.holds(p, 0.0) {
                out.push(e.at(p));
            }
        }
    }
    out
}

/// Lauter gleich große Krümel
pub(super) fn crumbs(s: &Solid, n: usize, dice: &mut Dice) -> Vec<DVec3> {
    let e = Plate::of(s);
    let size = (e.hi - e.lo).max(DVec2::splat(1e-6));
    let step = (size.x * size.y / n as f64 / 0.866).sqrt();
    // Eine schmale Leiste bräuchte sonst beliebig viele
    let count = |x: f64| (x / step).ceil().min(n as f64) as usize;
    let mut out = vec![];
    for y in 0..=count(size.y / 0.866) {
        for x in 0..=count(size.x) {
            let off = DVec2::new(dice.next() - 0.5, dice.next() - 0.5) * 0.5;
            let p = e.lo + (DVec2::new(x as f64 + (y & 1) as f64 * 0.5, y as f64 * 0.866) + off) * step;
            if e.holds(p, step * 0.2) {
                out.push(e.at(p));
            }
        }
    }
    out
}
