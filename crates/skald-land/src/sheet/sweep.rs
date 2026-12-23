//! Einen Querschnitt eine Linie entlangziehen.
use super::{PLAIN, Point, Sheet};
use glam::{Vec2, Vec3};

/// Eine Stelle des Querschnitts: Meter nach rechts, Meter nach oben, Anteil der Textur
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub x: f32,
    pub y: f32,
    pub u: f32,
}
pub fn cut(x: f32, y: f32, u: f32) -> Cut {
    Cut { x, y, u }
}
/// Weiter auseinander liegen zwei Querschnitte nicht
const GAP: f32 = 1.0;

/// `section`: Züge des Querschnitts an einer Stelle, von links über oben nach rechts. An ihren Enden ist eine Kante.
/// Sie müssen überall gleich viele Punkte haben. `place`: Stelle des Querschnitts → Welt. `tile`: Meter je Textur
pub fn sweep(
    out: &mut Sheet,
    [a, b]: [f32; 2],
    tile: f32,
    section: impl Fn(f32) -> Vec<Vec<Cut>>,
    place: impl Fn(f32, Cut) -> Vec3,
) {
    let n = ((b - a) / GAP).ceil().max(1.0) as usize;
    let gap = (b - a) / n as f32;
    // Einer davor und einer danach, damit die Normalen über die Stücke hinweg passen
    let at = |i: usize| a + (i as f32 - 1.0) * gap;
    let all: Vec<Vec<Vec<Cut>>> = (0..n + 3).map(|i| section(at(i))).collect();
    if out.points.is_empty() {
        out.origin = place((a + b) * 0.5, cut(0.0, 0.0, 0.0)).round();
    }
    for k in 0..all[0].len() {
        let m = all[0][k].len();
        let p: Vec<Vec<Vec3>> =
            all.iter().enumerate().map(|(i, s)| s[k].iter().map(|c| place(at(i), *c)).collect()).collect();
        let first = out.points.len() as u32;
        for i in 1..=n + 1 {
            for j in 0..m {
                let along = p[i + 1][j] - p[i - 1][j];
                let across = p[i][(j + 1).min(m - 1)] - p[i][j.saturating_sub(1)];
                out.points.push(Point {
                    pos: p[i][j] - out.origin,
                    normal: across.cross(along).normalize_or(Vec3::Y),
                    uv: Vec2::new(all[i][k][j].u, at(i) / tile.max(0.01)),
                    ink: PLAIN,
                });
            }
        }
        let m = m as u32;
        for i in 0..n as u32 {
            for j in 0..m - 1 {
                let q = first + i * m + j;
                out.tris.extend([[q, q + 1, q + m], [q + 1, q + m + 1, q + m]]);
            }
        }
    }
}
/// Offenes Ende verschließen: ein Fächer über alle Punkte des Querschnitts
pub fn cap(out: &mut Sheet, s: f32, section: &[Vec<Cut>], end: bool, place: impl Fn(f32, Cut) -> Vec3) {
    let mut p: Vec<(Vec3, Cut)> = section.iter().flatten().map(|c| (place(s, *c), *c)).collect();
    // An jeder Kante des Querschnitts steht derselbe Punkt zweimal
    p.dedup_by(|a, b| a.0.distance_squared(b.0) < 1e-8);
    if p.len() < 3 {
        return;
    }
    let first = out.points.len() as u32;
    let turn = (p[1].0 - p[0].0).cross(p[p.len() - 1].0 - p[0].0).normalize_or(Vec3::X);
    let ahead = place(s + 0.2, p[0].1) - place(s - 0.2, p[0].1);
    let out_of = if end { ahead } else { -ahead };
    let flip = turn.dot(out_of) < 0.0;
    let normal = if flip { -turn } else { turn };
    out.points.extend(p.iter().map(|(q, c)| Point {
        pos: *q - out.origin,
        normal,
        uv: Vec2::new(c.x, c.y),
        ink: PLAIN,
    }));
    for k in 1..p.len() as u32 - 1 {
        out.tris.push(if flip { [first, first + k + 1, first + k] } else { [first, first + k, first + k + 1] });
    }
}
/// Einen Linienzug an seinen Ecken trennen: Dort ist eine Kante, dazwischen ist es rund. `u` in Metern durch `tile`
pub fn strokes(p: &[[f32; 2]], tile: f32) -> Vec<Vec<Cut>> {
    let v = |k: usize| Vec2::from(p[k]);
    let area: f32 = (0..p.len()).map(|k| v(k).perp_dot(v((k + 1) % p.len()))).sum();
    // Im Uhrzeigersinn zeigen die Flächen nach außen
    let p: Vec<Vec2> = if area > 0.0 { (0..p.len()).rev().map(v).collect() } else { (0..p.len()).map(v).collect() };
    let mut out = vec![vec![cut(p[0].x, p[0].y, 0.0)]];
    let mut run = 0.0;
    for k in 1..p.len() {
        run += p[k].distance(p[k - 1]);
        let c = cut(p[k].x, p[k].y, run / tile.max(0.01));
        out.last_mut().unwrap().push(c);
        let sharp = k + 1 < p.len() && (p[k] - p[k - 1]).angle_to(p[k + 1] - p[k]).abs() > 0.7;
        if sharp {
            out.push(vec![c]);
        }
    }
    out
}
