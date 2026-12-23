//! Glatte Kurve durch Punkte: kubisch, mit stetiger Krümmung. Kein Knick, den ein Auto bei 300 km/h spüren würde.

/// Werte an den Knoten `at`, dazwischen kubisch
pub struct Spline {
    at: Vec<f64>,
    v: Vec<f64>,
    /// Zweite Ableitung an den Knoten
    m: Vec<f64>,
}
impl Spline {
    /// `closed`: Der letzte Wert ist derselbe wie der erste
    pub fn new(at: &[f64], v: &[f64], closed: bool) -> Self {
        let n = at.len();
        let mut m = vec![0.0; n];
        let h = |i: usize| (at[i + 1] - at[i]).max(1e-9);
        let bend = |i: usize| (v[i + 1] - v[i]) / h(i);
        // Die Gleichungen sind stark diagonal: Einsetzen kommt in wenigen Runden zur Ruhe
        for _ in 0..80 {
            for i in 0..n {
                let (l, r) = match (i, closed) {
                    (0, true) => (n - 2, 0),
                    (0, false) => continue,
                    (i, true) if i == n - 1 => continue,
                    (i, false) if i == n - 1 => continue,
                    _ => (i - 1, i),
                };
                m[i] = (6.0 * (bend(r) - bend(l)) - h(l) * m[l] - h(r) * m[r + 1]) / (2.0 * (h(l) + h(r)));
            }
            if closed {
                m[n - 1] = m[0];
            }
        }
        Self { at: at.to_vec(), v: v.to_vec(), m }
    }
    /// Wert und Steigung
    pub fn get(&self, x: f64) -> (f64, f64) {
        let i = self.at.partition_point(|a| *a <= x).clamp(1, self.at.len() - 1) - 1;
        let h = (self.at[i + 1] - self.at[i]).max(1e-9);
        let (a, b) = ((self.at[i + 1] - x) / h, (x - self.at[i]) / h);
        let (p, q, s, t) = (self.v[i], self.v[i + 1], self.m[i], self.m[i + 1]);
        let y = a * p + b * q + ((a * a * a - a) * s + (b * b * b - b) * t) * h * h / 6.0;
        (y, (q - p) / h + ((3.0 * b * b - 1.0) * t - (3.0 * a * a - 1.0) * s) * h / 6.0)
    }
}
/// Zwischen den Knoten ohne Überschwingen, für Breite und Neigung
pub fn ease(at: &[f64], v: &[f64], x: f64) -> f64 {
    let i = at.partition_point(|a| *a <= x).clamp(1, at.len() - 1) - 1;
    let t = ((x - at[i]) / (at[i + 1] - at[i]).max(1e-9)).clamp(0.0, 1.0);
    v[i] + (v[i + 1] - v[i]) * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_circle_stays_a_circle() {
        let n = 16;
        let a = |i: usize| i as f64 / n as f64 * std::f64::consts::TAU;
        let at: Vec<f64> = (0..=n).map(a).collect();
        let (x, z) = (at.iter().map(|a| a.cos()).collect::<Vec<_>>(), at.iter().map(|a| a.sin()).collect::<Vec<_>>());
        let (x, z) = (Spline::new(&at, &x, true), Spline::new(&at, &z, true));
        for k in 0..200 {
            let t = k as f64 / 200.0 * std::f64::consts::TAU;
            let r = (x.get(t).0.powi(2) + z.get(t).0.powi(2)).sqrt();
            assert!((r - 1.0).abs() < 1e-3, "{r}");
        }
    }
}
