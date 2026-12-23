//! Abstand jedes Punkts zum nächsten markierten, genau (Felzenszwalb und Huttenlocher 2012): je Spalte eine Hülle aus
//! Parabeln, dann je Zeile.
use super::Field;
use rayon::prelude::*;

/// In Metern. Ohne Markierung überall 1e9
pub fn distance(like: &Field, mark: impl Fn(usize) -> bool + Sync) -> Field {
    let n = like.n;
    const FAR: f32 = 1e12;
    // Spalten: Wege von oben und unten genügen
    let mut col: Vec<f32> = vec![0.0; n * n];
    col.par_chunks_mut(n).enumerate().for_each(|(i, c)| {
        let mut d = FAR.sqrt();
        for (j, c) in c.iter_mut().enumerate() {
            d = if mark(j * n + i) { 0.0 } else { d + 1.0 };
            *c = d;
        }
        d = FAR.sqrt();
        for j in (0..n).rev() {
            d = if mark(j * n + i) { 0.0 } else { d + 1.0 };
            c[j] = c[j].min(d);
        }
    });
    let mut out = vec![0.0; n * n];
    out.par_chunks_mut(n).enumerate().for_each(|(j, row)| {
        let f = |i: usize| (col[i * n + j] * col[i * n + j]).min(FAR);
        let (mut v, mut z) = (vec![0usize; n], vec![0f32; n + 1]);
        let mut k = 0;
        (z[0], z[1]) = (f32::MIN, f32::MAX);
        for q in 1..n {
            let cut = |p: usize| ((f(q) + (q * q) as f32) - (f(p) + (p * p) as f32)) / (2 * (q - p)) as f32;
            let mut s = cut(v[k]);
            while k > 0 && s <= z[k] {
                k -= 1;
                s = cut(v[k]);
            }
            k += 1;
            (v[k], z[k], z[k + 1]) = (q, s, f32::MAX);
        }
        k = 0;
        for (q, o) in row.iter_mut().enumerate() {
            while z[k + 1] < q as f32 {
                k += 1;
            }
            let d = (q as f32 - v[k] as f32).powi(2) + f(v[k]);
            *o = if d >= FAR { 1e9 } else { d.sqrt() * like.step };
        }
    });
    like.like(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distances_are_exact() {
        let f = Field::new(40, 0.0, 2.0);
        let marks = [(3usize, 5usize), (30, 8), (17, 33)];
        let d = distance(&f, |k| marks.iter().any(|m| m.1 * 40 + m.0 == k));
        for j in 0..40 {
            for i in 0..40 {
                let want = marks
                    .iter()
                    .map(|m| ((m.0 as f32 - i as f32).powi(2) + (m.1 as f32 - j as f32).powi(2)).sqrt() * 2.0)
                    .fold(f32::MAX, f32::min);
                assert!((d.v[j * 40 + i] - want).abs() < 1e-2, "{i} {j} {} {want}", d.v[j * 40 + i]);
            }
        }
        assert_eq!(distance(&f, |_| false).v[77], 1e9);
    }
}
