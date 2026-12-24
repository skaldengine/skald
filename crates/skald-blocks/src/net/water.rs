//! Flüssiges: oben eine Fläche, die dorthin abfällt, wohin es fließt, an den Seiten nur dort etwas, wo es frei steht.
use super::{Quad, Work, frame, quad};
use crate::{
    cell::{EDGE, FALLS, SIDES},
    desc::ShapeDesc,
};
use glam::{IVec3, Vec2, Vec3};

/// So viel bleibt bei einer Quelle bis zur Decke der Zelle frei
const GAP: f32 = 1.0 / 9.0;
const N: usize = EDGE as usize;

impl Work<'_> {
    fn is_wet(&self, p: IVec3) -> bool {
        self.kind(p).shape == ShapeDesc::Liquid
    }
    /// So hoch steht es in dieser Zelle, 0 = gar nicht, 1 = bis oben
    fn level(&self, p: IVec3) -> f32 {
        if !self.is_wet(p) {
            return 0.0;
        }
        let state = self.p.get(p).state();
        if state >= FALLS || p.y < EDGE && self.is_wet(p + IVec3::Y) { 1.0 } else { 1.0 - GAP * (state + 1) as f32 }
    }
    /// Höhe an der Ecke zwischen vier Zellen. `p`: die mit dem größten x und z
    fn height(&self, p: IVec3) -> f32 {
        let all = [(0, 0), (-1, 0), (0, -1), (-1, -1)].map(|(x, z)| self.level(p + IVec3::new(x, 0, z)));
        let most = all.into_iter().fold(0.0, f32::max);
        if most >= 1.0 {
            return 1.0;
        }
        let wet = all.iter().filter(|h| **h > 0.0);
        // Neben einer Quelle steht es so hoch wie sie: Sonst hätte ein See rundum eine Delle
        let n = wet.clone().count().max(1) as f32;
        if most >= 1.0 - GAP { most } else { wet.sum::<f32>() / n }
    }
    pub(super) fn water(&self, out: &mut Vec<Quad>) {
        let mut flat = vec![None; N * N];
        for y in 0..EDGE {
            let mut any = false;
            for z in 0..EDGE {
                for x in 0..EDGE {
                    let p = IVec3::new(x, y, z);
                    if self.is_wet(p) {
                        any |= self.cell(p, &mut flat[(x + z * EDGE) as usize], out);
                    }
                }
            }
            if any {
                self.sea(&mut flat, y, out);
            }
        }
    }
    /// Eine Zelle. Liegt sie oben ganz eben, kommt sie in `flat`, das wird später zusammen gezeichnet
    fn cell(&self, p: IVec3, flat: &mut Option<u16>, out: &mut Vec<Quad>) -> bool {
        let (k, above) = (self.kind(p), p + IVec3::Y);
        let open = |q: IVec3| !self.hides(q) && !self.is_wet(q);
        let c = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, z)| self.height(p + IVec3::new(x, 0, z)));
        let still = c.iter().all(|h| *h == 1.0 - GAP);
        let mut later = false;
        if !self.is_wet(above) && !(self.hides(above) && c.iter().all(|h| *h >= 1.0)) {
            if still || !self.fine {
                *flat = Some(k.faces[1]);
                later = true;
            } else {
                out.push(slope(p.as_vec3(), c, k.faces[1]));
            }
        }
        if open(p - IVec3::Y) {
            let lo = Vec3::new(p.x as f32, p.y as f32, p.z as f32 + 1.0) * self.size;
            out.push(quad(lo, Vec3::X * self.size, Vec3::NEG_Z * self.size, 2, k.faces[2], [255; 4]));
        }
        for side in [0, 1, 4, 5] {
            if !open(p + SIDES[side]) {
                continue;
            }
            // Obere Ecken dieser Seite, von vorn gesehen links und rechts
            let [a, b] = [[0, 3], [2, 1], [1, 0], [3, 2]][[0, 1, 0, 0, 2, 3][side]];
            let corner = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, z)| p + IVec3::new(x, 0, z));
            let top = |i: usize| {
                let h = if self.fine { c[i] } else { self.surface(p.y) / self.size - p.y as f32 };
                (corner[i].as_vec3() + Vec3::Y * h) * self.size
            };
            let (l, r) = (top(a), top(b));
            let down = Vec3::NEG_Y * (l.y - p.y as f32 * self.size);
            let mut q = quad(l, (r - l).with_y(0.0), down, side, k.faces[0], [255; 4]);
            // Rechts steht es vielleicht anders hoch als links
            let i =
                q.at.iter().position(|v| (*v - r).with_y(0.0).length() < 0.01 && v.y > p.y as f32 * self.size + 0.01);
            i.into_iter().for_each(|i| q.at[i].y = r.y);
            out.push(q);
        }
        later
    }
    /// Meter über dem Boden des Stücks, in denen die Oberfläche einer Schicht liegt. Grobe Zellen träfen das Meer nicht
    /// genau: Es stünde am Übergang zur nächsten Stufe eine Kante im Wasser
    fn surface(&self, y: i32) -> f32 {
        let top = (y + 1) as f32 * self.size;
        let sea = (self.stand.maker.desc.sea - self.p.key.lo().y) as f32;
        if !self.fine && (top - sea).abs() <= self.size { sea - GAP } else { top - GAP * self.size }
    }
    fn sea(&self, flat: &mut [Option<u16>], y: i32, out: &mut Vec<Quad>) {
        for k in 0..N * N {
            let Some(m) = flat[k] else { continue };
            let (x, z) = (k % N, k / N);
            let w = flat[k..k + N - x].iter().take_while(|f| **f == Some(m)).count();
            let mut h = 1;
            while z + h < N && flat[k + h * N..][..w].iter().all(|f| *f == Some(m)) {
                h += 1;
            }
            (0..h).for_each(|j| flat[k + j * N..][..w].fill(None));
            let (r, d) = frame(3);
            let at = Vec3::new(x as f32 * self.size, self.surface(y), z as f32 * self.size);
            let (right, down) = (r.as_vec3() * w as f32 * self.size, d.as_vec3() * h as f32 * self.size);
            out.push(quad(at, right, down, 3, m, [255; 4]));
        }
    }
}
/// Eine geneigte Oberfläche
fn slope(p: Vec3, h: [f32; 4], material: u16) -> Quad {
    let at = [(0.0, 0.0, 0), (0.0, 1.0, 3), (1.0, 1.0, 2), (1.0, 0.0, 1)].map(|(x, z, i)| p + Vec3::new(x, h[i], z));
    let normal = (at[1] - at[3]).cross(at[2] - at[0]).normalize_or(Vec3::Y);
    let normal = if normal.y < 0.0 { -normal } else { normal };
    Quad { at, normal, uv: at.map(|p| Vec2::new(p.x, p.z)), open: [255; 4], material, side: 6 }
}
