pub fn step<const N: usize>(j: &[[f32; N]], r: &[f32; N], hold: &[f32]) -> Vec<f32> {
    let n = j.len();
    let dot = |a: &[f32; N], b: &[f32; N]| a.iter().zip(b).map(|(a, b)| (a * b) as f64).sum::<f64>();
    let mut m: Vec<Vec<f64>> = (0..n)
        .map(|y| {
            let mut row: Vec<f64> = (0..n).map(|x| dot(&j[y], &j[x])).collect();
            row[y] += hold[y] as f64;
            row.push(dot(&j[y], r));
            row
        })
        .collect();
    for k in 0..n {
        let best = (k..n).max_by(|a, b| m[*a][k].abs().total_cmp(&m[*b][k].abs())).unwrap();
        m.swap(k, best);
        if m[k][k].abs() < 1e-12 {
            continue;
        }
        let pivot = m[k].clone();
        for row in m.iter_mut().skip(k + 1) {
            let f = row[k] / pivot[k];
            row.iter_mut().zip(&pivot).for_each(|(a, b)| *a -= f * b);
        }
    }
    let mut x = vec![0.0; n];
    for k in (0..n).rev() {
        let rest: f64 = (k + 1..n).map(|i| m[k][i] * x[i]).sum();
        x[k] = if m[k][k].abs() < 1e-12 { 0.0 } else { (m[k][n] - rest) / m[k][k] };
    }
    x.into_iter().map(|v| v as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_the_mix() {
        let j = [[1.0, 0.0, 2.0], [0.0, 3.0, 1.0]];
        let x = step(&j, &[2.0, 1.5, 4.5], &[1e-6, 1e-6]);
        assert!((x[0] - 2.0).abs() < 1e-3 && (x[1] - 0.5).abs() < 1e-3, "{x:?}");
        assert_eq!(step(&[[0.0; 3]], &[1.0; 3], &[1.0]), [0.0]);
    }
}
