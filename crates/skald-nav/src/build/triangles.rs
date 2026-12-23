//! Umriss mit Löchern in Dreiecke teilen. Ecken liegen auf ganzen Zahlen, darum entscheidet nie ein Rundungsfehler.
use std::collections::HashMap;

pub(super) type P = (i32, i32);

fn area2(a: P, b: P, c: P) -> i64 {
    (b.0 - a.0) as i64 * (c.1 - a.1) as i64 - (b.1 - a.1) as i64 * (c.0 - a.0) as i64
}
fn left(a: P, b: P, c: P) -> bool {
    area2(a, b, c) > 0
}
fn left_on(a: P, b: P, c: P) -> bool {
    area2(a, b, c) >= 0
}
fn between(a: P, b: P, c: P) -> bool {
    area2(a, b, c) == 0
        && if a.0 != b.0 {
            (a.0.min(b.0)..=a.0.max(b.0)).contains(&c.0)
        } else {
            (a.1.min(b.1)..=a.1.max(b.1)).contains(&c.1)
        }
}
fn cross(a: P, b: P, c: P, d: P) -> bool {
    let z = [area2(a, b, c), area2(a, b, d), area2(c, d, a), area2(c, d, b)];
    !z.contains(&0) && (z[0] > 0) != (z[1] > 0) && (z[2] > 0) != (z[3] > 0)
}
fn touch(a: P, b: P, c: P, d: P) -> bool {
    cross(a, b, c, d) || between(a, b, c) || between(a, b, d) || between(c, d, a) || between(c, d, b)
}
/// Zeigt die Strecke von der Ecke `k` nach `to` ins Innere?
fn in_cone(v: &[P], k: usize, to: P) -> bool {
    let n = v.len();
    let (p, before, next) = (v[k], v[(k + n - 1) % n], v[(k + 1) % n]);
    if left_on(p, next, before) {
        left(p, to, before) && left(to, p, next)
    } else {
        !(left_on(p, to, next) && left_on(to, p, before))
    }
}
fn free(v: &[P], a: P, b: P) -> bool {
    let n = v.len();
    (0..n).all(|k| {
        let (c, d) = (v[k], v[(k + 1) % n]);
        [c, d].iter().any(|e| *e == a || *e == b) || !touch(a, b, c, d)
    })
}

/// Löcher mit doppelten Kanten an den Umriss hängen
fn join(mut out: Vec<P>, mut holes: Vec<Vec<P>>) -> Option<Vec<P>> {
    holes.sort_by_key(|h| h.iter().min().copied());
    while !holes.is_empty() {
        let h = holes.remove(0);
        let mut all: Vec<(i64, usize, usize)> = vec![];
        for (i, a) in out.iter().enumerate() {
            for (j, b) in h.iter().enumerate() {
                let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
                all.push((dx * dx + dz * dz, i, j));
            }
        }
        all.sort_unstable();
        let good = |i: usize, j: usize| {
            let (a, b) = (out[i], h[j]);
            in_cone(&out, i, b) && free(&out, a, b) && free(&h, a, b) && holes.iter().all(|o| free(o, a, b))
        };
        let (_, i, j) = *all.iter().find(|(_, i, j)| good(*i, *j))?;
        let mut new = out[..=i].to_vec();
        new.extend(h[j..].iter().chain(&h[..=j]));
        new.extend(&out[i..]);
        out = new;
    }
    Some(out)
}

