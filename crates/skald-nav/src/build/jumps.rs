//! Sprünge von selbst finden: von Kanten hinunter, über Lücken, auf niedrige Absätze und über Brüstungen.
use super::{
    Frame,
    floor::{Cell, Floor},
    voxel::Columns,
};
use crate::{
    Body, flat,
    tile::{Jump, JumpKind, SHUT, Tile},
};
use glam::Vec3;

/// Abstand zweier Sprünge an derselben Kante, und wie viele eine Kachel höchstens hat
const APART: f32 = 1.4;
const MOST: usize = 96;

struct Probe<'a> {
    cols: &'a Columns,
    fl: &'a Floor,
    b: &'a Body,
    f: &'a Frame,
}
pub(super) fn find(t: &mut Tile, cols: &Columns, fl: &Floor, b: &Body, f: &Frame) {
    let p = Probe { cols, fl, b, f };
    let mut out: Vec<Jump> = vec![];
    for (poly, k, _) in t.edges().filter(|e| e.2 == SHUT) {
        let (a, c) = t.edge(&t.polys[poly as usize], k);
        let d = flat(c - a);
        let len = d.length();
        if len < 0.3 || out.len() >= MOST {
            continue;
        }
        let away = Vec3::new(d.z, 0.0, -d.x) / len;
        let n = (len / APART).ceil().max(1.0) as usize;
        for i in 0..n {
            let from = a.lerp(c, (i as f32 + 0.5) / n as f32) - away * f.cell * 0.5;
            for (kind, to) in p.jump(from, away).into_iter().flatten() {
                let close = |j: &Jump| j.kind == kind && j.from.distance(from) < APART * 0.8;
                if !out.iter().any(close) {
                    out.push(Jump { kind, from, to, poly });
                }
            }
        }
    }
    t.jumps = out;
}
impl Probe<'_> {
    fn column(&self, p: Vec3) -> Option<usize> {
        let (i, j) = ((p.x - self.f.x) / self.f.cell, (p.z - self.f.z) / self.f.cell);
        let w = self.f.w as f32;
        (i >= 0.0 && j >= 0.0 && i < w && j < w).then(|| j as usize * self.f.w + i as usize)
    }
    fn cells(&self, k: usize) -> &[Cell] {
        &self.fl.cells[self.fl.column(k)]
    }
    /// Höchstes Hindernis der Säule zwischen `lo` und `hi`
    fn block(&self, k: usize, lo: f32, hi: f32) -> Option<f32> {
        self.cols.at(k).iter().filter(|s| s.lo < hi && s.hi > lo).map(|s| s.hi).reduce(f32::max)
    }
    /// Von der Kante `from` nach außen: hinunter oder hinauf, und außerdem hinüber
    fn jump(&self, from: Vec3, away: Vec3) -> [Option<(JumpKind, Vec3)>; 2] {
        let (b, y) = (self.b, from.y);
        let mut down = None;
        let Some(home) = self.column(from) else { return [None; 2] };
        let roof = self.cells(home).iter().filter(|c| (c.y - y).abs() < 0.6).map(|c| c.top).fold(y, f32::max);
        let reach = b.leap.max(if b.drop > 0.0 || b.climb > 0.0 { 1.0 + 2.0 * b.radius } else { 0.0 });
        // Höchster Punkt, über den der Weg bisher führte
        let mut crest = y;
        let mut gap = false;
        for s in 1..=(reach / self.f.cell) as usize {
            let d = s as f32 * self.f.cell;
            let Some(k) = self.column(from + away * d) else { break };
            crest = crest.max(self.block(k, y + b.step, y + b.height).unwrap_or(y));
            gap |= self.block(k, y - b.step - 0.1, y).is_none();
            let lift = crest - y;
            if lift > b.climb.max(b.step) || crest + b.height * 0.8 > roof {
                break;
            }
            for c in self.cells(k).iter().filter(|c| c.area != 0) {
                let (dy, to) = (c.y - y, Vec3::new(from.x + away.x * d, c.y, from.z + away.z * d));
                if c.top < crest.max(c.y) + b.height * 0.9 {
                    continue;
                }
                let near = down.is_none() && d <= 1.0 + 2.0 * b.radius;
                if near && dy < -b.step && -dy <= b.drop && lift <= b.step {
                    down = Some((JumpKind::Drop, to));
                    continue;
                }
                if near && dy > b.step && dy <= b.climb {
                    return [Some((JumpKind::Climb, to)), None];
                }
                if near && dy.abs() <= b.step && lift > b.step && lift <= b.climb {
                    return [Some((JumpKind::Climb, to)), None];
                }
                if gap && dy.abs() <= 0.7 && d > 0.8 && d <= b.leap && lift <= b.step {
                    return [down, Some((JumpKind::Leap, to))];
                }
            }
        }
        [down, None]
    }
}
