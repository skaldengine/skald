//! Woran ein Unterschied wahrscheinlich liegt: Helligkeit, Farbe, Verschiebung, Rauschen, Schärfe oder etwas Neues.
use crate::engine::Img;
use std::fmt;

/// Größte Verschiebung, nach der gesucht wird, in Bildpunkten
const REACH: i32 = 40;

#[derive(Clone, Debug, PartialEq)]
pub enum Cause {
    /// Lichtmenge neu / alt
    Brighter(f32),
    /// Änderung der Lichtmenge von Rot, Grün und Blau
    Colour([f32; 3]),
    /// Rechts und unten in Bildpunkten
    Moved([i32; 2]),
    Noise,
    /// Feine Zeichnung neu / alt
    Detail(f32),
    /// Etwas ist da, das vorher nicht da war, oder umgekehrt
    Content,
}
impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let percent = |g: &f32| (g - 1.0).abs() * 100.0;
        match self {
            Cause::Brighter(g) if *g > 1.0 => write!(f, "exposure or light: {:.0} % brighter", percent(g)),
            Cause::Brighter(g) => write!(f, "exposure or light: {:.0} % darker", percent(g)),
            Cause::Colour(g) => {
                let [r, _, b] = g;
                let word = if r > b { "warmer" } else { "cooler" };
                let part = |v: &f32| format!("{:+.0} %", (v - 1.0) * 100.0);
                write!(f, "colour: {word} (red {}, green {}, blue {})", part(&g[0]), part(&g[1]), part(&g[2]))
            }
            Cause::Moved([x, y]) => {
                let side = |v: i32, a, b| {
                    if v == 0 { None } else { Some(format!("{} px {}", v.abs(), [a, b][(v > 0) as usize])) }
                };
                let way: Vec<_> = [side(*x, "left", "right"), side(*y, "up", "down")].into_iter().flatten().collect();
                write!(f, "moved {}", way.join(" and "))
            }
            Cause::Noise => write!(f, "noise: the same on average, different from pixel to pixel"),
            Cause::Detail(g) if *g < 1.0 => write!(f, "softer: {:.0} % less fine detail", percent(g)),
            Cause::Detail(g) => write!(f, "sharper: {:.0} % more fine detail", percent(g)),
            Cause::Content => write!(f, "something appeared, vanished or changed its shape"),
        }
    }
}

/// Ursache in einem Rechteck: links, oben, Breite, Höhe
pub fn find(a: &Img, b: &Img, r: [u32; 4]) -> Cause {
    let (x, y) = (Cells::new(a, r), Cells::new(b, r));
    let fine = mean(x.luma.iter().zip(&y.luma).map(|(a, b)| (a - b).abs()));
    let coarse = mean(x.cell.iter().zip(&y.cell).map(|(a, b)| (0..3).map(|c| (a[c] - b[c]).abs()).sum::<f32>() / 3.0));
    // Wie viel Unterschied bleibt, wenn man die drei Farben mit festen Faktoren angleicht?
    let gain = [0, 1, 2].map(|c| median(x.cell.iter().zip(&y.cell).map(|(a, b)| (b[c] + 2e-3) / (a[c] + 2e-3))));
    let rest =
        mean(x.cell.iter().zip(&y.cell).map(|(a, b)| (0..3).map(|c| (a[c] * gain[c] - b[c]).abs()).sum::<f32>() / 3.0));
    if coarse > 1e-4 && rest < coarse * 0.4 {
        let g = gain.iter().sum::<f32>() / 3.0;
        let spread = gain.iter().map(|v| (v / g - 1.0).abs()).fold(0.0, f32::max);
        if spread > 0.04 && spread > (g - 1.0).abs() * 0.25 {
            return Cause::Colour(gain);
        }
        if (g - 1.0).abs() > 0.015 {
            return Cause::Brighter(g);
        }
    }
    if let Some(m) = moved(a, b, r) {
        return Cause::Moved(m);
    }
    // Neues Licht trifft nicht alles gleich, Schatten bleiben dunkel. Aber es verschiebt nichts und geht in eine Richtung.
    if alike(&x.soft, &y.soft) > 0.93 && coarse > 1e-4 {
        let g = gain.iter().sum::<f32>() / 3.0;
        let same = x.soft.iter().zip(&y.soft).filter(|(a, b)| (*b - *a) * (g - 1.0) > 0.0).count();
        if same * 10 > x.soft.len() * 7 && (g - 1.0).abs() > 0.03 {
            return Cause::Brighter(g);
        }
    }
    let (soft_a, soft_b) = (x.detail(), y.detail());
    let calm = mean(x.soft.iter().zip(&y.soft).map(|(a, b)| (a - b).abs()));
    let ratio = (soft_b + 0.05) / (soft_a + 0.05);
    if calm < fine * 0.35 {
        return if (0.7..1.4).contains(&ratio) || ratio >= 1.4 && fine > 3.0 {
            Cause::Noise
        } else {
            Cause::Detail(ratio)
        };
    }
    Cause::Content
}

