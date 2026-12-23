//! Nachhallzeit nach ISO 3382: rückwärts aufsummieren (Schroeder), dann das Gefälle ablesen.
use crate::{
    RATE,
    dsp::{Biquad, Coef, Shape},
};

/// Stücke von einer Millisekunde
const PART: usize = RATE as usize / 1000;

/// Zeit, in der der Ton nach seinem lautesten Augenblick um 60 dB fällt. `None`, wenn er nicht weit genug ausklingt
pub fn decay(x: &[f32]) -> Option<f32> {
    let e: Vec<f64> = x.chunks(PART).map(|p| p.iter().map(|x| (x * x) as f64).sum()).collect();
    let top = e.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1))?.0;
    let e = &e[top..];
    if e.len() < 40 || e[0] < 1e-9 {
        return None;
    }
    // Was am Ende noch rauscht, gehört nicht zum Hall
    let tail = &e[e.len() - e.len() / 8..];
    let floor = tail.iter().sum::<f64>() / tail.len() as f64;
    let mut s = 0.0;
    let mut curve: Vec<f64> = e
        .iter()
        .rev()
        .map(|v| {
            s += (v - floor).max(0.0);
            s
        })
        .collect();
    curve.reverse();
    let db: Vec<f64> = curve.iter().map(|c| 10.0 * (c / curve[0]).max(1e-12).log10()).collect();
    let (a, b) = (db.iter().position(|d| *d < -5.0)?, db.iter().position(|d| *d < -25.0)?);
    // So viel Abstand zum Grundrauschen muss sein, sonst misst man das Rauschen
    if floor > e[0] * 0.002 || b < a + 4 {
        return None;
    }
    let n = (b - a) as f64;
    let (mx, my) = ((a + b - 1) as f64 / 2.0, db[a..b].iter().sum::<f64>() / n);
    let (mut up, mut low) = (0.0, 0.0);
    for (i, d) in db.iter().enumerate().take(b).skip(a) {
        up += (i as f64 - mx) * (d - my);
        low += (i as f64 - mx).powi(2);
    }
    let slope = up / low;
    (slope < -1e-6).then(|| (-60.0 / slope / 1000.0) as f32)
}
/// Nur zwischen zwei Frequenzen
pub fn decay_in(x: &[f32], from: f32, to: f32) -> Option<f32> {
    let (h, l) = (Coef::new(Shape::Highpass, from, 0.707, 0.0), Coef::new(Shape::Lowpass, to, 0.707, 0.0));
    let mut z = [Biquad::default(); 4];
    let y: Vec<f32> = x
        .iter()
        .map(|x| {
            let y = z[0].tick(&h, *x);
            let y = z[1].tick(&h, y);
            let y = z[2].tick(&l, y);
            z[3].tick(&l, y)
        })
        .collect();
    decay(&y)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measures_a_known_decay_also_over_noise() {
        let mut r = crate::dsp::Noise::new(3);
        for (secs, noise) in [(0.4, 0.0), (1.8, 0.0), (1.0, 0.002)] {
            let x: Vec<f32> = (0..RATE as usize * 4)
                .map(|i| {
                    let t = i as f32 / RATE as f32;
                    r.white() * 10f32.powf(-3.0 * t / secs) + r.white() * noise
                })
                .collect();
            let d = decay(&x).unwrap();
            assert!((d / secs - 1.0).abs() < 0.08, "{secs}: {d}");
        }
        assert!(decay(&vec![0.5; 48000]).is_none());
    }
}
