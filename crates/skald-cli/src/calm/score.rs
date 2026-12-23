//! Unruhe zählen: Der Fehler gegen das Vergleichsbild wird entlang der Bewegung aus dem Bild davor herübergezogen.
//! Bleibt er gleich, ist das Bild nur unscharf oder anders. Was sich an ihm ändert, flackert.
use crate::engine::Img;
use rayon::prelude::*;
use serde_json::{Value, json};

/// Helligkeit je Bildpunkt, 0 bis 1
pub type Field = Vec<f32>;
/// Woher jeder Bildpunkt kommt: in Teilen des Bildes
pub type Way = Vec<[f32; 2]>;

/// Ab dieser Änderung in einem Bild springt ein Punkt sichtbar
const POP: f32 = 0.06;

pub fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}
pub fn luma(i: &Img) -> Field {
    let one = |p: &[u8]| (p[0] as f32 * 0.2126 + p[1] as f32 * 0.7152 + p[2] as f32 * 0.0722) / 255.0;
    i.px.par_chunks_exact(4).map(one).collect()
}

/// Bild `f` entlang der Bewegung: Was lag vorher dort, wo jetzt dieser Punkt ist? NaN: außerhalb
fn pulled(f: &[f32], way: &[[f32; 2]], w: usize) -> Field {
    let h = f.len() / w;
    let at = |i: usize| {
        let (x, y) = ((i % w) as f32 + way[i][0] * w as f32, (i / w) as f32 + way[i][1] * h as f32);
        if !(x >= 0.0 && y >= 0.0 && x <= (w - 1) as f32 && y <= (h - 1) as f32) {
            return f32::NAN;
        }
        let (x0, y0) = ((x as usize).min(w - 2), (y as usize).min(h - 2));
        let (a, b, o) = (x - x0 as f32, y - y0 as f32, y0 * w + x0);
        let row = |o: usize| f[o] * (1.0 - a) + f[o + 1] * a;
        row(o) * (1.0 - b) + row(o + w) * b
    };
    (0..f.len()).into_par_iter().map(at).collect()
}

/// Leicht verwischt, zwei Punkte weit: So sieht man ein Bild aus normalem Abstand. Ohne das zählte jede Kante, die ein
/// wenig weicher ist als im Vergleich und sich bewegt, als Flackern
fn blurred(f: &[f32], w: usize) -> Field {
    const K: [f32; 5] = [0.0625, 0.25, 0.375, 0.25, 0.0625];
    let h = f.len() / w;
    let pass = |f: &[f32], step: usize, n: usize, at: fn(usize, usize) -> usize| -> Field {
        let one = |i: usize| {
            let (p, o) = (at(i, w), i - at(i, w) * step);
            K.iter().enumerate().map(|(k, v)| f[o + (p + k).saturating_sub(2).min(n - 1) * step] * v).sum()
        };
        (0..f.len()).into_par_iter().map(one).collect()
    };
    pass(&pass(f, 1, w, |i, w| i % w), w, h, |i, w| i / w)
}