/// Rechteck eines Bildes: Helligkeit je Punkt, weich gezeichnet, und Farbe je Feld in linearem Licht
struct Cells {
    luma: Vec<f32>,
    soft: Vec<f32>,
    cell: Vec<[f32; 3]>,
}
impl Cells {
    fn new(i: &Img, [x0, y0, w, h]: [u32; 4]) -> Self {
        const K: u32 = 8;
        let (mut luma, mut soft, mut cell) = (vec![], vec![], vec![]);
        for cy in 0..h / K {
            for cx in 0..w / K {
                let (mut sum, mut l) = ([0.0; 3], 0.0);
                for k in 0..K * K {
                    let (x, y) = (x0 + cx * K + k % K, y0 + cy * K + k / K);
                    let v = luminance(i, x, y);
                    luma.push(v);
                    l += v;
                    (0..3).for_each(|c| sum[c] += crate::see::flip::color::linear(at(i, x, y)[c] as f32 / 255.0));
                }
                let n = (K * K) as f32;
                soft.push(l / n);
                cell.push(sum.map(|v| v / n));
            }
        }
        Self { luma, soft, cell }
    }
    /// Mittlere Abweichung der Punkte von ihrem Feld
    fn detail(&self) -> f32 {
        mean(self.luma.chunks(64).zip(&self.soft).flat_map(|(c, m)| c.iter().map(move |v| (v - m).abs())))
    }
}
fn at(i: &Img, x: u32, y: u32) -> &[u8] {
    &i.px[((y * i.w + x) * 4) as usize..][..3]
}
fn luminance(i: &Img, x: u32, y: u32) -> f32 {
    let p = at(i, x, y);
    p[0] as f32 * 0.3 + p[1] as f32 * 0.6 + p[2] as f32 * 0.1
}
fn mean(v: impl Iterator<Item = f32>) -> f32 {
    let (n, s) = v.fold((0u32, 0.0f64), |(n, s), v| (n + 1, s + v as f64));
    (s / n.max(1) as f64) as f32
}
fn median(v: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = v.collect();
    if v.is_empty() {
        return 1.0;
    }
    let k = v.len() / 2;
    *v.select_nth_unstable_by(k, f32::total_cmp).1
}
/// Korrelation zweier Reihen: 1 = dieselbe Zeichnung, nur heller, dunkler oder kontrastreicher
fn alike(a: &[f32], b: &[f32]) -> f32 {
    let (ma, mb) = (mean(a.iter().copied()), mean(b.iter().copied()));
    let sum = |x: &[f32], mx: f32, y: &[f32], my: f32| mean(x.iter().zip(y).map(|(x, y)| (x - mx) * (y - my)));
    sum(a, ma, b, mb) / (sum(a, ma, a, ma) * sum(b, mb, b, mb)).sqrt().max(1e-6)
}
/// Passt das neue Bild verschoben deutlich besser auf das alte? Erst grob, dann auf den Punkt genau.
fn moved(a: &Img, b: &Img, [x0, y0, w, h]: [u32; 4]) -> Option<[i32; 2]> {
    let n = ((w * h) as f32 / 1500.0).sqrt().max(1.0);
    let points: Vec<[i32; 2]> = (0..(h as f32 / n) as u32)
        .flat_map(|j| (0..(w as f32 / n) as u32).map(move |i| (i, j)))
        .map(|(i, j)| [(x0 as f32 + (i as f32 + 0.5) * n) as i32, (y0 as f32 + (j as f32 + 0.5) * n) as i32])
        .collect();
    let miss = |d: [i32; 2]| {
        mean(points.iter().filter_map(|p| {
            let q = [p[0] + d[0], p[1] + d[1]];
            let inside = q[0] >= 0 && q[1] >= 0 && q[0] < b.w as i32 && q[1] < b.h as i32;
            inside.then(|| (luminance(a, p[0] as u32, p[1] as u32) - luminance(b, q[0] as u32, q[1] as u32)).abs())
        }))
    };
    let (still, mut best) = (miss([0, 0]), [0, 0]);
    let mut least = still;
    for step in [4, 1] {
        let (mid, r) = (best, if step == 4 { REACH / 4 } else { 4 });
        for y in -r..=r {
            for x in -r..=r {
                let d = [mid[0] + x * step, mid[1] + y * step];
                let m = miss(d);
                if m < least {
                    (least, best) = (m, d);
                }
            }
        }
    }
    (best != [0, 0] && least < still * 0.45).then_some(best)
}
