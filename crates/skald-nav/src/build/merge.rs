//! Dreiecke zu möglichst großen Vielecken ohne einspringende Ecken zusammenlegen.
use super::triangles::P;
use std::collections::HashMap;

/// Mehr Ecken hat kein Vieleck
pub(crate) const MOST: usize = 8;

fn bends_left(a: P, b: P, c: P) -> bool {
    (b.0 - a.0) as i64 * (c.1 - a.1) as i64 - (b.1 - a.1) as i64 * (c.0 - a.0) as i64 > 0
}
pub(super) fn merge(t: Vec<[P; 3]>) -> Vec<Vec<P>> {
    let mut poly: Vec<Vec<P>> = t.iter().map(|q| q.to_vec()).collect();
    let mut own: Vec<usize> = (0..poly.len()).collect();
    let at: HashMap<(P, P), usize> =
        t.iter().enumerate().flat_map(|(i, q)| (0..3).map(move |k| ((q[k], q[(k + 1) % 3]), i))).collect();
    // Die längsten Kanten zuerst
    let mut inner: Vec<(i64, P, P)> = at
        .keys()
        .filter(|(a, b)| a < b && at.contains_key(&(*b, *a)))
        .map(|(a, b)| (-((a.0 - b.0) as i64).pow(2) - ((a.1 - b.1) as i64).pow(2), *a, *b))
        .collect();
    inner.sort_unstable();
    for (_, a, b) in inner {
        let (i, j) = (root(&mut own, at[&(a, b)]), root(&mut own, at[&(b, a)]));
        if i != j
            && let Some(p) = unite(&poly[i], &poly[j], a, b)
        {
            poly[i] = p;
            poly[j].clear();
            own[j] = i;
        }
    }
    poly.retain(|p| !p.is_empty());
    poly
}
fn root(own: &mut [usize], mut i: usize) -> usize {
    while own[i] != i {
        own[i] = own[own[i]];
        i = own[i];
    }
    i
}
/// `p` enthält die Kante a → b, `q` die Kante b → a
fn unite(p: &[P], q: &[P], a: P, b: P) -> Option<Vec<P>> {
    let (n, m) = (p.len(), q.len());
    if n + m - 2 > MOST {
        return None;
    }
    let i = (0..n).find(|k| p[*k] == a && p[(k + 1) % n] == b)?;
    let j = (0..m).find(|k| q[*k] == b && q[(k + 1) % m] == a)?;
    // Von b in p herum bis a, dann in q weiter bis vor b
    let mut out: Vec<P> = (1..=n).map(|k| p[(i + k) % n]).collect();
    out.extend((2..m).map(|k| q[(j + k) % m]));
    let l = out.len();
    let good = |v: P| {
        let k = out.iter().position(|x| *x == v).unwrap();
        bends_left(out[(k + l - 1) % l], v, out[(k + 1) % l])
    };
    (good(a) && good(b)).then_some(out)
}
