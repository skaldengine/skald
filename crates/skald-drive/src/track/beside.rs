//! Was neben der Fahrbahn liegt: Kerbs, Streifen, Kurven und wie breit der eigene Boden der Straße ist.
use super::{
    desc::{From, PatchDesc, Side},
    road::{Kerb, Patch, Road},
};
use crate::surface::Surfaces;
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};

impl Road {
    /// Kerbs, Streifen und wie breit der eigene Boden ist
    pub(super) fn beside(&mut self, all: &Surfaces) -> Result<()> {
        let d = self.desc.clone();
        let turn = |from: f32, to: f32, side: Side| {
            if d.reverse { (self.len - to, self.len - from, side.swap()) } else { (from, to, side) }
        };
        let mut kerbs = vec![];
        for k in &d.kerb {
            match k.from {
                From::At(from) => {
                    let (from, to, side) = turn(from, k.to, k.side);
                    let both = (0..2).filter(|s| side.has(*s));
                    kerbs.extend(both.map(|side| Kerb { from, to, side, desc: k.clone() }));
                }
                From::Word(_) => {
                    for (from, to, side) in self.corners() {
                        let l = to - from;
                        let mut add = |from: f32, to: f32, side| kerbs.push(Kerb { from, to, side, desc: k.clone() });
                        // Innen am Scheitel, außen am Ausgang und kurz vor dem Eingang
                        add(from + l * 0.12, to - l * 0.08, side);
                        add(to - (l * 0.3).min(25.0), to + 14.0, 1 - side);
                        add(from - 12.0, from + (l * 0.15).min(12.0), 1 - side);
                    }
                }
            }
        }
        ensure!(kerbs.len() < 255, "a track can have at most 254 kerbs, this one has {}", kerbs.len());
        for p in &d.patch {
            let surface = all.need(&p.surface)?;
            let PatchDesc { width, gap, .. } = *p;
            let (from, to, side) = turn(p.from, p.to, p.side);
            let both = (0..2).filter(|s| side.has(*s));
            self.patches.extend(both.map(|side| Patch { from, to, side, width, gap, surface }));
        }
        let n = self.list.len();
        for i in 0..n {
            let s = i as f32 * self.step;
            for side in 0..2 {
                let k = kerbs.iter().position(|k| k.side == side && self.within(s, k.from, k.to));
                let mut out = d.shoulder.max(0.3) + k.map_or(0.0, |k| kerbs[k].desc.width);
                for p in self.patches.iter().filter(|p| p.side == side && self.within(s, p.from, p.to)) {
                    out = out.max(p.gap + p.width + 1.0);
                }
                // Wände stehen auf dem Boden der Straße, nicht im gröberen Gelände daneben
                let walls = d.wall.iter().map(|w| (w.gap, turn(w.from, w.to, w.side)));
                for (gap, (from, to, sides)) in walls {
                    if gap <= 25.0 && sides.has(side) && self.within(s, from, to) {
                        out = out.max(gap + 1.6);
                    }
                }
                self.list[i].kerb[side] = k.map_or(0, |k| k as u8 + 1);
                self.list[i].out[side] = out;
            }
        }
        // Breite nur allmählich ändern: höchstens 0.4 m je Meter
        let most = 0.4 * self.step;
        for side in 0..2 {
            for k in 0..n * 2 {
                let i = k % n;
                let j = if i > 0 {
                    i - 1
                } else if d.closed {
                    n - 1
                } else {
                    0
                };
                self.list[i].out[side] = self.list[i].out[side].max(self.list[j].out[side] - most);
            }
            for k in (0..n * 2).rev() {
                let i = k % n;
                let j = if i + 1 < n {
                    i + 1
                } else if d.closed {
                    0
                } else {
                    n - 1
                };
                self.list[i].out[side] = self.list[i].out[side].max(self.list[j].out[side] - most);
            }
        }
        self.kerbs = kerbs;
        Ok(())
    }
    /// Bankett: `share` 0 bis 1 entlang, `side` −1 bis 1 quer, `band` Meter neben dem Asphalt. Liefert die Stelle und,
    /// solange sie auf dem eigenen Boden der Straße liegt, dessen Höhe und Normale. Nichts auf Kerbs und in Ausläufen
    pub fn bank(&self, share: f32, side: f32, band: [f32; 2]) -> Option<(Vec2, Option<(f32, Vec3)>)> {
        let c = self.at(self.wrap(share * self.len));
        let t = side.signum() * (c.half + band[0] + side.abs() * (band[1] - band[0]));
        let q = Vec2::new(c.p.x, c.p.z) + c.right() * t;
        // In engen Kurven kann die Stelle auf einem anderen Stück der Straße liegen
        let near = self.places(q.x, q.y).iter().map(|p| p.t.abs() - self.at(p.s).half).fold(f32::MAX, f32::min);
        if near < band[0] - 0.1 {
            return None;
        }
        match self.surface(Vec3::new(q.x, c.p.y, q.y)) {
            Some((y, n, cut, _)) => (cut.surface == self.surfaces[1]).then_some((q, Some((y, n)))),
            None => Some((q, None)),
        }
    }
    /// Kurven: (von, bis, Innenseite)
    pub fn corners(&self) -> Vec<(f32, f32, usize)> {
        const TIGHT: f32 = 1.0 / 240.0;
        let (n, mut out) = (self.list.len(), vec![]);
        let sharp = |i: usize| {
            let k = self.list[i % n].k;
            if k > TIGHT {
                1
            } else if k < -TIGHT {
                -1
            } else {
                0
            }
        };
        // Hinter einer Geraden anfangen, damit keine Kurve am Anfang zerschnitten wird
        let first = if self.desc.closed { (0..n).find(|i| sharp(*i) == 0).unwrap_or(0) } else { 0 };
        let mut open: Option<(usize, i32)> = None;
        for i in first..first + n + 1 {
            let k = if i == first + n { 0 } else { sharp(i) };
            if open.is_some_and(|o| o.1 != k) {
                let (a, side) = open.take().unwrap_or_default();
                if (i - a) as f32 * self.step > 14.0 {
                    out.push((a as f32 * self.step, i as f32 * self.step, (side > 0) as usize));
                }
            }
            if open.is_none() && k != 0 {
                open = Some((i, k));
            }
        }
        out
    }
}
