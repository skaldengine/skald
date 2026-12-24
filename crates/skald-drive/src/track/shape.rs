//! Querschnitt der Straße: Fahrbahn, Linien, Kerbs, Streifen, Bankett. Und die Höhe, die das Gelände daneben haben soll.
use super::{
    desc::KerbKind,
    road::{Kerb, Place, Road, Station},
};
use crate::{
    smooth,
    surface::{Ground, Spot},
};
use glam::{Vec2, Vec3};
use std::cell::Cell;

/// Was an einer Stelle des Querschnitts liegt
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub y: f32,
    pub surface: u8,
    pub even: bool,
}
/// So weit läuft die Rückseite eines Kerbs aus
const BACK: f32 = 0.14;

impl Kerb {
    /// 0 bis 1: An den Enden steigt er aus der Straße
    pub fn rise(&self, r: &Road, s: f32) -> f32 {
        let a = if r.desc.closed { (s - self.from).rem_euclid(r.len) } else { s - self.from };
        let l = self.to - self.from;
        smooth(0.0, 1.6, a) * smooth(0.0, 1.6, l - a)
    }
    /// Höhe bei `x` (0 an der Straße, 1 außen)
    pub fn height(&self, x: f32, s: f32) -> f32 {
        let (h, d) = (self.desc.height, &self.desc);
        match d.kind {
            KerbKind::Flat => h * x,
            // Querrippen: vorn flach, hinten steil, sie singen unter dem Reifen
            KerbKind::Ridges => {
                let p = (s / 0.5).fract();
                h * x + 0.35 * h * smooth(0.02, 0.25, x) * (smooth(0.0, 0.75, p) - smooth(0.8, 1.0, p))
            }
            KerbKind::Sausage => {
                h * 0.4 * x + h * 1.6 * (smooth(0.45, 0.68, x) - smooth(0.78, 0.98, x)) + h * 0.2 * smooth(0.9, 1.0, x)
            }
        }
    }
}
impl Road {
    pub fn cut(&self, c: &Station, s: f32, t: f32) -> Cut {
        let side = (t > 0.0) as usize;
        let e = t.abs() - c.half;
        let base = c.p.y - t * c.bank;
        let line = self.desc.lines.edge;
        if e <= 0.0 {
            let paint = line > 0.0 && e > -0.1 - line && e < -0.1;
            return Cut { y: base, surface: self.surfaces[if paint { 3 } else { 0 }], even: e < -0.6 };
        }
        // Neben der Straße fällt der Boden etwas ab
        let fall = 0.035 * e;
        let mut from = 0.0;
        if c.kerb[side] > 0 {
            let k = &self.kerbs[c.kerb[side] as usize - 1];
            let (w, rise) = (k.desc.width, k.rise(self, s));
            if e < w {
                let y = base - fall * 0.3 + k.height(e / w, s) * rise;
                return Cut { y, surface: self.surfaces[2], even: false };
            }
            from = k.height(1.0, s) * rise * (1.0 - smooth(0.0, BACK, e - w));
        }
        let hit = |p: &&super::road::Patch| {
            p.side == side && e >= p.gap && e < p.gap + p.width && self.within(s, p.from, p.to)
        };
        let surface = self.patches.iter().find(hit).map_or(self.surfaces[1], |p| p.surface);
        Cut { y: base - fall + from, surface, even: false }
    }
    /// Liegt bei `s`, `t` nur das Bankett, und ist es weich?
    pub fn soft_verge(&self, s: f32, t: f32) -> bool {
        let hard = ["asphalt", "concrete", "cobbles", "metal", "wood"].contains(&self.desc.verge.as_str());
        !hard && self.cut(&self.at(s), s, t).surface == self.surfaces[1]
    }
    /// Höhe und Normale der Straße. Nichts, wo ihr eigener Boden aufhört
    pub fn surface(&self, p: Vec3) -> Option<(f32, Vec3, Cut, Place)> {
        self.surface_at(self.place(p)?)
    }
    fn surface_at(&self, at: Place) -> Option<(f32, Vec3, Cut, Place)> {
        let c = self.at(at.s);
        if at.t.abs() > c.half + c.out[(at.t > 0.0) as usize] {
            return None;
        }
        let cut = self.cut(&c, at.s, at.t);
        const D: f32 = 0.02;
        let across = if cut.even {
            -c.bank
        } else {
            (self.cut(&c, at.s, at.t + D).y - self.cut(&c, at.s, at.t - D).y) / (2.0 * D)
        };
        let along = if cut.even {
            c.slope
        } else {
            // Beide Stationen, sonst fehlt die Steigung der Kerbs an ihren Enden
            let (a, b) = (self.wrap(at.s - D), self.wrap(at.s + D));
            (self.cut(&self.at(b), b, at.t).y - self.cut(&self.at(a), a, at.t).y) / (2.0 * D)
        };
        let along = along / (1.0 - c.k * at.t).max(0.25);
        let g = c.t * along + c.right() * across;
        Some((cut.y, Vec3::new(-g.x, 1.0, -g.y).normalize(), cut, at))
    }
    /// Höhe, die das Gelände bei (x, z) haben soll, wenn es ohne Straße `ground` wäre: unter der Straße etwas tiefer,
    /// daneben gleich hoch, über `blend` Meter läuft es aus
    pub fn carve(&self, x: f32, z: f32, ground: f32) -> f32 {
        let (mut sum, mut weight, mut take) = (0.0, 0.0, 0.0f32);
        for at in self.places(x, z) {
            let c = self.at(at.s);
            let side = (at.t > 0.0) as usize;
            let out = c.half + c.out[side];
            let past = at.t.abs() - out;
            let y = self.cut(&c, at.s, at.t.signum() * at.t.abs().min(out)).y;
            if past <= 0.0 {
                return y - 0.35 * smooth(0.0, -1.5, past);
            }
            let k = 1.0 - smooth(0.0, self.desc.blend.max(0.1), past);
            let w = k / (past * past + 0.05);
            (sum, weight) = (sum + y * w, weight + w);
            take = take.max(k);
        }
        if weight <= 0.0 { ground } else { ground + (sum / weight - ground) * take }
    }
    /// Meter bis zum eigenen Boden der Straße mit Bankett und Auslauf, darauf negativ. Weit weg: sehr viel
    pub fn outside(&self, x: f32, z: f32) -> f32 {
        let past = |at: &Place| {
            let c = self.at(at.s);
            at.t.abs() - c.half - c.out[(at.t > 0.0) as usize]
        };
        self.places(x, z).iter().map(past).fold(f32::MAX, f32::min)
    }
    /// Stelle neben der Straße: `share` 0 bis 1 entlang, `side` −1 bis 1 quer, bis `far` Meter neben ihrem Boden
    pub fn verge(&self, share: f32, side: f32, far: f32) -> Vec2 {
        let c = self.at(self.wrap(share * self.len));
        let t = side.signum() * (c.half + c.out[(side > 0.0) as usize] + side.abs() * far);
        Vec2::new(c.p.x, c.p.z) + c.right() * t
    }
    pub fn point(&self, s: f32, t: f32) -> Vec3 {
        let c = self.at(s);
        let p = Vec2::new(c.p.x, c.p.z) + c.right() * t;
        Vec3::new(p.x, self.cut(&c, self.wrap(s), t).y, p.y)
    }
}
impl Road {
    /// Strahl nach unten. `last` merkt sich, wo entlang der Straße der vorige ankam: Räder eines Autos tasten Hunderte
    /// Male in der Sekunde fast dieselbe Stelle ab. Ohne vorigen steht `NAN` darin
    pub fn cast_near(&self, from: Vec3, dir: Vec3, max: f32, last: &Cell<f32>) -> Option<Spot> {
        if dir.y > -0.05 {
            return None;
        }
        let mut dist = 0.0;
        let mut found = None;
        for k in 0..3 {
            let p = from + dir * dist;
            let s = last.get();
            let at = if s.is_nan() { self.place(p) } else { self.place_near(p, s) }?;
            last.set(at.s);
            let (y, n, cut, _) = self.surface_at(at)?;
            if k == 0 && from.y < y {
                return None;
            }
            let lean = n.dot(dir);
            if lean > -0.02 {
                return None;
            }
            let go = (Vec3::new(p.x, y, p.z) - p).dot(n) / lean;
            dist += go;
            found = Some((n, cut));
            if go.abs() < 2e-4 {
                break;
            }
        }
        let (normal, cut) = found?;
        ((0.0..=max).contains(&dist)).then_some(Spot {
            dist,
            normal,
            surface: cut.surface,
            grip: 1.0,
            wet: 0.0,
            even: cut.even,
            who: 0,
            vel: Vec3::ZERO,
        })
    }
}
/// Eine Straße, auf der ein einzelnes Auto rollt
pub struct Lane<'a> {
    road: &'a Road,
    last: Cell<f32>,
}
impl<'a> Lane<'a> {
    pub fn new(road: &'a Road) -> Self {
        Self { road, last: Cell::new(f32::NAN) }
    }
}
impl Ground for Lane<'_> {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        self.road.cast_near(from, dir, max, &self.last)
    }
}
impl Ground for Road {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        self.cast_near(from, dir, max, &Cell::new(f32::NAN))
    }
}
