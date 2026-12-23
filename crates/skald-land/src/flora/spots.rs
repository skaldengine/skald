//! Pflanzen eines Rechtecks ausrechnen.
use super::{Flora, Kind};
use crate::{
    land::Land,
    noise::{hash, next, smooth},
};
use glam::{Vec2, Vec3};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// Bleibt für immer dieselbe: Art und Platz im Raster
    pub id: u64,
    pub kind: u16,
    /// Welches ihrer Modelle
    pub model: u16,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// Breite im Verhältnis zur Höhe
    pub girth: f32,
    /// 0 bis 1: wo sie zwischen den Farben ihrer Art liegt
    pub hue: f32,
    /// Wohin sie sich neigt, als x und z ihrer Senkrechten
    pub lean: Vec2,
}
impl Plant {
    /// Größe in ihren eigenen Richtungen
    pub fn size(&self) -> Vec3 {
        Vec3::new(self.girth, 1.0, self.girth) * self.scale
    }
}
/// Ein Platz, an dem etwas stehen könnte
#[derive(Clone, Copy)]
struct Spot {
    p: Vec2,
    dice: u32,
    rank: u32,
    chance: f32,
    scale: f32,
    /// Boden der Höhle, in der er liegt
    den: Option<f32>,
}
/// Gleich weit in beide Richtungen, passt in 27 Bit
const HALF: i32 = 1 << 26;
/// Damit fallen die Würfel für das Aussehen anders als die für den Platz
const LOOKS: u32 = 0x5BD1_E995;

/// Die dritte Zahl für das Aussehen, nach Modell und Drehung: ihre Größe. Die steht schon fest, wenn sie Platz sucht
fn third(dice: u32) -> f32 {
    let mut h = dice ^ LOOKS;
    (next(&mut h), next(&mut h), next(&mut h)).2
}

pub fn id(kind: usize, i: i32, j: i32) -> u64 {
    (kind as u64) << 56 | ((i + HALF) as u64 & 0x0FFF_FFFF) << 28 | ((j + HALF) as u64 & 0x0FFF_FFFF)
}

