//! Vielecke in Dreiecke zerlegen, auch solche mit einspringenden Ecken.
use glam::Vec3;

/// Mehr Ecken zerlegt der einfache Weg, sonst dauert ein kaputtes Netz ewig
const MANY: usize = 1000;

/// Fläche mal Normale
fn area(p: &[Vec3]) -> Vec3 {
    let from = p.first().copied().unwrap_or_default();
    p.windows(2).map(|w| (w[0] - from).cross(w[1] - from)).sum()
}
/// Dreiecke aus den Stellen des Vielecks, im selben Umlauf. Es sind immer zwei weniger als Ecken
pub fn cut(p: &[Vec3]) -> Vec<[usize; 3]> {
    let fan = || (2..p.len()).map(|k| [0, k - 1, k]).collect();
    if p.len() <= 3 || p.len() > MANY {
        return fan();
    }
    let up = area(p);
    let side = |a: usize, b: usize, c: usize| (p[b] - p[a]).cross(p[c] - p[a]).dot(up);
    if p.len() == 4 {
        // Beide Teile müssen nach vorn schauen, sonst geht der Schnitt außen vorbei
        let first = side(0, 1, 2).min(side(0, 2, 3));
        let other = side(1, 2, 3).min(side(1, 3, 0));
        return if first >= 0.0 || first >= other { fan() } else { vec![[1, 2, 3], [1, 3, 0]] };
    }
    let mut left: Vec<usize> = (0..p.len()).collect();
    if (0..p.len()).all(|k| side(k, (k + 1) % p.len(), (k + 2) % p.len()) >= 0.0) {
        return fan();
    }
    let mut out = vec![];
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|k| {
            let [a, b, c] = [left[(k + n - 1) % n], left[*k], left[(k + 1) % n]];
            let within = |q: usize| side(a, b, q) >= 0.0 && side(b, c, q) >= 0.0 && side(c, a, q) >= 0.0;
            let same = |q: usize| [a, b, c].iter().any(|k| p[*k] == p[q]);
            side(a, b, c) > 0.0 && !left.iter().any(|q| !same(*q) && within(*q))
        });
        // Nichts passt: Das Vieleck schneidet sich selbst
        let k = ear.unwrap_or(0);
        out.push([left[(k + n - 1) % n], left[k], left[(k + 1) % n]]);
        left.remove(k);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn whole(p: &[[f32; 2]]) {
        let p: Vec<Vec3> = p.iter().map(|q| Vec3::new(q[0], q[1], 0.0)).collect();
        let parts: Vec<f32> = cut(&p).iter().map(|t| area(&t.map(|k| p[k])).z).collect();
        assert_eq!(parts.len(), p.len() - 2);
        assert!(parts.iter().all(|a| *a >= 0.0), "a part is upside down: {parts:?}");
        assert!((parts.iter().sum::<f32>() - area(&p).z).abs() < 1e-5, "{parts:?}");
    }
    #[test]
    fn every_corner_stays_inside() {
        whole(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        // Ein Pfeil: Der Schnitt von der ersten Ecke aus ginge daneben
        whole(&[[1.0, 0.0], [2.0, 2.0], [1.0, 1.0], [0.0, 2.0]]);
        whole(&[[2.0, 2.0], [1.0, 1.0], [0.0, 2.0], [1.0, 0.0]]);
        whole(&[[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [2.0, 3.0], [2.0, 1.0], [1.0, 1.0], [1.0, 3.0], [0.0, 3.0]]);
        assert_eq!(cut(&[Vec3::ZERO; 6]).len(), 4, "a face without an area does not hang");
    }
}
