//! Kanten aus der wirklichen Geometrie: finden, an ihnen entlanggreifen, um Ecken herum, und was dahinter liegt.
use super::ctx::{Ctx, Me, level};
use crate::{anim::Rock, phys::Moved};
use glam::Vec3;

/// So flach muss eine Fläche sein, damit Finger auf ihr halten: y der Normale
const FLAT: f32 = 0.62;
/// Abstand der Strahlen beim Suchen und Schrittweite beim Entlanggreifen
const SCAN: f32 = 0.11;
const PACE: f32 = 0.10;

/// Stelle auf einer Kante
#[derive(Clone, Copy, Debug)]
pub struct Lip {
    pub p: Vec3,
    /// Waagrecht von der Wand weg
    pub n: Vec3,
    /// Ding, zu dem sie gehört, 0 = Gelände
    pub id: u32,
}
impl Lip {
    /// Der Fels unter und hinter ihr
    pub fn rock(&self, deep: f32) -> Rock {
        Rock { p: self.p, n: self.n, top: self.p.y, deep }
    }
    /// Dieselbe Stelle nach dem Umzug ihres Dings
    pub fn moved(&self, m: &Moved) -> Self {
        Self { p: m.carry(self.p), n: level(m.spin() * self.n).normalize_or(self.n), ..*self }
    }
    /// Rechts, wenn man die Wand ansieht
    pub fn right(&self) -> Vec3 {
        Vec3::Y.cross(self.n)
    }
}
/// Was über und hinter einer Kante liegt
#[derive(Clone, Copy, Debug)]
pub struct Shelf {
    /// So weit ist es oben eben, höchstens 1,2 m
    pub depth: f32,
    /// Hier kann die Figur oben stehen
    pub room: Option<Vec3>,
    /// Boden auf der anderen Seite
    pub back: Option<Vec3>,
}