impl Flora {
    /// Alles in `lo`..`hi`. `far`: nur Arten, die man von so weit noch sieht
    pub fn plants(&self, land: &Land, lo: Vec2, hi: Vec2, far: f32, cut: &HashSet<u64>) -> Vec<Plant> {
        self.some(land, lo, hi, &|k| k.desc.far >= far, cut)
    }
    /// Alles in `lo`..`hi` von diesen Arten
    pub fn some(
        &self,
        land: &Land,
        lo: Vec2,
        hi: Vec2,
        which: &dyn Fn(&Kind) -> bool,
        cut: &HashSet<u64>,
    ) -> Vec<Plant> {
        let mut out = vec![];
        for (k, kind) in self.kinds.iter().enumerate().filter(|k| which(k.1)) {
            for s in self.kind(land, k, lo, hi) {
                let c = (s.p / kind.desc.spacing).floor();
                let id = id(k, c.x as i32, c.y as i32);
                if !cut.contains(&id) {
                    out.push(self.grow(land, k, &s, id));
                }
            }
        }
        out
    }
    /// Eine Pflanze nach ihrer Nummer
    pub fn plant(&self, land: &Land, id: u64) -> Option<Plant> {
        let k = (id >> 56) as usize;
        let step = self.kinds.get(k)?.desc.spacing;
        let c = |v: u64| (v & 0x0FFF_FFFF) as i32 - HALF;
        let lo = Vec2::new(c(id >> 28) as f32, c(id) as f32) * step;
        let own = |o: &Kind| std::ptr::eq(o, &self.kinds[k]);
        self.some(land, lo - 0.01, lo + step + 0.01, &own, &HashSet::new()).into_iter().find(|p| p.id == id)
    }
    fn grow(&self, land: &Land, k: usize, s: &Spot, id: u64) -> Plant {
        let d = &self.kinds[k].desc;
        let mut h = s.dice ^ LOOKS;
        let mut dice = || next(&mut h);
        let model = (dice() * d.models.len() as f32) as usize;
        let yaw = dice() * 360.0;
        dice();
        let scale = s.scale;
        let g = if s.den.is_some() { Vec2::ZERO } else { land.setting().slope(s.p) * d.align };
        let tilt = Vec2::from_angle(dice() * std::f32::consts::TAU) * (d.tilt.to_radians().sin() * dice());
        let lean = (-g / (1.0 + g.length_squared()).sqrt() + tilt).clamp_length_max(0.95);
        // Im Wald drängen sich die Kronen, am Rand und auf der Wiese wachsen sie in die Breite
        let free = if d.far >= super::TREE { 1.0 - smooth(0.25, 0.7, land.canopy(s.p)) } else { 0.0 };
        let girth = (d.girth[0] + (d.girth[1] - d.girth[0]) * dice()) * (1.0 + d.spread * free);
        // Gruppen sind ähnlich gefärbt
        let hue = dice() * 0.5 + self.kinds[k].grove(s.p, 0xC01) * 0.5;
        let y = s.den.unwrap_or_else(|| land.height(s.p, land.desc.cell, crate::Use::Walk)) - d.sink * scale;
        Plant {
            id,
            kind: k as u16,
            model: model.min(d.models.len() - 1) as u16,
            pos: Vec3::new(s.p.x, y, s.p.y),
            yaw,
            scale,
            girth: girth.max(0.05),
            hue,
            lean,
        }
    }
    /// Überlebende Plätze einer Art in einem Rechteck
    fn kind(&self, land: &Land, k: usize, lo: Vec2, hi: Vec2) -> Vec<Spot> {
        let kind = &self.kinds[k];
        let step = kind.desc.spacing;
        let (a, b) = ((lo / step).floor().as_ivec2() - 1, (hi / step).floor().as_ivec2() + 1);
        // Um welche Eltern herum, und wovon hält sie Abstand?
        let grow = |far: f32| (lo - step - far, hi + step + far);
        let parents = kind.of.map(|o| {
            let far = kind.desc.within[1] * self.kinds[o].desc.scale[1];
            Near::new(self.kind(land, o, grow(far).0, grow(far).1), far.max(0.5))
        });
        if parents.as_ref().is_some_and(|p| p.cells.is_empty()) {
            return vec![];
        }
        let shy: Vec<Near> =
            kind.shy.iter().map(|(o, d)| Near::new(self.kind(land, *o, grow(*d).0, grow(*d).1), d.max(0.5))).collect();
        let n = (b - a + 1).as_uvec2();
        let all: Vec<Option<Spot>> = (0..n.x * n.y)
            .map(|q| {
                let (i, j) = (a.x + (q % n.x) as i32, a.y + (q / n.x) as i32);
                let mut dice = hash(i, j, kind.seed);
                let p =
                    (Vec2::new(i as f32, j as f32) + 0.06 + Vec2::new(next(&mut dice), next(&mut dice)) * 0.88) * step;
                let want = next(&mut dice);
                if want >= kind.share || kind.area.place(p) * kind.mask.place(p) <= 0.0 {
                    return None;
                }
                // Um ihre Eltern drängen sie sich, weiter weg werden sie weniger und kleiner
                let mut close = 1.0;
                if let Some(o) = &parents {
                    let (d, [from, to]) = (o.nearest(p), kind.desc.within);
                    if d < from || d > to {
                        return None;
                    }
                    close -= 0.75 * ((d - from) / (to - from).max(0.01)).powf(1.5);
                }
                if shy.iter().zip(&kind.shy).any(|(n, (_, far))| n.nearest(p) < *far) {
                    return None;
                }
                let mut facts = land.quick(p);
                // Vor dem Eingang fällt der Hang ab: Dort hinge der Boden der Höhle in der Luft
                let den = kind.desc.inside.then(|| land.den(p)).flatten().filter(|y| *y < facts.height + 0.3);
                if let Some(floor) = den {
                    (facts.height, facts.slope, facts.light) = (floor, 0.0, facts.light * 0.3);
                }
                let chance = self.chance(land, k, p, &facts, 1.0) * close;
                if want >= chance {
                    return None;
                }
                let scale = kind.stature(p, third(dice), chance);
                (den.is_some() || self.free(land, k, p, facts.height, scale)).then_some(Spot {
                    p,
                    dice,
                    rank: hash(i, j, kind.seed ^ 0x77),
                    chance,
                    scale,
                    den,
                })
            })
            .collect();
        // Stehen zwei zu dicht, weicht die mit der kleineren Zahl. Das hängt nur von den Nachbarn ab
        let gap = step * kind.close();
        let mut out = vec![];
        for (q, s) in all.iter().enumerate() {
            let Some(s) = s else { continue };
            let (i, j) = ((q as u32 % n.x) as i32, (q as u32 / n.x) as i32);
            if s.p.cmplt(lo).any() || s.p.cmpge(hi).any() {
                continue;
            }
            let beaten = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (i + x, j + y))).any(|(x, y)| {
                let inside = x >= 0 && y >= 0 && x < n.x as i32 && y < n.y as i32 && (x, y) != (i, j);
                inside
                    && all[(y as u32 * n.x) as usize + x as usize]
                        .is_some_and(|o| o.rank > s.rank && o.p.distance_squared(s.p) < gap * gap)
            });
            if !beaten {
                out.push(*s);
            }
        }
        out
    }
}
/// Schnell der nächste von vielen Plätzen, bis zu einer Weite
struct Near {
    cells: HashMap<(i32, i32), Vec<Vec2>>,
    size: f32,
}
impl Near {
    fn new(all: Vec<Spot>, size: f32) -> Self {
        let mut cells: HashMap<_, Vec<Vec2>> = HashMap::new();
        for s in all {
            let c = (s.p / size).floor();
            cells.entry((c.x as i32, c.y as i32)).or_default().push(s.p);
        }
        Self { cells, size }
    }
    fn nearest(&self, p: Vec2) -> f32 {
        let c = (p / self.size).floor();
        let mut best = f32::MAX;
        for y in -1..=1 {
            for x in -1..=1 {
                for q in self.cells.get(&(c.x as i32 + x, c.y as i32 + y)).into_iter().flatten() {
                    best = best.min(q.distance_squared(p));
                }
            }
        }
        best.sqrt()
    }
}