/// Summen über eine Fahrt
#[derive(Default)]
pub struct Unrest {
    n: f64,
    /// Mittlere Änderung des Fehlers, und die Hälfte davon, die das nächste Bild zurücknimmt
    flicker: f64,
    blink: f64,
    pops: f64,
    /// Kontrast zwischen Nachbarn, im Bild und im Vergleichsbild
    detail: [f64; 2],
    /// Summe der quadrierten Fehler
    wrong: f64,
    worst: (f64, usize),
    frames: usize,
    last: Option<Field>,
    change: Option<Field>,
    /// Summe der Änderung je Bildpunkt, für die Karte
    pub heat: Field,
}
impl Unrest {
    /// `a`: Bild, `b`: Vergleichsbild, `way`: Bewegung seit dem Bild davor
    pub fn add(&mut self, a: &[f32], b: &[f32], way: &[[f32; 2]], w: usize) {
        let err: Field = a.par_iter().zip(b).map(|(a, b)| a - b).collect();
        let edges = |f: &[f32]| f.par_windows(2).map(|p| (p[1] - p[0]).abs() as f64).sum::<f64>();
        self.detail = [self.detail[0] + edges(a), self.detail[1] + edges(b)];
        self.wrong += err.par_iter().map(|e| (e * e) as f64).sum::<f64>() / err.len() as f64;
        self.heat.resize(err.len(), 0.0);
        if let Some(last) = &self.last {
            let was = pulled(last, way, w);
            let d: Field = err.par_iter().zip(&was).map(|(e, w)| if w.is_nan() { 0.0 } else { e - w }).collect();
            let d = blurred(&d, w);
            let sum = d.par_iter().map(|v| v.abs() as f64).sum::<f64>() / d.len() as f64;
            self.flicker += sum;
            self.pops += d.par_iter().filter(|v| v.abs() > POP).count() as f64 / d.len() as f64;
            if sum > self.worst.0 {
                self.worst = (sum, self.frames);
            }
            if let Some(c) = &self.change {
                let was = pulled(c, way, w);
                let back = |(d, w): (&f32, &f32)| if d * w < 0.0 { d.abs().min(w.abs()) as f64 } else { 0.0 };
                self.blink += d.par_iter().zip(&was).map(back).sum::<f64>() / d.len() as f64;
            }
            self.heat.par_iter_mut().zip(&d).for_each(|(h, d)| *h += d.abs());
            self.n += 1.0;
            self.change = Some(d);
        }
        self.last = Some(err);
        self.frames += 1;
    }
    pub fn flicker(&self) -> f64 {
        self.flicker / self.n.max(1.0) * 100.0
    }
    pub fn result(&self) -> Value {
        json!({
            "flicker_percent": r3(self.flicker()),
            "blink_percent": r3(self.blink / (self.n - 1.0).max(1.0) * 100.0),
            "pops_percent": r3(self.pops / self.n.max(1.0) * 100.0),
            "detail_percent": r3(self.detail[0] / self.detail[1].max(1e-9) * 100.0),
            "psnr_db": r3(-10.0 * (self.wrong / self.frames.max(1) as f64).max(1e-10).log10()),
            "worst_frame": [self.worst.1, r3(self.worst.0 * 100.0)],
        })
    }
    /// Unruhe im Mittel über alle Bildpunkte, die nicht zu dieser Gruppe gehören
    pub fn apart(&self, group: &[u16], not: u16) -> f64 {
        let v = group.iter().zip(&self.heat).filter(|v| *v.0 != not);
        let (n, sum) = v.fold((0u32, 0.0f64), |(n, s), (_, h)| (n + 1, s + *h as f64));
        sum / n.max(1) as f64 / self.n.max(1.0) * 100.0
    }
    /// Je Gruppe: Name, Anteil am Bild, Anteil an der ganzen Unruhe
    pub fn by(&self, group: &[u16], names: &[String]) -> Value {
        let mut sum = vec![(0u32, 0.0f64); names.len()];
        for (g, h) in group.iter().zip(&self.heat) {
            sum[*g as usize].0 += 1;
            sum[*g as usize].1 += *h as f64;
        }
        let all = sum.iter().map(|s| s.1).sum::<f64>().max(1e-9);
        let mut v: Vec<_> = names.iter().zip(sum).filter(|v| v.1.0 > 0).collect();
        v.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        let p = |v: f64| (v * 1000.0).round() / 10.0;
        let one = |(n, s): (&String, (u32, f64))| json!([n, p(s.0 as f64 / group.len() as f64), p(s.1 / all)]);
        v.into_iter().take(8).map(one).collect()
    }
    /// Karte der Unruhe über dem abgedunkelten Bild
    pub fn map(&self, under: &Img) -> Img {
        let k = 6.0 / self.n.max(1.0) as f32;
        let px = under
            .px
            .par_chunks_exact(4)
            .zip(&self.heat)
            .flat_map_iter(|(p, h)| {
                let (h, g) = ((h * k * 255.0).min(255.0), p[1] as f32 * 0.25);
                [g + h, g + h * 0.55, g + h * 0.1, 255.0].map(|v| v.min(255.0) as u8)
            })
            .collect();
        Img { w: under.w, h: under.h, px }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: usize = 16;
    fn stripes(shift: usize, more: f32) -> Field {
        (0..W * W).map(|i| if (i % W + shift).is_multiple_of(4) { 0.8 } else { 0.2 } + more).collect()
    }
    #[test]
    fn a_moving_picture_that_is_only_brighter_is_calm() {
        let mut u = Unrest::default();
        // Der Inhalt wandert je Bild einen Punkt nach links: Er war vorher einen Punkt weiter rechts
        let way = vec![[1.0 / W as f32, 0.0]; W * W];
        (0..5).for_each(|k| u.add(&stripes(k, 0.1), &stripes(k, 0.0), &way, W));
        assert!(u.flicker() < 1e-3, "{}", u.flicker());
    }
    #[test]
    fn a_blur_keeps_the_mean() {
        let f: Field = (0..W * W).map(|i| if i == W * 8 + 8 { 1.0 } else { 0.0 }).collect();
        let b = blurred(&f, W);
        assert!((b.iter().sum::<f32>() - 1.0).abs() < 1e-5 && (b[W * 8 + 8] - 0.140625).abs() < 1e-5);
        assert_eq!((b[W * 6 + 8], b[W * 8 + 6]), (0.375 * 0.0625, 0.375 * 0.0625));
    }
    #[test]
    fn blinking_counts_for_both() {
        let mut u = Unrest::default();
        let way = vec![[0.0; 2]; W * W];
        (0..5).for_each(|k| u.add(&stripes(0, (k & 1) as f32 * 0.1), &stripes(0, 0.0), &way, W));
        let r = u.result();
        assert!((r["flicker_percent"].as_f64().unwrap() - 10.0).abs() < 0.01);
        assert!((r["blink_percent"].as_f64().unwrap() - 10.0).abs() < 0.01);
        assert_eq!(r["pops_percent"], 100.0);
    }
    #[test]
    fn a_single_jump_is_no_blinking() {
        let mut u = Unrest::default();
        let way = vec![[0.0; 2]; W * W];
        (0..6).for_each(|k| u.add(&stripes(0, (k > 2) as u32 as f32 * 0.1), &stripes(0, 0.0), &way, W));
        let r = u.result();
        assert_eq!((r["blink_percent"].as_f64(), r["worst_frame"][0].as_u64()), (Some(0.0), Some(3)));
    }
}