/// Dreiecke, gegen den Uhrzeigersinn. `None`: der Umriss schneidet sich selbst.
pub(super) fn triangulate(outline: Vec<P>, holes: Vec<Vec<P>>) -> Option<Vec<[P; 3]>> {
    let mut v = join(outline, holes)?;
    let mut out = Vec::with_capacity(v.len());
    let ear = |v: &[P], k: usize| {
        let n = v.len();
        let (i, j) = ((k + n - 1) % n, (k + 1) % n);
        in_cone(v, i, v[j]) && in_cone(v, j, v[i]) && free(v, v[i], v[j])
    };
    let mut good: Vec<bool> = (0..v.len()).map(|k| ear(&v, k)).collect();
    while v.len() > 3 {
        let n = v.len();
        // Doppelte und gerade Ecken kosten nichts
        if let Some(k) = (0..n).find(|k| v[*k] == v[(k + 1) % n]) {
            v.remove(k);
            good = (0..v.len()).map(|k| ear(&v, k)).collect();
            continue;
        }
        let len = |k: usize| {
            let (a, b) = (v[(k + n - 1) % n], v[(k + 1) % n]);
            (a.0 - b.0) as i64 * (a.0 - b.0) as i64 + (a.1 - b.1) as i64 * (a.1 - b.1) as i64
        };
        let k = (0..n).filter(|k| good[*k]).min_by_key(|k| len(*k))?;
        out.push([v[(k + n - 1) % n], v[k], v[(k + 1) % n]]);
        v.remove(k);
        good.remove(k);
        let n = v.len();
        for m in [(k + n - 1) % n, k % n] {
            good[m] = ear(&v, m);
        }
    }
    if v.len() == 3 && left(v[0], v[1], v[2]) {
        out.push([v[0], v[1], v[2]]);
    }
    smooth(&mut out);
    Some(out)
}
/// Kanten umlegen, bis kein Dreieck unnötig spitz ist (Delaunay)
fn smooth(t: &mut [[P; 3]]) {
    let mut at: HashMap<(P, P), usize> = HashMap::new();
    for (i, q) in t.iter().enumerate() {
        at.extend((0..3).map(|k| ((q[k], q[(k + 1) % 3]), i)));
    }
    let mut open: Vec<(P, P)> = t.iter().flat_map(|q| [(q[0], q[1]), (q[1], q[2]), (q[2], q[0])]).collect();
    let mut left_over = t.len() * 30;
    while let Some((a, b)) = open.pop() {
        let (Some(&i), Some(&j)) = (at.get(&(a, b)), at.get(&(b, a))) else { continue };
        if left_over == 0 || i == j {
            break;
        }
        left_over -= 1;
        let far = |q: &[P; 3]| q.iter().copied().find(|p| *p != a && *p != b);
        let (Some(c), Some(d)) = (far(&t[i]), far(&t[j])) else { continue };
        if !left(c, a, d) || !left(d, b, c) || !in_circle(a, b, c, d) {
            continue;
        }
        at.remove(&(a, b));
        at.remove(&(b, a));
        (t[i], t[j]) = ([c, a, d], [d, b, c]);
        for (n, q) in [(i, t[i]), (j, t[j])] {
            for k in 0..3 {
                at.insert((q[k], q[(k + 1) % 3]), n);
                open.push((q[k], q[(k + 1) % 3]));
            }
        }
    }
}
/// Liegt `d` im Umkreis von a b c?
fn in_circle(a: P, b: P, c: P, d: P) -> bool {
    let m = [a, b, c].map(|p| {
        let (x, z) = ((p.0 - d.0) as i128, (p.1 - d.1) as i128);
        [x, z, x * x + z * z]
    });
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    det > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn area(t: &[[P; 3]]) -> i64 {
        t.iter().map(|q| area2(q[0], q[1], q[2])).sum()
    }
    #[test]
    fn holes_stay_open() {
        let out = vec![(0, 0), (20, 0), (20, 20), (0, 20)];
        let hole = |x: i32, z: i32| vec![(x, z), (x, z + 4), (x + 4, z + 4), (x + 4, z)];
        let t = triangulate(out, vec![hole(3, 3), hole(12, 10), hole(3, 12)]).unwrap();
        assert_eq!(area(&t), 2 * (400 - 48));
        assert!(t.iter().all(|q| left(q[0], q[1], q[2])));
    }
    #[test]
    fn crossing_outlines_are_refused_or_covered() {
        assert!(triangulate(vec![(0, 0), (10, 10), (10, 0), (0, 10)], vec![]).is_none_or(|t| area(&t) <= 200));
    }
}
