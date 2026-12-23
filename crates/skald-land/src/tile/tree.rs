//! Welche Kacheln gerade gezeichnet werden und welche als Nächstes gebraucht werden.
use super::Key;
use glam::{Vec2, Vec3};
use std::collections::HashMap;

/// Eine Kachel im Bild
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    pub key: Key,
    /// Abstände, zwischen denen sie die Gestalt der gröberen annimmt
    pub morph: [f32; 2],
}
pub struct Tree {
    pub cell: f32,
    /// Bis hierher ist die feinste Stufe zu sehen, jede weitere doppelt so weit
    pub near: f32,
    /// Halbe Kante des ganzen Gebiets
    pub reach: f32,
    pub top: u8,
}
/// Was der Baum über Kacheln wissen muss, die es schon gibt: tiefste und höchste Stelle
pub type Known = HashMap<Key, [f32; 2]>;

impl Tree {
    pub fn new(cell: f32, quality: f32, reach: f32) -> Self {
        let edge = Key { level: 0, x: 0, z: 0 }.edge(cell);
        let near = edge * 4.0 * quality.clamp(0.75, 3.0);
        // Oben genügen wenige Kacheln für alles
        let mut top = 0;
        while edge * (1u32 << top) as f32 * 2.0 < reach && top < 16 {
            top += 1;
        }
        Self { cell, near, reach, top }
    }
    fn range(&self, level: u8) -> f32 {
        self.near * (1u32 << level) as f32
    }
    /// Abstand der Kamera zum Kasten einer Kachel
    fn away(&self, k: Key, eye: Vec3, y: [f32; 2]) -> f32 {
        let lo = k.lo(self.cell);
        let hi = lo + k.edge(self.cell);
        let q = eye.clamp(Vec3::new(lo.x, y[0], lo.y), Vec3::new(hi.x, y[1].max(y[0]), hi.y));
        q.distance(eye)
    }
    fn roots(&self) -> impl Iterator<Item = Key> {
        let edge = Key { level: self.top, x: 0, z: 0 }.edge(self.cell);
        let n = (self.reach / edge).ceil() as i32;
        let level = self.top;
        (-n..n).flat_map(move |z| (-n..n).map(move |x| Key { level, x, z }))
    }
    /// `draw`: was gezeichnet wird, lückenlos und ohne Überlappung. `want`: was fehlt, Wichtigstes zuerst
    pub fn select(&self, eye: Vec3, known: &Known, draw: &mut Vec<Pick>, want: &mut Vec<Key>) {
        draw.clear();
        let mut miss: Vec<(f32, Key)> = vec![];
        let mut todo: Vec<Key> = vec![];
        for k in self.roots() {
            let lo = k.lo(self.cell);
            let q = Vec2::new(eye.x, eye.z).clamp(lo, lo + k.edge(self.cell));
            if q.distance(Vec2::new(eye.x, eye.z)) > self.reach {
                continue;
            }
            if known.contains_key(&k) { todo.push(k) } else { miss.push((-1.0, k)) }
        }
        while let Some(k) = todo.pop() {
            let y = known.get(&k).copied().unwrap_or_default();
            if k.level > 0 && self.away(k, eye, y) < self.range(k.level - 1) {
                let kids = k.children();
                let mut all = true;
                for c in kids {
                    if !known.contains_key(&c) {
                        all = false;
                        // Grob vor fein, dann nah vor fern
                        let d = self.away(c, eye, y);
                        miss.push((d / self.range(c.level), c));
                    }
                }
                if all {
                    todo.extend(kids);
                    continue;
                }
            }
            let r = self.range(k.level);
            draw.push(Pick {
                key: k,
                morph: if k.level == self.top { [f32::MAX, f32::MAX] } else { [r * 0.84, r * 0.99] },
            });
        }
        miss.sort_by(|a, b| b.1.level.cmp(&a.1.level).then(a.0.total_cmp(&b.0)));
        want.clear();
        want.extend(miss.iter().map(|m| m.1));
    }
    /// Kacheln, die bleiben sollen, obwohl sie gerade niemand zeichnet: ihre Eltern und alles knapp außerhalb
    pub fn keep(&self, k: Key, eye: Vec3, y: [f32; 2]) -> bool {
        k.level == self.top || self.away(k.parent(), eye, y) < self.range(k.level) * 1.25
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiles_cover_everything_once() {
        let t = Tree::new(0.25, 1.0, 9000.0);
        let mut known = Known::new();
        let (mut draw, mut want) = (vec![], vec![]);
        let eye = Vec3::new(130.0, 20.0, -777.0);
        // Alles nachladen, was er verlangt
        for _ in 0..40 {
            t.select(eye, &known, &mut draw, &mut want);
            if want.is_empty() {
                break;
            }
            known.extend(want.iter().map(|k| (*k, [0.0, 10.0])));
        }
        assert!(want.is_empty() && draw.len() < 700, "{}", draw.len());
        assert_eq!(draw.iter().filter(|p| p.key.level == 0).count() % 4, 0);
        for k in 0..4000 {
            let a = k as f32 * 2.399;
            let p = Vec2::new(eye.x, eye.z) + Vec2::from_angle(a) * (k as f32 / 4000.0).powi(3) * 8900.0;
            let over: Vec<_> = draw.iter().filter(|d| Key::at(p, d.key.level, 0.25) == d.key).collect();
            assert_eq!(over.len(), 1, "{p}");
            // Nie feiner oder gröber als vorgesehen
            let d = Vec3::new(p.x, 5.0, p.y).distance(eye);
            assert!(over[0].key.level == 0 || d >= t.range(over[0].key.level - 1) * 0.99, "{d} {:?}", over[0]);
        }
        assert!(draw.iter().all(|d| t.keep(d.key, eye, [0.0, 10.0])));
    }
    #[test]
    fn parents_stay_until_all_four_are_there() {
        let t = Tree::new(0.25, 1.0, 100.0);
        let mut known: Known = t.roots().map(|k| (k, [0.0, 0.0])).collect();
        let (mut draw, mut want) = (vec![], vec![]);
        t.select(Vec3::ZERO, &known, &mut draw, &mut want);
        let count = draw.len();
        known.insert(want[0], [0.0, 0.0]);
        t.select(Vec3::ZERO, &known, &mut draw, &mut want);
        assert_eq!(draw.len(), count);
    }
}
