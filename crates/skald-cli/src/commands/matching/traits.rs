//! Was die Stimmung eines Bildes ausmacht, in wenigen Zahlen: Helligkeiten, Farbstich je Bereich, Sättigung, Dunst.
use crate::engine::Img;
use serde_json::{Value, json};

pub const N: usize = 13;

#[derive(Clone, Debug)]
pub struct Traits {
    /// Helligkeit (L* von 0 bis 1), unter der 5, 25, 50, 75 und 95 % des Bildes liegen
    pub light: [f32; 5],
    /// Farbstich in Schatten, Mitten und Lichtern: grün–rot, blau–gelb
    pub cast: [[f32; 2]; 3],
    pub chroma: f32,
    /// Schleier: wie hell die dunkelsten Stellen jeder Gegend sind
    pub haze: f32,
}
impl Traits {
    pub fn of(i: &Img) -> Self {
        let i = i.half((i.w / 240).max(1));
        let lab: Vec<[f32; 3]> = i.px.chunks_exact(4).map(|p| lab([p[0], p[1], p[2]])).collect();
        let mut l: Vec<f32> = lab.iter().map(|c| c[0]).collect();
        l.sort_by(f32::total_cmp);
        let at = |k: f32| l[((l.len() - 1) as f32 * k) as usize];
        let (low, high) = (at(0.33), at(0.67));
        let mean = |in_: &dyn Fn(f32) -> bool| {
            let v = lab.iter().filter(|c| in_(c[0]));
            let (n, a, b) = v.fold((0.0f32, 0.0, 0.0), |s, c| (s.0 + 1.0, s.1 + c[1], s.2 + c[2]));
            [a / n.max(1.0), b / n.max(1.0)]
        };
        Self {
            light: [0.05, 0.25, 0.5, 0.75, 0.95].map(at),
            cast: [mean(&|l| l <= low), mean(&|l| l > low && l < high), mean(&|l| l >= high)],
            chroma: lab.iter().map(|c| c[1].hypot(c[2])).sum::<f32>() / lab.len() as f32,
            haze: haze(&i),
        }
    }
    /// Als Liste, so gewichtet, dass ein Unterschied von 1 deutlich sichtbar ist
    pub fn list(&self) -> [f32; N] {
        let mut v = [0.0; N];
        for (i, l) in self.light.iter().enumerate() {
            v[i] = l * [14.0, 16.0, 20.0, 16.0, 12.0][i];
        }
        for (i, c) in self.cast.iter().flatten().enumerate() {
            v[5 + i] = c * 22.0;
        }
        (v[11], v[12]) = (self.chroma * 22.0, self.haze * 14.0);
        v
    }
    /// Mittlerer Abstand, 0 = gleiche Stimmung
    pub fn distance(&self, b: &Self) -> f32 {
        let d: f32 = self.list().iter().zip(b.list()).map(|(a, b)| (a - b) * (a - b)).sum();
        (d / N as f32).sqrt()
    }
    pub fn json(&self) -> Value {
        let r = |v: f32| (v * 1000.0).round() / 1000.0;
        json!({
            "brightness": self.light.map(r), "saturation": r(self.chroma), "haze": r(self.haze),
            "cast": {
                "shadows": self.cast[0].map(r), "mids": self.cast[1].map(r), "highlights": self.cast[2].map(r),
            },
        })
    }
}
/// Mittel der dunkelsten Stelle je Feld (Dark Channel, He 2009). Oben im Bild liegt meist die Ferne
fn haze(i: &Img) -> f32 {
    const K: u32 = 8;
    let (cw, ch) = (i.w / K, i.h / K);
    let (mut s, mut n) = (0.0, 0.0);
    for y in 0..ch * 2 / 3 {
        for x in 0..cw {
            let mut low = 255;
            for v in 0..K {
                for u in 0..K {
                    let o = (((y * K + v) * i.w + x * K + u) * 4) as usize;
                    low = low.min(i.px[o]).min(i.px[o + 1]).min(i.px[o + 2]);
                }
            }
            s += low as f32 / 255.0;
            n += 1.0;
        }
    }
    s / f32::max(n, 1.0)
}
/// sRGB nach CIE L*a*b*, alles durch 100 geteilt
fn lab(c: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = c.map(|v| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [1.16 * y - 0.16, 5.0 * (x - y), 2.0 * (y - z)]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flat(c: [u8; 3]) -> Img {
        Img { w: 64, h: 64, px: [c[0], c[1], c[2], 255].repeat(64 * 64) }
    }
    #[test]
    fn sees_brightness_and_colour() {
        let (grey, warm) = (Traits::of(&flat([119; 3])), Traits::of(&flat([150, 119, 80])));
        assert!((grey.light[2] - 0.5).abs() < 0.01 && grey.chroma < 0.005, "{grey:?}");
        assert!(warm.cast[0][1] > 0.15 && warm.chroma > 0.15, "{warm:?}");
        assert!(grey.distance(&grey) == 0.0 && grey.distance(&warm) > 0.5);
    }
}
