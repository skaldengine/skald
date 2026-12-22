//! Anfangswerte der Wellen. Die Karte verschiebt nur noch Phasen und rechnet zurück in den Raum.
use glam::Vec2;
use std::f32::consts::TAU;

pub const WAVE_N: usize = 256;
pub const PATCH: [f32; 3] = [61.0, 17.3, 4.7];
/// Anfangswerte der drei Wellenfelder. Jedes deckt ein eigenes Band von Wellenlängen ab und hat im Mittel die
/// Steigung 1.
pub fn spectrum() -> Vec<Vec<[f32; 2]>> {
    (0..3).map(band).collect()
}

fn band(c: usize) -> Vec<[f32; 2]> {
    let wind = Vec2::new(0.93, 0.37).normalize();
    let l = PATCH[c];
    let k0 = TAU / l;
    let lo = if c == 0 { 0.0 } else { TAU / PATCH[c] * 5.0 };
    let hi = if c == 2 { k0 * 100.0 } else { TAU / PATCH[c + 1] * 5.0 };
    let mut x = 0x9e37_79b9u32.wrapping_mul(c as u32 * 7 + 3) | 1;
    let mut rnd = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        (x >> 8) as f32 / 16_777_216.0
    };
    let mut out = vec![[0.0f32; 2]; WAVE_N * WAVE_N];
    let mut sum = 0.0;
    for j in 0..WAVE_N {
        for i in 0..WAVE_N {
            let f = |v: usize| if v < WAVE_N / 2 { v as f32 } else { v as f32 - WAVE_N as f32 };
            let k = Vec2::new(f(i), f(j)) * k0;
            let len = k.length();
            let (a, b) = (rnd().max(1e-6), rnd());
            if len < lo.max(k0 * 0.5) || len >= hi {
                continue;
            }
            let cos = k.dot(wind) / len;
            // Ruhige Gewässer: Wellen kommen aus allen Richtungen, nur bevorzugt mit dem Wind
            let p = (len.powi(-4)
                * (-(1.0 / (len * 6.0)).powi(2)).exp()
                * (0.25 + 0.75 * cos * cos)
                * if cos < 0.0 { 0.35 } else { 1.0 })
            .sqrt();
            let r = (-2.0 * a.ln()).sqrt() * p;
            let w = b * TAU;
            out[j * WAVE_N + i] = [r * w.cos(), r * w.sin()];
            sum += (r * len).powi(2) * 2.0;
        }
    }
    let g = 1.0 / sum.sqrt().max(1e-9);
    out.iter_mut().for_each(|v| *v = [v[0] * g, v[1] * g]);
    out
}