impl Ctx<'_> {
    /// Genaue Kante über einem Punkt `face` der Wand: `up` höher und `down` tiefer wird gesucht
    pub fn crown(&self, face: Vec3, n: Vec3, up: f32, down: f32) -> Option<Lip> {
        let s = self.s;
        let from = face - n * 0.05 * s + Vec3::Y * up;
        if !self.feel.free(from, 0.015 * s) {
            return None;
        }
        let top = self.feel.ray(from, Vec3::NEG_Y, up + down)?;
        if top.normal.y < FLAT || self.climb(top.entity) == Some(false) {
            return None;
        }
        let low = Vec3::new(face.x, top.pos.y - 0.03 * s, face.z);
        let front = self.feel.ray(low + n * 0.3 * s, -n, 0.42 * s);
        let Some(front) = front else {
            // Dünner als drei Zentimeter: eine Platte
            return Some(Lip { p: Vec3::new(face.x, top.pos.y, face.z), n, id: top.entity });
        };
        let side = level(front.normal);
        let n = if side.length() > 0.4 { side.normalize() } else { n };
        Some(Lip { p: Vec3::new(front.pos.x, top.pos.y, front.pos.z), n, id: top.entity })
    }
    /// Alle Kanten vor einer Säule über `base`, von `lo` bis `hi` Meter hoch, höchstens `reach` weit in Richtung `dir`
    pub fn lips(&self, base: Vec3, dir: Vec3, lo: f32, hi: f32, reach: f32) -> Vec<Lip> {
        let (mut out, mut last): (Vec<Lip>, Option<f32>) = (vec![], None);
        // Nicht durch eine Decke hindurch
        let roof = self.feel.ray(base + Vec3::Y * lo, Vec3::Y, hi - lo).map_or(hi, |h| lo + h.dist - 0.05);
        // Höchstens zweihundert Strahlen, wie hoch auch gesucht wird
        let step = (SCAN * self.s).max((hi - lo) / 200.0);
        let mut y = lo;
        while y < roof + step {
            let at = y.min(roof);
            let d = self.feel.ray(base + Vec3::Y * at, dir, reach).map(|h| h.dist);
            if let Some(wall) = last
                && d.is_none_or(|d| d > wall + 0.07 * self.s)
            {
                let face = base + dir * wall + Vec3::Y * (at - step);
                if let Some(l) = self.crown(face, -dir, step + 0.03, 0.05)
                    && l.p.y <= base.y + hi
                {
                    out.push(l);
                }
            }
            last = d;
            y += step;
        }
        out
    }
    /// Die Kante `along` Meter weiter rechts (oder links), auch um Ecken. `None`: dort hört sie auf.
    pub fn follow(&self, l: &Lip, along: f32) -> Option<Lip> {
        let n = (along.abs() / (PACE * self.s)).ceil().max(1.0);
        (0..n as usize).try_fold(*l, |l, _| self.next(&l, along / n))
    }
    /// Wie `follow`, greift aber auch über Lücken und Absätze hinweg: Dann zählt, was dort vor der Wand zu tasten ist
    pub fn grope(&self, l: &Lip, along: f32) -> Option<Lip> {
        self.follow(l, along).or_else(|| {
            let s = self.s;
            [0.0, 0.06, -0.06, 0.12].into_iter().find_map(|x| {
                let want = l.p + l.right() * (along + x * s * along.signum());
                let base = want + l.n * 0.35 * s - Vec3::Y * 0.4 * s;
                let near = |a: &Lip| (a.p.y - l.p.y).abs() < 0.22 * s && a.n.dot(l.n) > 0.5;
                self.lips(base, -l.n, 0.0, 0.7 * s, 0.65 * s).into_iter().find(near)
            })
        })
    }
    fn next(&self, l: &Lip, d: f32) -> Option<Lip> {
        if d.abs() < 1e-6 {
            return Some(*l);
        }
        let (s, way) = (self.s, l.right() * d.signum());
        let near = |a: &Lip| (a.p.y - l.p.y).abs() < 0.16 * s && a.p.distance(l.p) < 0.45 * s;
        // Innenecke: eine Wand steht quer
        let low = l.p - Vec3::Y * 0.05 * s;
        if let Some(h) = self.feel.ray(low + l.n * 0.09 * s, way, d.abs() + 0.10 * s) {
            let n = level(h.normal).normalize_or(-way);
            return self.crown(h.pos + l.n * 0.08 * s, n, 0.2 * s, 0.2 * s).filter(near);
        }
        if let Some(a) = self.crown(low + way * d.abs(), l.n, 0.2 * s, 0.2 * s).filter(near)
            && a.n.dot(l.n) > 0.3
        {
            return Some(a);
        }
        // Außenecke: von der anderen Seite zurücktasten
        let round = low + way * (d.abs() + 0.14 * s) - l.n * 0.12 * s;
        let h = self.feel.ray(round, -way, 0.42 * s)?;
        let n = level(h.normal).normalize_or(way);
        self.crown(h.pos, n, 0.2 * s, 0.2 * s).filter(near)
    }
    /// Was hinter einer Kante liegt
    pub fn shelf(&self, me: &Me, l: &Lip) -> Shelf {
        let s = self.s;
        let into = -l.n;
        let (mut depth, mut y) = (1.2 * s, l.p.y);
        for k in 1..=12 {
            let d = k as f32 * 0.1 * s;
            let q = (l.p + into * d).with_y(y + 0.3 * s);
            match self.floor(q, 0.62 * s) {
                Some((p, n)) if n.y > 0.6 => y = p.y,
                _ => {
                    depth = d - 0.1 * s;
                    break;
                }
            }
        }
        let place = |d: f32| {
            let q = l.p + into * d + Vec3::Y * 0.5 * s;
            let (p, n) = self.floor(q, 0.95 * s)?;
            (n.y > 0.64 && self.fits(&me.build, p + Vec3::Y * 0.01)).then_some(p)
        };
        let room = [0.32, 0.45, 0.2, 0.12].into_iter().find_map(|d| place(d * s));
        let back = self.floor(l.p + into * (depth + 0.55 * s) + Vec3::Y * 0.35 * s, 6.0 * s).map(|f| f.0);
        Shelf { depth, room, back }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traverse::probe::{boxes, with};

    #[test]
    fn walls_have_edges_with_depth_and_room() {
        // Mauer 1 m hoch und 0,4 m dick, dahinter ein Turm mit einer Kante in 2,5 m
        let g = boxes("mauer", &[([0.0, 0.5, -2.0], [2.0, 0.5, 0.2]), ([0.0, 1.25, -6.0], [2.0, 1.25, 1.0])]);
        with(&g, |cx, me| {
            let l = cx.lips(Vec3::new(0.0, 0.0, -1.5), Vec3::NEG_Z, 0.3, 3.0, 1.0);
            assert_eq!(l.len(), 1);
            assert!(l[0].p.distance(Vec3::new(0.0, 1.0, -1.8)) < 0.01 && l[0].n.distance(Vec3::Z) < 1e-3, "{l:?}");
            let s = cx.shelf(me, &l[0]);
            assert!((s.depth - 0.4).abs() < 0.11 && s.room.is_some() && s.back.unwrap().y.abs() < 0.02, "{s:?}");
            let l = cx.lips(Vec3::new(0.5, 0.0, -4.4), Vec3::NEG_Z, 0.3, 3.0, 1.0);
            assert!((l[0].p.y - 2.5).abs() < 0.01, "{l:?}");
        });
    }
    #[test]
    fn edges_lead_around_corners() {
        // Pfeiler, daneben eine Wand quer: Außen- und Innenecke
        let g = boxes("ecken", &[([0.0, 1.0, 0.0], [1.0, 1.0, 1.0]), ([-2.0, 1.0, 1.0], [1.0, 1.0, 2.0])]);
        with(&g, |cx, _| {
            let l = cx.lips(Vec3::new(0.0, 0.0, 1.5), Vec3::NEG_Z, 0.3, 3.0, 1.0)[0];
            let r = cx.follow(&l, 1.6).unwrap();
            assert!(r.n.distance(Vec3::X) < 1e-3 && (r.p.x - 1.0).abs() < 0.01 && r.p.z < 0.75, "{r:?}");
            let back = cx.follow(&r, -1.6).unwrap();
            assert!(back.n.distance(Vec3::Z) < 1e-3, "{back:?}");
            let i = cx.follow(&l, -1.4).unwrap();
            assert!(i.n.distance(Vec3::X) < 1e-3 && (i.p.x + 1.0).abs() < 0.01 && i.p.z > 1.2, "{i:?}");
        });
    }
}
