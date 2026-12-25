//! Fäden zu vieren: Keine zwei in einem Bündel teilen sich einen losen Punkt, deshalb rechnet sie der Prozessor in einem
//! Zug. Die Reihenfolge der Bündel ist die der Fäden, der Zug der Naht kommt also weiter in einer Runde bis zum Saum.
use super::net::{Thread, Tie};
use glam::Vec3A;

/// So viele angefangene Bündel zurück darf ein Faden noch einsteigen
const BACK: usize = 6;
type Four = [f32; 4];

#[derive(Clone, Copy, Debug)]
pub(super) struct Quad {
    a: [u16; 4],
    b: [u16; 4],
    /// Beweglichkeit der Enden und ihre Summe. Leere Plätze zeigen auf den ersten, angenähten Punkt
    fa: Four,
    fb: Four,
    len: Four,
    pub tie: Tie,
}
pub(super) fn bundle(threads: &[Thread]) -> Vec<Quad> {
    let mut out: Vec<(Quad, usize)> = vec![];
    for t in threads {
        let shares = |q: &(Quad, usize)| {
            let loose = |i: u16, free: f32| free > 0.0 && (q.0.a[..q.1].contains(&i) || q.0.b[..q.1].contains(&i));
            loose(t.a, t.free[0]) || loose(t.b, t.free[1])
        };
        // Nicht an einem Bündel vorbei, das denselben Punkt bewegt
        let mut at = None;
        for k in (0..out.len()).rev().take(BACK) {
            if out[k].0.tie != t.tie || shares(&out[k]) {
                break;
            }
            if out[k].1 < 4 {
                at = Some(k);
            }
        }
        let k = at.unwrap_or_else(|| {
            let (i, f) = ([0; 4], [0.0; 4]);
            out.push((Quad { a: i, b: i, fa: f, fb: f, len: f, tie: t.tie }, 0));
            out.len() - 1
        });
        let (q, n) = &mut out[k];
        (q.a[*n], q.b[*n], q.fa[*n], q.fb[*n], q.len[*n]) = (t.a, t.b, t.free[0], t.free[1], t.len);
        *n += 1;
    }
    out.into_iter().map(|q| q.0).collect()
}
/// Vier Fäden auf ihre Länge bringen. `soft`: Nachgiebigkeit durch das Quadrat der Schrittlänge, bei Bahnen und
/// Querfäden je Meter Faden. `wide`: So viel ihrer Länge behalten Querfäden, wenn sie zusammengeschoben werden
#[inline(always)]
pub(super) fn pull(p: &mut [Vec3A], q: &Quad, scale: f32, soft: f32, wide: f32) {
    let d = [0, 1, 2, 3].map(|k| p[q.b[k] as usize] - p[q.a[k] as usize]);
    let mut l = [0.0; 4];
    // Kleine Schleifen über vier Zahlen: Daraus macht der Übersetzer je einen Befehl
    for k in 0..4 {
        l[k] = d[k].length_squared();
    }
    let (mut want, mut free) = ([0.0; 4], [0.0; 4]);
    for k in 0..4 {
        l[k] = l[k].sqrt();
        want[k] = q.len[k] * scale;
        free[k] = q.fa[k] + q.fb[k] + if q.tie == Tie::Bend { soft } else { soft * want[k] };
    }
    match q.tie {
        Tie::Warp => {}
        Tie::Weft => (0..4).for_each(|k| want[k] = more(less(l[k], want[k]), want[k] * wide)),
        // Knicken heißt, dass zwei Punkte über den mittleren hinweg näher rücken
        Tie::Bend => (0..4).for_each(|k| want[k] = more(l[k], want[k])),
    }
    let mut s = [0.0; 4];
    for k in 0..4 {
        s[k] = (l[k] - want[k]) / more(l[k] * free[k], 1e-9);
    }
    for k in 0..4 {
        let s = d[k] * s[k];
        p[q.a[k] as usize] += s * q.fa[k];
        p[q.b[k] as usize] -= s * q.fb[k];
    }
}
// Wie `min` und `max`, aber ohne die Rücksicht auf NaN: ein Befehl statt fünf
#[inline(always)]
fn less(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}
#[inline(always)]
fn more(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloth::Net;
    use glam::Vec3;
    #[test]
    fn every_thread_once_and_no_point_twice() {
        for closed in [false, true] {
            let rest = (0..9 * 8).map(|i| Vec3::new((i / 8) as f32, -((i % 8) as f32), 0.0)).collect();
            let n = Net::new(rest, 9, 8, closed);
            let q = bundle(&n.threads);
            let mut all = vec![];
            for q in &q {
                let mut seen = vec![];
                for k in (0..4).filter(|k| q.fa[*k] + q.fb[*k] > 0.0) {
                    all.push((q.a[k], q.b[k]));
                    seen.extend((q.fa[k] > 0.0).then_some(q.a[k]));
                    seen.extend((q.fb[k] > 0.0).then_some(q.b[k]));
                }
                let n = seen.len();
                seen.sort();
                seen.dedup();
                assert_eq!(n, seen.len());
            }
            let mut want: Vec<_> = n.threads.iter().map(|t| (t.a, t.b)).collect();
            (all.sort(), want.sort());
            assert_eq!(all, want);
            println!("{} threads in {} bundles", want.len(), q.len());
            assert!(q.len() * 4 < want.len() * 3 / 2, "{} for {}", q.len(), want.len());
        }
    }
}
