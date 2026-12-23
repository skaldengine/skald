//! Urteil über zwei Bilder derselben Ansicht: sieht man den Unterschied, wo ist er am größten, und woran liegt er?
mod cause;
mod paint;
mod spots;

pub use cause::Cause;
pub use spots::place;

use super::flip::{Flip, flip};
use crate::engine::{Img, measure::r2};
use serde_json::{Value, json};
use spots::Spot;

/// Ab diesem FLIP-Wert fällt ein Feld auf, wenn man zwischen den Bildern umschaltet
const SEEN: f32 = 0.12;
/// Kantenlänge der Felder in Bildpunkten
const CELL: usize = 16;

pub struct Verdict {
    /// Mittlerer FLIP-Wert, 0 = gleich, 1 = größtmöglicher Unterschied
    pub flip: f32,
    /// Anteil des Bildes, in dem der Unterschied auffällt, 0 bis 1
    pub seen: f32,
    /// Die auffälligsten Stellen, die stärkste zuerst
    pub spots: Vec<Spot>,
    /// Ursache für das ganze Bild, falls es eine gemeinsame gibt
    pub cause: Option<Cause>,
    /// Karte: dunkles Graubild, Unterschiede leuchten
    pub map: Img,
}
/// Alt gegen neu
pub fn judge(a: &Img, b: &Img) -> Verdict {
    let f = flip(a, b);
    let (cells, w) = cells(&f);
    let seen = cells.iter().filter(|v| **v > SEEN).count() as f32 / cells.len().max(1) as f32;
    let mut spots = spots::find(&cells, w, [a.w, a.h]);
    spots.iter_mut().for_each(|s| s.cause = cause::find(a, b, s.rect));
    let cause = (seen > 0.0).then(|| cause::find(a, b, [0, 0, a.w, a.h]));
    Verdict { flip: f.mean(), seen, spots, cause, map: paint::map(a, &f) }
}
/// Mittel je Feld und Felder je Zeile
fn cells(f: &Flip) -> (Vec<f32>, usize) {
    let (cw, ch) = (f.w / CELL, f.h / CELL);
    let one = |i: usize| {
        let (x, y) = (i % cw * CELL, i / cw * CELL);
        (y..y + CELL).flat_map(|y| &f.map[y * f.w + x..][..CELL]).sum::<f32>() / (CELL * CELL) as f32
    };
    ((0..cw * ch).map(one).collect(), cw)
}
impl Verdict {
    /// Größe des Unterschieds in einem Wort
    pub fn word(&self) -> &'static str {
        match (self.seen, self.flip) {
            (s, _) if s == 0.0 => "not visible",
            (s, f) if s < 0.02 && f < 0.02 => "hardly visible",
            (_, f) if f < 0.10 => "visible",
            _ => "obvious",
        }
    }
    pub fn json(&self) -> Value {
        let spot = |s: &Spot| {
            let share = r2(s.share * 100.0);
            json!({"at": s.at, "rect": s.rect, "flip": r2(s.flip), "percent": share, "cause": s.cause.to_string()})
        };
        let mut j = json!({"flip": round3(self.flip), "verdict": self.word(), "seen_percent": r2(self.seen * 100.0)});
        if let Some(c) = &self.cause {
            j["cause"] = c.to_string().into();
            j["spots"] = self.spots.iter().map(spot).collect();
        }
        j
    }
}
fn round3(v: f32) -> f64 {
    (v as f64 * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Fleckiges Bild, für jede Stelle fest
    fn sample(w: u32, h: u32, f: impl Fn(u32, u32) -> [f32; 3]) -> Img {
        let px = (0..w * h).flat_map(|i| {
            let c = f(i % w, i / w).map(|v| v.clamp(0.0, 255.0) as u8);
            [c[0], c[1], c[2], 255]
        });
        Img { w, h, px: px.collect() }
    }
    fn blobs(x: f32, y: f32) -> f32 {
        110.0 + 40.0 * (x * 0.09).sin() * (y * 0.07).cos() + 30.0 * ((x * 0.031 + y * 0.043).sin())
    }
    fn hash(x: u32, y: u32, s: u32) -> f32 {
        let h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ s).wrapping_mul(1_274_126_177);
        ((h >> 13) & 255) as f32 / 255.0 - 0.5
    }
    #[test]
    fn names_what_happened() {
        let base = sample(320, 192, |x, y| [blobs(x as f32, y as f32); 3]);
        let is = |b: Img| judge(&base, &b).cause.unwrap();
        let brighter = sample(320, 192, |x, y| [blobs(x as f32, y as f32) * 1.18; 3]);
        assert!(matches!(is(brighter), Cause::Brighter(g) if g > 1.2));
        let moved = sample(320, 192, |x, y| [blobs(x as f32 - 9.0, y as f32 + 4.0); 3]);
        assert!(matches!(is(moved), Cause::Moved([x, y]) if (x - 9).abs() < 2 && (y + 4).abs() < 2));
        let noisy = sample(320, 192, |x, y| [blobs(x as f32, y as f32) + 70.0 * hash(x, y, 7); 3]);
        assert!(matches!(is(noisy), Cause::Noise));
        let warm = sample(320, 192, |x, y| {
            let v = blobs(x as f32, y as f32);
            [v * 1.12, v, v * 0.85]
        });
        assert!(matches!(is(warm), Cause::Colour(_)));
    }
    #[test]
    fn finds_the_place_of_a_new_thing() {
        let base = sample(640, 384, |x, y| [blobs(x as f32, y as f32); 3]);
        let b = sample(640, 384, |x, y| {
            let thing = (500..560).contains(&x) && (40..110).contains(&y);
            if thing { [240.0, 30.0, 20.0] } else { [blobs(x as f32, y as f32); 3] }
        });
        let v = judge(&base, &b);
        let r = v.spots[0].rect;
        assert!(r[0] >= 470 && r[1] <= 40 && r[2] <= 120 && v.spots[0].at == "right, top", "{r:?} {}", v.spots[0].at);
        assert!(matches!(v.spots[0].cause, Cause::Content));
        // Dasselbe in neuem Licht: Die Kiste bleibt die Stelle, das Licht die Ursache
        let dark = sample(640, 384, |x, y| {
            let thing = (500..560).contains(&x) && (40..110).contains(&y);
            let v = blobs(x as f32, y as f32);
            if thing { [240.0, 30.0, 20.0] } else { [v * if v > 110.0 { 0.6 } else { 0.8 }; 3] }
        });
        let v = judge(&base, &dark);
        assert!(v.spots[0].rect[2] <= 120, "{:?}", v.spots[0].rect);
        assert!(matches!(v.cause, Some(Cause::Brighter(g)) if g < 0.9), "{:?}", v.cause);
        assert_eq!(judge(&base, &base).word(), "not visible");
    }
}
