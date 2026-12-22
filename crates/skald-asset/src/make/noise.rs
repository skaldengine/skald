//! Zufall und Rauschen aus Rechenregeln: in der Ebene, im Raum und kachelnd.
use glam::{Vec2, Vec3};

pub fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    h ^ h >> 15
}
/// Zufallszahl 0..1 zu zwei ganzen Zahlen
pub fn rnd(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) >> 8) as f32 / (1 << 24) as f32
}
pub fn st(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Perlin-Rauschen, −1..1. `wrap` > 0: kachelt nach so vielen Zellen
fn perlin(x: f32, y: f32, wrap: [i32; 2], s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let w = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let c = |a: i32, b: i32| {
        let q = |v: i32, m: i32| if m > 0 { v.rem_euclid(m) } else { v };
        let (sn, cs) = (rnd(q(i as i32 + a, wrap[0]), q(j as i32 + b, wrap[1]), s) * std::f32::consts::TAU).sin_cos();
        cs * (f - a as f32) + sn * (g - b as f32)
    };
    let (u, v) = (w(f), w(g));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(c(0, 0), c(1, 0), u), l(c(0, 1), c(1, 1), u), v) * 1.55
}
/// Mehrere Schichten Rauschen in der Ebene, −1..1
pub fn fbm(x: f32, y: f32, oct: u32, s: u32) -> f32 {
    let (mut p, mut a, mut r, mut t) = (Vec2::new(x, y), 1.0, 0.0, 0.0);
    for o in 0..oct {
        r += a * perlin(p.x, p.y, [0; 2], s + o * 31);
        t += a;
        a *= 0.5;
        p = Vec2::new(p.x * 1.62 + p.y * 1.18 + 17.7, p.y * 1.62 - p.x * 1.18 - 9.1);
    }
    r / t
}
/// Räumliches Rauschen, −1..1
pub fn fbm3(p: Vec3, oct: u32, s: u32) -> f32 {
    let (mut p, mut a, mut r, mut t) = (p, 1.0, 0.0, 0.0);
    for o in 0..oct {
        let (i, f) = (p.floor(), p - p.floor());
        let w = f * f * (3.0 - 2.0 * f);
        let c = |x: i32, y: i32, z: i32| {
            rnd(i.x as i32 + x, (i.y as i32 + y).wrapping_mul(7919) ^ (i.z as i32 + z), s + o * 57)
        };
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let e = |z: i32| l(l(c(0, 0, z), c(1, 0, z), w.x), l(c(0, 1, z), c(1, 1, z), w.x), w.y);
        r += a * (l(e(0), e(1), w.z) * 2.0 - 1.0);
        t += a;
        a *= 0.5;
        p = p * 2.03 + 11.3;
    }
    r / t * 1.4
}

/// Kachelndes Rauschen auf dem Einheitsquadrat
#[derive(Clone, Copy)]
pub struct Tile(pub u32);
impl Tile {
    pub fn fbm(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| x)
    }
    /// Scharfe Grate
    pub fn ridge(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| 1.0 - 2.0 * x.abs())
    }
    /// Rundliche Klumpen
    pub fn billow(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| 2.0 * x.abs() - 0.5)
    }
    fn layers(self, p: Vec2, mut f: [i32; 2], oct: u32, gain: f32, s: u32, shape: fn(f32) -> f32) -> f32 {
        let (mut a, mut r, mut t) = (1.0, 0.0, 0.0);
        for o in 0..oct {
            r += a * shape(perlin(p.x * f[0] as f32, p.y * f[1] as f32, f, self.0.wrapping_mul(977) + s * 31 + o));
            t += a;
            a *= gain;
            f = f.map(|x| x * 2);
        }
        r / t
    }
    /// Zellen: Abstand zur nächsten und zweitnächsten Mitte in Zellgrößen, Zufallswert der Zelle
    pub fn cells(self, p: Vec2, f: i32, s: u32) -> (f32, f32, f32) {
        let q = p * f as f32;
        let (i, j) = (q.x.floor() as i32, q.y.floor() as i32);
        let s = self.0.wrapping_mul(131) + s;
        let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
        for y in j - 1..=j + 1 {
            for x in i - 1..=i + 1 {
                let (cx, cy) = (x.rem_euclid(f), y.rem_euclid(f));
                let c = Vec2::new(x as f32 + rnd(cx, cy, s), y as f32 + rnd(cx, cy, s + 7));
                let d = c.distance(q);
                if d < a {
                    (b, a, id) = (a, d, rnd(cx, cy, s + 13));
                } else {
                    b = b.min(d);
                }
            }
        }
        (a, b, id)
    }
    pub fn warp(self, p: Vec2, f: i32, amt: f32, s: u32) -> Vec2 {
        p + Vec2::new(self.fbm(p, [f; 2], 3, 0.5, s + 501), self.fbm(p, [f; 2], 3, 0.5, s + 502)) * amt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_tiles() {
        let t = Tile(3);
        for k in 0..50 {
            let y = k as f32 / 50.0;
            for f in [
                t.fbm(Vec2::new(0.0, y), [5; 2], 4, 0.5, 1) - t.fbm(Vec2::new(1.0, y), [5; 2], 4, 0.5, 1),
                t.cells(Vec2::new(0.0, y), 9, 1).0 - t.cells(Vec2::new(1.0, y), 9, 1).0,
            ] {
                assert!(f.abs() < 1e-3, "{f}");
            }
        }
    }
}
