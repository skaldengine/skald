//! Welche Stücke gerade zu sehen sind: um die Kamera die feinen, nach außen immer gröbere. Wie bei einer Landschaft
//! bleibt das grobe stehen, bis alle acht feineren da sind.
use crate::{cell::Key, desc::BlocksDesc};
use glam::{IVec3, Vec3};
use std::collections::HashSet;

/// Stücke, deren Netz schon da ist, auch die leeren
pub type Known = HashSet<Key>;

#[derive(Clone, Debug)]
pub struct Ring {
    /// Bis hierher reicht die feinste Stufe, jede weitere doppelt so weit
    pub near: f32,
    pub far: f32,
    pub top: u8,
    height: i32,
}
impl Ring {
    /// `quality`: 1 = wie in der Datei
    pub fn new(d: &BlocksDesc, quality: f32) -> Self {
        let near = d.near * quality.clamp(0.5, 2.0);
        let far = d.far.max(near);
        let mut top = 0;
        while near * ((1 << top) as f32) < far && top < 7 {
            top += 1;
        }
        Self { near, far, top, height: d.height }
    }
    fn range(&self, level: u8) -> f32 {
        self.near * (1u32 << level) as f32
    }
    fn is_in(&self, k: Key) -> bool {
        k.y >= 0 && k.lo().y < self.height
    }
    fn roots(&self, eye: Vec3) -> impl Iterator<Item = Key> + '_ {
        let level = self.top;
        let size = Key::new(level, IVec3::ZERO).size();
        let of = |v: f32| (v / size as f32).floor() as i32;
        let (xs, zs) = (of(eye.x - self.far)..=of(eye.x + self.far), of(eye.z - self.far)..=of(eye.z + self.far));
        let high = (self.height + size - 1) / size;
        (0..high)
            .flat_map(move |y| {
                zs.clone().flat_map({
                    let xs = xs.clone();
                    move |z| xs.clone().map(move |x| Key::new(level, IVec3::new(x, y, z)))
                })
            })
            .filter(move |k| k.away(eye) <= self.far)
    }
    fn kids(&self, k: Key) -> impl Iterator<Item = Key> + '_ {
        let one = move |i: i32| Key::new(k.level - 1, k.at() * 2 + IVec3::new(i & 1, i >> 1 & 1, i >> 2));
        (0..8).map(one).filter(|k| self.is_in(*k))
    }
    /// `draw`: was zu zeichnen ist, lückenlos und ohne Überlappung. `want`: was fehlt, Wichtigstes zuerst
    pub fn select(&self, eye: Vec3, known: &Known, draw: &mut Vec<Key>, want: &mut Vec<Key>) {
        draw.clear();
        let mut miss: Vec<(f32, Key)> = vec![];
        let mut todo: Vec<Key> = vec![];
        for k in self.roots(eye) {
            if known.contains(&k) { todo.push(k) } else { miss.push((-1.0, k)) }
        }
        while let Some(k) = todo.pop() {
            if k.level > 0 && k.away(eye) < self.range(k.level - 1) {
                let before = miss.len();
                let fresh = self.kids(k).filter(|c| !known.contains(c));
                miss.extend(fresh.map(|c| (c.away(eye) / self.range(c.level), c)));
                if miss.len() == before {
                    todo.extend(self.kids(k));
                    continue;
                }
            }
            draw.push(k);
        }
        // Grob vor fein, dann nah vor fern
        miss.sort_by(|a, b| b.1.level.cmp(&a.1.level).then(a.0.total_cmp(&b.0)).then(a.1.cmp(&b.1)));
        want.clear();
        want.extend(miss.iter().map(|m| m.1));
    }
    /// Stücke, die bleiben sollen, obwohl sie gerade niemand zeichnet: Eltern von etwas und alles knapp außerhalb
    pub fn keep(&self, k: Key, eye: Vec3) -> bool {
        if k.level == self.top {
            k.away(eye) <= self.far * 1.2
        } else {
            k.parent().away(eye) < self.range(k.level) * 1.25
        }
    }
}
