//! Suchen nach dem Aussehen: Farbe, Helligkeit und Umriss eines Vorschaubilds als ein paar Zahlen, die sich
//! vergleichen lassen.
use egui::ColorImage;

/// Felder je Kante
const N: usize = 4;
/// Je Feld Helligkeit, zwei Farbachsen und wie viel davon bedeckt ist
pub type Look = [[f32; 4]; N * N];

pub fn of(i: &ColorImage) -> Look {
    let [w, h] = i.resolution();
    let (mut sum, mut n) = ([[0.0f32; 4]; N * N], [0.0f32; N * N]);
    for (k, p) in i.pixels().iter().enumerate() {
        let f = (k / w * N / h.max(1)).min(N - 1) * N + (k % w * N / w).min(N - 1);
        let [r, g, b, a] = p.to_array().map(|c| c as f32 / 255.0);
        // Farben liegen schon mit ihrer Deckung malgenommen vor
        let l = 0.3 * r + 0.59 * g + 0.11 * b;
        for (s, v) in sum[f].iter_mut().zip([l, r - g, 0.5 * (r + g) - b, a]) {
            *s += v;
        }
        n[f] += 1.0;
    }
    for (s, n) in sum.iter_mut().zip(n) {
        let a = s[3].max(1e-3);
        for v in &mut s[..3] {
            *v /= a;
        }
        s[3] /= n.max(1.0);
    }
    sum
}
/// 0 = gleich. Ein Feld ohne etwas darin hat keine Farbe, die stören könnte
pub fn distance(a: &Look, b: &Look) -> f32 {
    let one = |(a, b): (&[f32; 4], &[f32; 4])| {
        let both = a[3].min(b[3]);
        let d = |k: usize, w: f32| ((a[k] - b[k]) * w).powi(2);
        both * (d(0, 1.0) + d(1, 2.5) + d(2, 2.5)) + 0.5 * d(3, 1.0)
    };
    a.iter().zip(b).map(one).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;
    fn disc(c: Color32, r: f32) -> Look {
        let px = (0..64 * 64).map(|k| {
            let (x, y) = ((k % 64) as f32 - 31.5, (k / 64) as f32 - 31.5);
            if x.hypot(y) < r { c } else { Color32::TRANSPARENT }
        });
        of(&ColorImage::new([64, 64], px.collect()))
    }
    #[test]
    fn colour_and_outline_count() {
        let moss = disc(Color32::from_rgb(70, 110, 40), 24.0);
        let near = disc(Color32::from_rgb(80, 118, 50), 24.0);
        let small = disc(Color32::from_rgb(70, 110, 40), 8.0);
        let brick = disc(Color32::from_rgb(160, 60, 40), 24.0);
        assert_eq!(distance(&moss, &moss), 0.0);
        assert!(distance(&moss, &near) < distance(&moss, &brick));
        assert!(distance(&moss, &near) < distance(&moss, &small));
    }
}
