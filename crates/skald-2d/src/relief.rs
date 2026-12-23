//! Eine Normalenkarte aus dem Bild selbst: Der Umriss wölbt sich, Helles steht vor. So nehmen auch Bilder, zu denen
//! niemand eine Karte gemalt hat, das Licht von der richtigen Seite an.
use crate::Paper;
use serde::{Deserialize, Serialize};

/// `relief = { bevel = 4, depth = 1, detail = 0.5 }`
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Relief {
    /// So viele Punkte weit wölbt sich der Rand
    pub bevel: f32,
    /// Wie stark
    pub depth: f32,
    /// Wie sehr Helligkeitsunterschiede im Bild als Höhe zählen
    pub detail: f32,
}
impl Default for Relief {
    fn default() -> Self {
        Self { bevel: 3.0, depth: 1.0, detail: 0.5 }
    }
}
impl Relief {
    /// Grün zeigt nach oben. Jede Zelle für sich, damit sich Nachbarn nicht aneinanderlehnen
    pub fn normal(&self, src: &Paper, cells: &[[u32; 4]]) -> Paper {
        let mut out = Paper::filled(src.w, src.h, [128, 128, 255, 255]);
        for c in cells {
            let (w, h) = (c[2] as i32, c[3] as i32);
            let solid = |x: i32, y: i32| {
                x >= 0 && y >= 0 && x < w && y < h && src.at(c[0] + x as u32, c[1] + y as u32)[3] > 127
            };
            let edge = distance(w, h, &solid);
            let height: Vec<f32> = (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .map(|(x, y)| {
                    if !solid(x, y) {
                        return 0.0;
                    }
                    let k = (edge[(y * w + x) as usize] / self.bevel.max(0.5)).min(1.0);
                    // Viertelkreis: am Rand steil, in der Mitte flach
                    let dome = (1.0 - (1.0 - k) * (1.0 - k)).sqrt() * self.bevel * self.depth;
                    let p = src.at(c[0] + x as u32, c[1] + y as u32);
                    let lum = (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 255.0;
                    dome + lum * self.detail * 2.0
                })
                .collect();
            for y in 0..h {
                for x in 0..w {
                    let at = |dx: i32, dy: i32| {
                        let (px, py) = ((x + dx).clamp(0, w - 1), (y + dy).clamp(0, h - 1));
                        height[(py * w + px) as usize]
                    };
                    let gx = (at(1, -1) + 2.0 * at(1, 0) + at(1, 1) - at(-1, -1) - 2.0 * at(-1, 0) - at(-1, 1)) / 8.0;
                    let gy = (at(-1, 1) + 2.0 * at(0, 1) + at(1, 1) - at(-1, -1) - 2.0 * at(0, -1) - at(1, -1)) / 8.0;
                    let n = glam::Vec3::new(-gx, gy, 1.0).normalize();
                    let b = |v: f32| ((v * 0.5 + 0.5) * 255.0).round() as u8;
                    out.set(c[0] + x as u32, c[1] + y as u32, [b(n.x), b(n.y), b(n.z), 255]);
                }
            }
        }
        out
    }
}
/// Abstand jedes festen Punktes zum nächsten leeren, in zwei Durchgängen angenähert
fn distance(w: i32, h: i32, solid: &dyn Fn(i32, i32) -> bool) -> Vec<f32> {
    let mut d: Vec<f32> =
        (0..h).flat_map(|y| (0..w).map(move |x| if solid(x, y) { 1e6 } else { 0.0 }).collect::<Vec<_>>()).collect();
    let near =
        |d: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 0.0 } else { d[(y * w + x) as usize] };
    let mut pass = |order: &mut dyn Iterator<Item = (i32, i32)>, side: i32| {
        for (x, y) in order {
            let i = (y * w + x) as usize;
            let a = near(&d, x + side, y).min(near(&d, x, y + side)) + 1.0;
            let b = near(&d, x + side, y + side).min(near(&d, x - side, y + side)) + std::f32::consts::SQRT_2;
            d[i] = d[i].min(a).min(b);
        }
    };
    pass(&mut (0..h).flat_map(|y| (0..w).map(move |x| (x, y))), -1);
    pass(&mut (0..h).rev().flat_map(|y| (0..w).rev().map(move |x| (x, y))), 1);
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_lean_outwards() {
        let p = Paper::filled(16, 16, [90, 90, 90, 255]);
        let n = Relief { bevel: 5.0, depth: 1.0, detail: 0.0 }.normal(&p, &[[0, 0, 16, 16]]);
        assert!(n.at(1, 8)[0] < 100 && n.at(14, 8)[0] > 156, "left and right");
        assert!(n.at(8, 1)[1] > 156 && n.at(8, 14)[1] < 100, "green is up");
        assert_eq!(n.at(8, 8)[2], 255);
    }
}
