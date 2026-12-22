//! Hintergrund des Ladebildschirms, aus Rechenregeln gemalt.

/// Dunkler Himmel mit Bergkämmen in mehreren Schichten.
pub fn backdrop(w: u32, h: u32) -> Vec<u8> {
    let ridge = |x: f32, s: f32| {
        (0..5)
            .map(|o| {
                ((x * 1.7f32.powi(o) * 3.1 + s * 7.3 + o as f32 * 1.9).sin()
                    + (x * 1.7f32.powi(o) * 5.3 + s * 3.1).sin() * 0.6)
                    * 0.5f32.powi(o)
            })
            .sum::<f32>()
            * 0.035
    };
    let aspect = w as f32 / h as f32;
    let lines: Vec<[f32; 3]> = (0..w)
        .map(|x| x as f32 / h as f32)
        .map(|x| [0.62 + ridge(x, 1.0), 0.74 + ridge(x * 1.3, 2.0), 0.88 + ridge(x * 1.8, 3.0)])
        .collect();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = y as f32 / h as f32;
            let l = lines[x as usize];
            let glow = (-(((x as f32 / h as f32 - aspect * 0.5) / 0.9).powi(2) + ((v - 0.62) / 0.22).powi(2))).exp();
            let mut c = [0.020 + 0.05 * glow, 0.030 + 0.055 * glow, 0.052 + 0.075 * glow];
            for (i, k) in [0.75, 0.5, 0.28].iter().enumerate() {
                let t = ((v - l[i]) * h as f32 + 0.5).clamp(0.0, 1.0);
                (0..3).for_each(|j| c[j] += ([0.026, 0.034, 0.05][j] * k - c[j]) * t);
            }
            // Leichtes Korn gegen Streifen im Verlauf
            let n = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)).wrapping_mul(1274126177) >> 24) as f32
                / 255.0
                - 0.5;
            out.extend(c.map(|c| (c * 255.0 + n * 1.4 + 0.5).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    out
}
