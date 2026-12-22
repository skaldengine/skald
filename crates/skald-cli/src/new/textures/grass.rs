//! Kurzes Gras.
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd};
use std::f32::consts::TAU;

/// Zehntausende einzeln gemalte Halme, der höchste gewinnt.
pub fn grass() -> Surface {
    const N: usize = 1024;
    let (t, v) = (Tile(15), Vec3::new);
    let mut s = Surface::new(N, 2.0, 0.05, |p| {
        let h = 0.12 * t.billow(p, [20; 2], 4, 0.6, 1);
        Texel::new(mix(v(0.022, 0.018, 0.010), v(0.050, 0.044, 0.018), 0.5 + 2.0 * h), h, 0.95)
    });
    for i in 0..52_000 {
        let r = |k: i32| rnd(i, k, 21);
        let at = Vec2::new(r(0), r(1));
        let lush = 0.5 + 0.9 * t.fbm(at, [5; 2], 4, 0.55, 3);
        let green = mix(v(0.040, 0.066, 0.012), v(0.150, 0.190, 0.040), r(7) * 0.75 + 0.3 * lush - 0.1);
        let col = if r(8) > 0.90 - 0.10 * (1.0 - lush) {
            mix(v(0.19, 0.15, 0.062), v(0.31, 0.25, 0.115), r(9))
        } else {
            green
        };
        let len = (0.012 + 0.030 * r(2)) * N as f32;
        let halm = Blade {
            at: at * N as f32,
            len,
            wide: 0.8 + 0.9 * r(3),
            turn: r(4) * TAU,
            bend: (r(5) - 0.5) * 1.6 / len,
            top: 0.25 + 0.75 * r(6),
            col,
        };
        halm.paint(&mut s.px, N);
    }
    s
}
/// Ein Halm von oben gesehen, Längen in Pixeln
struct Blade {
    at: Vec2,
    len: f32,
    wide: f32,
    /// Richtung am Fuß und Krümmung je Pixel (Bogenmaß)
    turn: f32,
    bend: f32,
    /// Höhe der Spitze
    top: f32,
    col: Vec3,
}
impl Blade {
    /// `n`: Kantenlänge des Bildes, über den Rand hinaus geht es gegenüber weiter
    fn paint(&self, px: &mut [Texel], n: usize) {
        let (mut p, mut a) = (self.at, self.turn);
        let wrap = |x: f32| (x.round() as i32).rem_euclid(n as i32) as usize;
        for k in 0..self.len as i32 {
            let q = k as f32 / self.len;
            let half = self.wide * (1.0 - q * q);
            let side = Vec2::new(-a.sin(), a.cos());
            let m = half.ceil() as i32;
            for o in -m..=m {
                let x = p + side * o as f32;
                let i = wrap(x.y) * n + wrap(x.x);
                let edge = 1.0 - (o as f32 / (half + 0.5)).powi(2);
                let h = self.top * (0.35 + 0.65 * (q * 2.6).sin().max(0.0));
                if edge > 0.0 && h > px[i].h {
                    px[i] = Texel::new(self.col * (0.55 + 0.45 * h + 0.25 * q) * (0.8 + 0.2 * edge), h, 0.72);
                }
            }
            p += Vec2::new(a.cos(), a.sin());
            a += self.bend;
        }
    }
}
