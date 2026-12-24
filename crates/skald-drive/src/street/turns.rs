//! Wege über eine Kreuzung und die Wende am Ende einer Straße.
use super::{
    agent::NONE,
    net::{Link, LinkKind, Net},
    path::{Path, right},
};
use glam::Vec3;

/// Bis hierhin zur Seite gilt es noch als geradeaus, Grad
const AHEAD: f32 = 35.0;
/// Über Kreuzungen und beim Wenden fährt niemand schneller, m/s
const SPEED: f32 = 14.0;
const BACK: f32 = 3.0;

fn bow(a: Vec3, c: Vec3, d: Vec3, b: Vec3, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            a * (u * u * u) + c * (3.0 * u * u * t) + d * (3.0 * u * t * t) + b * (t * t * t)
        })
        .collect()
}
/// Ein Weg vom Ende der einen Spur zum Anfang der anderen
fn turn(from: &Path, to: &Path) -> Path {
    let ((a, da), (b, db)) = (from.at(from.len), to.at(0.0));
    let far = a.distance(b);
    // So wird aus einem rechten Winkel fast ein Viertelkreis
    let k = far * if da.dot(db) > 0.8 { 0.33 } else { 0.39 };
    let points = bow(a, a + da * k, b - db * k, b, (far / 1.5).ceil().clamp(4.0, 60.0) as usize);
    Path::new(points, SPEED.min(from.most(from.len).max(3.0)).max(6.0), f32::MAX)
}
pub(super) fn cross(net: &mut Net, k: usize) {
    let hand = net.hand;
    let arms = net.nodes[k].arms.clone();
    for (a, arm) in arms.iter().enumerate() {
        // Wie weit nach rechts es zu jedem anderen Arm geht
        let ways: Vec<(usize, f32)> = arms
            .iter()
            .enumerate()
            .filter(|(b, o)| *b != a && !o.out.is_empty())
            .map(|(b, o)| {
                let come = -arm.dir;
                (b, come.perp_dot(o.dir).atan2(come.dot(o.dir)).to_degrees() * hand)
            })
            .collect();
        let n = arm.into.len();
        for (i, lane) in arm.into.iter().enumerate() {
            let mut next = vec![];
            for (b, right) in &ways {
                let out = &arms[*b].out;
                let way = if right.abs() < AHEAD {
                    0
                } else if *right > 0.0 {
                    -1
                } else {
                    1
                };
                // Außen geht es zur nahen Seite ab, innen über den Gegenverkehr, geradeaus bleibt jeder auf seiner Spur
                let (may, to) = match way {
                    0 => (true, i.min(out.len() - 1)),
                    -1 => (i + 1 == n, out.len() - 1),
                    _ => (i == 0, 0),
                };
                if may {
                    next.push((*b, out[to], way as i8));
                }
            }
            // Keine Spur ohne Weg hinaus
            if next.is_empty()
                && let Some((b, _)) = ways.iter().min_by(|x, y| x.1.abs().total_cmp(&y.1.abs()))
            {
                next.push((*b, arms[*b].out[0], 0));
            }
            for (b, out, way) in next {
                let path = turn(&net.links[*lane as usize].path, &net.links[out as usize].path);
                let kind = LinkKind::Turn { node: k as u32, from: a as u32, to: b as u32, way };
                let width = net.links[*lane as usize].width.min(net.links[out as usize].width);
                let mut link = Link::new(path, kind, width);
                link.next = vec![out];
                let id = net.links.len() as u32;
                net.links.push(link);
                net.links[*lane as usize].next.push(id);
            }
        }
    }
}
/// Wo keine Kreuzung ist und keine Spur weiterführt: in einem Bogen zurück auf die Gegenspur
pub(super) fn ends(net: &mut Net) {
    for i in 0..net.links.len() {
        let l = &net.links[i];
        if !l.lane() || !l.next.is_empty() {
            continue;
        }
        net.links[i].blind = true;
        let l = &net.links[i];
        let Some(back) = l.facing.first().copied() else { continue };
        // An einer Kreuzung mit nur einem Arm wendet man auch
        let out = &net.links[back as usize].path;
        let ((a, da), (b, _)) = (l.path.at(l.path.len), out.at(0.0));
        if a.distance(b) > 30.0 {
            continue;
        }
        let wide = right(da) * (a - b).dot(right(da)).signum();
        let points = bow(a, a + da * 11.0 + wide * 7.0, b + da * 11.0 - wide * 7.0, b, 24);
        let mut link = Link::new(Path::new(points, BACK, f32::MAX), LinkKind::Back, l.width);
        link.next = vec![back];
        let id = net.links.len() as u32;
        net.links.push(link);
        net.links[i].next = vec![id];
        net.links[i].node = NONE;
    }
}
