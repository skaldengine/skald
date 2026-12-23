//! Seen: eine Senke bis zu ihrem niedrigsten Rand füllen, oder eine graben.
use crate::{
    desc::LayerDesc,
    field::{Field, flood},
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub struct Lake {
    pub name: String,
    pub level: f32,
    pub deepest: f32,
    /// Quadratmeter
    pub area: f32,
    pub lo: Vec2,
    pub hi: Vec2,
    /// Nummer der Ebene in der Datei
    pub layer: usize,
}

/// `mark` bekommt an allen Punkten des Sees seine Nummer
pub(crate) fn fill(f: &mut Field, d: &LayerDesc, layer: usize, mark: &mut [u8], id: u8) -> Result<Lake> {
    let at = Vec2::from(d.at.context("at")?);
    ensure!(f.covers(at), "'at' lies outside the land");
    let n = f.n;
    if let Some(depth) = d.depth {
        dig(f, at, d.radius.unwrap_or(60.0).max(f.step * 2.0), depth, d.level);
    }
    // Der tiefste Punkt in der Nähe: Niemand trifft ihn genau
    let near = (f.step * 6.0).max(25.0);
    let low = (0..n * n)
        .filter(|i| f.place(i % n, i / n).distance_squared(at) < near * near)
        .min_by(|a, b| f.v[*a].total_cmp(&f.v[*b]))
        .context("no point of the ground is near 'at'")?;
    let spill = flood(f, |_| false).full[low];
    let level = d.level.unwrap_or(spill - 0.05);
    ensure!(
        level > f.v[low] + 0.2,
        "there is no hollow at {} {}: the ground is {:.1} m high and water runs off at {spill:.1} m. Dig one with depth \
         = 6 and radius = 80, or move it with 'at'",
        at.x,
        at.y,
        f.v[low]
    );
    ensure!(level <= spill + 0.3, "level = {level} is too high, the lake runs out at {spill:.1} m");
    let mut lake = Lake { name: d.name.clone(), level, deepest: 0.0, area: 0.0, lo: at, hi: at, layer };
    let mut todo = VecDeque::from([low]);
    mark[low] = id;
    while let Some(i) = todo.pop_front() {
        let (x, y) = (i % n, i / n);
        let p = f.place(x, y);
        (lake.lo, lake.hi) = (lake.lo.min(p), lake.hi.max(p));
        lake.deepest = lake.deepest.max(level - f.v[i]);
        lake.area += f.step * f.step;
        ensure!(x > 0 && y > 0 && x + 1 < n && y + 1 < n, "the lake reaches the edge of the land. Lower its 'level'");
        for k in [i - 1, i + 1, i - n, i + n] {
            if mark[k] != id && f.v[k] < level {
                mark[k] = id;
                todo.push_back(k);
            }
        }
    }
    Ok(lake)
}
/// Eine Schüssel mit unregelmäßigem Rand, der nirgends tiefer liegt als das Wasser
fn dig(f: &mut Field, at: Vec2, radius: f32, depth: f32, level: Option<f32>) {
    let rim = (0..24).map(|k| f.linear(at + Vec2::from_angle(k as f32 * 0.2618) * radius)).fold(f32::MAX, f32::min);
    let level = level.unwrap_or(rim - 0.5);
    let seed = (at.x * 7.0 + at.y * 13.0) as i32 as u32;
    f.fill(|p, h| {
        let bend = 1.0 + crate::noise::fbm(p / (radius * 0.9), seed, 3, 0.5, 0.0) * 0.45;
        let out = p.distance(at) - radius * bend;
        let t = 1.0 + out / (radius * bend);
        // Am Hang steigt das Ufer erst flach an und wird nach oben steiler, bis es ihn trifft
        let far = out.max(0.0);
        let bank = level + 0.7 + far * 0.16 + far * far * 0.4 / radius;
        if t < 1.0 {
            // Flaches Ufer, dann tiefer
            let s = 1.0 - t;
            let bowl = level + 0.6 - (depth + 0.6) * (s * s * (3.0 - 2.0 * s) * 1.1).min(1.0);
            // Auch bergab reicht das Ufer von innen bis an den Damm
            return h.max(bowl - s * depth * 6.0).min(bowl);
        }
        // Damm, wo der Boden draußen tiefer wäre
        let dam = level + 0.7 - (out - radius * 0.12).max(0.0) * 0.45;
        h.max(dam).min(bank.max(dam))
    });
}
