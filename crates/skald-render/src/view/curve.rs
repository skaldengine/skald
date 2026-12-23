//! Kurven durch wenige Punkte, ohne Überschwingen (Fritsch und Carlson 1980).

pub const CURVE: usize = 64;

/// Werte an [`CURVE`] gleichmäßigen Stellen von 0 bis 1. Ohne Punkte: gerade
pub fn curve(points: &[[f32; 2]]) -> [f32; CURVE] {
    let mut p = points.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    p.dedup_by(|a, b| a[0] - b[0] < 1e-4);
    let at = |i: usize| i as f32 / (CURVE - 1) as f32;
    match p[..] {
        [] => return std::array::from_fn(at),
        [q] => return std::array::from_fn(|i| (at(i) + q[1] - q[0]).clamp(0.0, 1.0)),
        _ => {}
    }
    let slope: Vec<f32> = p.windows(2).map(|w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0])).collect();
    let tangent = |i: usize| match (i.checked_sub(1).map(|k| slope[k]), slope.get(i)) {
        (Some(a), Some(b)) if a * b <= 0.0 => 0.0,
        // Das harmonische Mittel hält die Kurve zwischen ihren Punkten
        (Some(a), Some(b)) => 2.0 * a * b / (a + b),
        (Some(a), None) => a,
        (None, b) => *b.unwrap_or(&1.0),
    };
    std::array::from_fn(|k| {
        let x = at(k);
        let i = p.partition_point(|q| q[0] <= x);
        if i == 0 {
            return p[0][1];
        }
        if i == p.len() {
            return p[i - 1][1];
        }
        let (a, b, h) = (p[i - 1], p[i], p[i][0] - p[i - 1][0]);
        let t = (x - a[0]) / h;
        let (t2, t3) = (t * t, t * t * t);
        let y = a[1] * (2.0 * t3 - 3.0 * t2 + 1.0)
            + b[1] * (3.0 * t2 - 2.0 * t3)
            + h * (tangent(i - 1) * (t3 - 2.0 * t2 + t) + tangent(i) * (t3 - t2));
        y.clamp(0.0, 1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passes_its_points_and_never_turns_back() {
        let c = curve(&[[0.0, 0.0], [0.25, 0.15], [0.75, 0.88], [1.0, 1.0]]);
        assert!(c.windows(2).all(|w| w[1] >= w[0]));
        assert!((c[(CURVE - 1) / 4] - 0.15).abs() < 0.02);
        assert_eq!((c[0], c[CURVE - 1]), (0.0, 1.0));
        let straight = curve(&[]);
        assert!((straight[31] - 31.0 / 63.0).abs() < 1e-6);
    }
}
