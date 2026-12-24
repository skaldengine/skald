//! Eine Straße zwischen ihren Kreuzungen in Spuren aufteilen.
use super::{
    agent::NONE,
    meet::Meet,
    net::{Arm, Lay, Link, LinkKind, Net},
    path::{Path, right},
};
use glam::{Vec3, Vec3Swizzles};

/// Abstand der Punkte einer Spur, und kürzer lohnt sich keine, m
const STEP: f32 = 3.0;
const SHORT: f32 = 4.0;

/// Mitte der Straße von `a` bis `b` Meter, `a` darf hinter `b` liegen, wenn sie geschlossen ist
fn middle(road: &Path, closed: bool, a: f32, b: f32) -> Vec<(Vec3, Vec3)> {
    let far = if b > a || !closed { b - a } else { b - a + road.len };
    let n = (far / STEP).ceil().max(2.0) as usize;
    let at = |i: usize| {
        let s = a + far * i as f32 / n as f32;
        road.at(if closed { s.rem_euclid(road.len) } else { s })
    };
    (0..=n).map(at).collect()
}
/// Stücke einer Straße zwischen den Kreuzungen: von, bis, und an welcher sie anfangen und enden
fn pieces(l: &Lay, len: f32, cuts: &mut Vec<(f32, f32, u32)>) -> Vec<(f32, f32, u32, u32)> {
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some((first, last)) = cuts.first().zip(cuts.last()).map(|(a, b)| (*a, *b)) else {
        return vec![(0.0, len, NONE, NONE)];
    };
    let mut out: Vec<_> = cuts.windows(2).map(|w| (w[0].1, w[1].0, w[0].2, w[1].2)).collect();
    out.retain(|p| p.1 - p.0 > SHORT);
    if l.closed {
        // Über den Anfang hinweg
        if len - last.1 + first.0 > SHORT {
            out.push((last.1.rem_euclid(len), first.0.rem_euclid(len), last.2, first.2));
        }
    } else {
        if first.0 > SHORT {
            out.insert(0, (0.0, first.0, NONE, first.2));
        }
        if len - last.1 > SHORT {
            out.push((last.1, len, last.2, NONE));
        }
    }
    out
}
pub(super) fn lay(net: &mut Net, all: &[Lay], k: usize, meets: &[Meet]) {
    let l = &all[k];
    let road = Path::new(l.points.clone(), l.speed, f32::MAX);
    let mut cuts = vec![];
    for (n, m) in meets.iter().enumerate() {
        let on: Vec<f32> = m.roads.iter().filter(|r| r.0 == k).map(|r| r.1).collect();
        // Kommt sie zweimal weit auseinander vorbei, sind es zwei Schnitte
        for s in on {
            let (a, b) = (s - m.radius, s + m.radius);
            match cuts.iter_mut().find(|c: &&mut (f32, f32, u32)| c.2 == n as u32 && a < c.1 && b > c.0) {
                Some(c) => (c.0, c.1) = (c.0.min(a), c.1.max(b)),
                None => cuts.push((a, b, n as u32)),
            }
        }
    }
    // Endet sie hier, gehört sie nicht zu denen, die hindurchführen
    let through = |n: u32| l.closed || cuts.iter().any(|c| c.2 == n && c.0 > SHORT && road.len - c.1 > SHORT);
    let passes: Vec<(u32, bool)> = cuts.iter().map(|c| (c.2, through(c.2))).collect();
    let hand = net.hand;
    for (a, b, from, to) in pieces(l, road.len, &mut cuts) {
        let mid = middle(&road, l.closed, a, b);
        let ways: &[bool] = if l.one_way { &[true] } else { &[true, false] };
        let wide = l.width / (l.lanes.max(1) * ways.len() as u32) as f32;
        let mut made: Vec<Vec<u32>> = vec![];
        for ahead in ways {
            let mut lanes = vec![];
            for i in 0..l.lanes.max(1) {
                // Von der Mitte aus gezählt, in der Einbahnstraße von der schnellen Seite aus
                let edge = if l.one_way { -l.width * 0.5 } else { 0.0 };
                let from_mid = edge + (i as f32 + 0.5) * wide;
                let off = |(p, d): &(Vec3, Vec3)| {
                    let r = right(*d) * if *ahead { hand } else { -hand };
                    *p + r * from_mid
                };
                let mut points: Vec<Vec3> = mid.iter().map(off).collect();
                if !ahead {
                    points.reverse();
                }
                let end = if *ahead { to } else { from };
                let path = Path::new(points, l.speed, if end == NONE && !l.closed { 4.0 } else { f32::MAX });
                let mut link = Link::new(path, LinkKind::Lane { road: k as u32, index: i }, wide);
                link.node = end;
                lanes.push(net.links.len() as u32);
                net.links.push(link);
            }
            made.push(lanes);
        }
        // Ein Ring ohne Kreuzung läuft in sich zurück
        if from == NONE && to == NONE && l.closed {
            made.iter().flatten().for_each(|i| net.links[*i as usize].next = vec![*i]);
        }
        if let [there, back] = &made[..] {
            there.iter().for_each(|i| net.links[*i as usize].facing = back.clone());
            back.iter().for_each(|i| net.links[*i as usize].facing = there.clone());
        }
        let none = vec![];
        let back = made.get(1).unwrap_or(&none);
        let (head, tail) = (mid[0], mid[mid.len() - 1]);
        for (node, (p, d), into, out) in [(from, head, back, &made[0]), (to, (tail.0, -tail.1), &made[0], back)] {
            if node == NONE {
                continue;
            }
            // `d` zeigt von der Kreuzung weg
            let main = if passes.contains(&(node, true)) { 100.0 } else { 0.0 };
            let rank = l.priority as f32 * 1000.0 + main + l.width;
            let arms = &mut net.nodes[node as usize].arms;
            into.iter().for_each(|i| net.links[*i as usize].arm = arms.len() as u32);
            arms.push(Arm {
                road: k as u32,
                dir: d.xz().normalize_or(glam::Vec2::Y),
                stop: p + right(-d) * hand * l.width * 0.5,
                look: d,
                rank,
                phase: 0,
                into: into.clone(),
                out: out.clone(),
            });
        }
    }
}
