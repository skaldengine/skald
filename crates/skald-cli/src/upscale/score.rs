//! Wie nah ist ein Bild am Vergleichsbild? Schärfe und Treue als PSNR, Flimmern und Schlieren über die Zeit.
use crate::engine::Img;
use serde_json::{Value, json};

#[derive(Default)]
pub struct Score {
    n: f64,
    /// Summe der quadrierten Fehler je Kanal, auf 1 bezogen
    err: f64,
    /// Anteil der Punkte, die sichtbar danebenliegen
    bad: f64,
    /// Änderung zum Bild davor, die das Vergleichsbild nicht hat
    flicker: f64,
    pairs: f64,
    /// Kontrast zwischen Nachbarn im Verhältnis zum Vergleichsbild
    detail: [f64; 2],
}
fn luma(p: &[u8], o: usize) -> f64 {
    (p[o] as f64 * 0.2126 + p[o + 1] as f64 * 0.7152 + p[o + 2] as f64 * 0.0722) / 255.0
}
impl Score {
    /// `before`: Bild und Vergleichsbild davor
    pub fn add(&mut self, a: &Img, b: &Img, before: Option<(&Img, &Img)>) {
        let (mut err, mut bad, mut flick, count) = (0.0, 0u32, 0.0, (a.w * a.h) as f64);
        for o in (0..a.px.len()).step_by(4) {
            let d = [0, 1, 2].map(|c| (a.px[o + c] as f64 - b.px[o + c] as f64) / 255.0);
            err += d.iter().map(|d| d * d).sum::<f64>() / 3.0;
            let e = luma(&a.px, o) - luma(&b.px, o);
            bad += (e.abs() > 0.1) as u32;
            if let Some((a0, b0)) = before {
                flick += (e - (luma(&a0.px, o) - luma(&b0.px, o))).abs();
            }
            if o >= 4 {
                self.detail[0] += (luma(&a.px, o) - luma(&a.px, o - 4)).abs();
                self.detail[1] += (luma(&b.px, o) - luma(&b.px, o - 4)).abs();
            }
        }
        self.n += 1.0;
        self.err += err / count;
        self.bad += bad as f64 / count;
        if before.is_some() {
            self.pairs += 1.0;
            self.flicker += flick / count;
        }
    }
    pub fn result(&self) -> Value {
        let r = |v: f64, k: f64| (v * k).round() / k;
        json!({
            "psnr_db": r(-10.0 * (self.err / self.n).max(1e-10).log10(), 100.0),
            "wrong_percent": r(self.bad / self.n * 100.0, 1000.0),
            "flicker_percent": r(self.flicker / self.pairs.max(1.0) * 100.0, 1000.0),
            "detail_percent": r(self.detail[0] / self.detail[1].max(1e-9) * 100.0, 10.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn img(v: [u8; 4]) -> Img {
        Img { w: 4, h: 1, px: v.iter().flat_map(|v| [*v, *v, *v, 255]).collect() }
    }
    #[test]
    fn still_error_is_no_flicker() {
        let (a, b) = (img([90, 10, 90, 10]), img([100, 20, 100, 20]));
        let mut s = Score::default();
        s.add(&a, &b, None);
        s.add(&a, &b, Some((&a, &b)));
        let r = s.result();
        assert_eq!(r["flicker_percent"], 0.0);
        assert_eq!(r["detail_percent"], 100.0);
        assert!((r["psnr_db"].as_f64().unwrap() - 28.13).abs() < 0.01);
    }
}
