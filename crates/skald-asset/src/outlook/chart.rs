//! Die Fernsicht auf ein Blatt legen: Benachbarte Dreiecke, die ungefähr in dieselbe Richtung zeigen, werden zu einem
//! Stück, und die Stücke kommen dicht an dicht auf eine quadratische Textur.
use super::Tri;
use glam::{Vec2, Vec3};
use std::collections::HashMap;

/// So viele Punkte bleiben um jedes Stück frei, damit in der Ferne nichts vom Nachbarn hineinläuft
pub(super) const PAD: f32 = 2.0;
/// Größer wird kein Stück aus vielen Dreiecken, in Metern
const LONG: f32 = 32.0;
/// Kleiner als so viele Punkte ist keine Textur
const LEAST: usize = 64;

pub(super) struct Chart {
    /// Nummern der Dreiecke
    pub tris: Vec<u32>,
    axis: usize,
    turned: bool,
    low: Vec2,
    size: Vec2,
    /// Ecke auf dem Blatt und Größe dort, in Punkten
    pub at: [usize; 2],
    pub px: [usize; 2],
}
impl Chart {
    /// Ein Ort in der Welt in Punkten ab der Ecke dieses Stücks
    pub fn place(&self, p: Vec3, texel: f32) -> Vec2 {
        (flat(self.axis, self.turned, p) - self.low) / texel + PAD
    }
    fn fit(&mut self, texel: f32) {
        self.px = (self.size / texel).to_array().map(|v| (v + PAD * 2.0).ceil().max(1.0) as usize);
    }
}
/// Senkrecht zur Achse in die Ebene
fn flat(axis: usize, turned: bool, p: Vec3) -> Vec2 {
    let q = match axis / 2 {
        0 => Vec2::new(p.z, p.y),
        1 => Vec2::new(p.x, p.z),
        _ => Vec2::new(p.x, p.y),
    };
    if turned { Vec2::new(q.y, q.x) } else { q }
}
/// Die Achse, in die etwas am ehesten zeigt: 0 = +x, 1 = −x, 2 = +y …
pub(super) fn facing(n: Vec3) -> usize {
    let a = n.abs();
    let k = if a.x >= a.y && a.x >= a.z {
        0
    } else if a.y >= a.z {
        1
    } else {
        2
    };
    k * 2 + (n[k] < 0.0) as usize
}

/// Zusammenhängende Stücke
pub(super) fn cut(tris: &[Tri]) -> Vec<Chart> {
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    let point = |p: Vec3| (p * 500.0).round().as_ivec3().to_array();
    let kind = |t: &Tri| (facing(t.face()), t.thing, (t.middle() / LONG).floor().as_ivec3().to_array());
    let kinds: Vec<_> = tris.iter().map(kind).collect();
    let mut up: Vec<u32> = (0..tris.len() as u32).collect();
    let mut edges: HashMap<_, u32> = HashMap::with_capacity(tris.len() * 3);
    for (n, t) in tris.iter().enumerate() {
        let p = t.pos.map(point);
        for k in 0..3 {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            let edge = (a.min(b), a.max(b), kinds[n]);
            if let Some(o) = edges.insert(edge, n as u32) {
                let (a, b) = (root(&mut up, o), root(&mut up, n as u32));
                // Die kleinere Nummer führt, so ist die Reihenfolge immer dieselbe
                up[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut all: Vec<Chart> = vec![];
    for (n, k) in kinds.iter().enumerate() {
        let at = *slot.entry(root(&mut up, n as u32)).or_insert_with(|| {
            let (low, size) = (Vec2::ZERO, Vec2::ZERO);
            all.push(Chart { tris: vec![], axis: k.0, turned: false, low, size, at: [0; 2], px: [0; 2] });
            all.len() - 1
        });
        all[at].tris.push(n as u32);
    }
    for c in &mut all {
        let span = |c: &Chart| {
            let points = c.tris.iter().flat_map(|t| tris[*t as usize].pos).map(|p| flat(c.axis, c.turned, p));
            points.fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p), h.max(p)))
        };
        let (low, high) = span(c);
        // Liegend passt mehr in eine Reihe
        c.turned = high.y - low.y > high.x - low.x;
        let (low, high) = span(c);
        (c.low, c.size) = (low, high - low);
    }
    all
}
/// Alle auf ein Blatt mit höchstens `edge` Punkten Kante. Passt nicht alles, werden die Punkte gröber. Rückgabe: Meter je
/// Punkt und die Kante
pub(super) fn pack(all: &mut [Chart], texel: f32, edge: usize) -> (f32, usize) {
    // Eine Zweierpotenz, sonst gingen beim Verkleinern Zeilen verloren
    let (mut texel, edge) = (texel, (edge.max(LEAST) + 1).next_power_of_two() / 2);
    loop {
        all.iter_mut().for_each(|c| c.fit(texel));
        let area: usize = all.iter().map(|c| c.px[0] * c.px[1]).sum();
        let mut side = ((area as f32).sqrt() as usize).next_power_of_two().clamp(LEAST, edge);
        while side <= edge {
            if shelves(all, side) {
                return (texel, side);
            }
            side *= 2;
        }
        // Auch unzählige winzige Stücke müssen irgendwann passen, notfalls übereinander
        if texel > 1e4 {
            all.iter_mut().for_each(|c| (c.at, c.px) = ([0; 2], c.px.map(|v| v.min(edge))));
            return (texel, edge);
        }
        texel *= 1.12;
    }
}
/// In Reihen, die höchsten zuerst
fn shelves(all: &mut [Chart], side: usize) -> bool {
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|k| (std::cmp::Reverse(all[*k].px[1]), std::cmp::Reverse(all[*k].px[0]), *k));
    let (mut x, mut y, mut tall) = (0, 0, 0);
    for k in order {
        let [w, h] = all[k].px;
        if x + w > side {
            (x, y, tall) = (0, y + tall, 0);
        }
        if x + w > side || y + h > side {
            return false;
        }
        all[k].at = [x, y];
        (x, tall) = (x + w, tall.max(h));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{super::tests::block, *};
    #[test]
    fn a_box_has_six_sides_and_nothing_overlaps() {
        // Beide liegen ganz in einem Feld von `LONG` Metern, sonst zerfiele jede Seite dort in zwei Stücke
        let mut tris = block(Vec3::splat(8.0), 6.0, 0);
        tris.extend(block(Vec3::new(26.0, 4.0, 11.0), 3.0, 1));
        let mut all = cut(&tris);
        assert_eq!(all.len(), 12);
        assert!(all.iter().all(|c| c.tris.len() == 2));
        for edge in [1024, 64] {
            let (texel, side) = pack(&mut all, 0.1, edge);
            assert!(side <= edge && texel >= 0.1);
            let mut taken = vec![false; side * side];
            for c in &all {
                for y in c.at[1]..c.at[1] + c.px[1] {
                    for x in c.at[0]..c.at[0] + c.px[0] {
                        assert!(!std::mem::replace(&mut taken[y * side + x], true), "{x} {y}");
                    }
                }
                for p in c.tris.iter().flat_map(|t| tris[*t as usize].pos).map(|p| c.place(p, texel)) {
                    let most = Vec2::new(c.px[0] as f32, c.px[1] as f32) - PAD + 0.01;
                    assert!(p.min_element() >= PAD - 0.01 && p.cmple(most).all(), "{p} in {most}");
                }
            }
        }
    }
}
