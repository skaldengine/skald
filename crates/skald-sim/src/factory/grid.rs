//! Das Raster, auf dem alles steht, und wer auf welchem Feld steht.
use crate::Ground;
use glam::Vec2;

/// Schritte nach vorn, links, hinten, rechts, von oben gesehen und −z oben
const DIRS: [(i32, i32); 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];

/// Vierteldrehung, die dieser Richtung in Grad am nächsten kommt
pub fn turn_of(yaw: f32) -> u32 {
    (yaw / 90.0).round().rem_euclid(4.0) as u32 & 3
}
pub fn yaw_of(turn: u32) -> f32 {
    turn as f32 * 90.0
}
/// Einheitsvektor in diese Richtung
pub fn ahead(dir: u32) -> Vec2 {
    let (x, z) = DIRS[dir as usize & 3];
    Vec2::new(x as f32, z as f32)
}
/// Felder nach x und z
pub fn wide(size: [u32; 2], turn: u32) -> [u32; 2] {
    if turn & 1 == 0 { size } else { [size[1], size[0]] }
}
#[derive(Clone, Debug)]
pub struct Grid {
    pub g: Ground,
    /// Tabelle und Zeile, 0 = frei
    spot: Vec<u32>,
}
/// Bits für die Zeile, siehe [`crate::table::MOST`]
const ROW: u32 = 24;

impl Grid {
    pub fn new(area: [f32; 4], cell: f32) -> Self {
        let g = Ground::new(area, cell);
        Self { spot: vec![0; g.cells()], g }
    }
    pub fn clear(&mut self) {
        self.spot.fill(0);
    }
    /// Nachbar in dieser Richtung, `None` = dort ist die Welt zu Ende
    #[inline]
    pub fn step(&self, cell: usize, dir: u32) -> Option<usize> {
        self.far(cell, dir, 1)
    }
    pub fn far(&self, cell: usize, dir: u32, n: u32) -> Option<usize> {
        let (dx, dz) = DIRS[dir as usize & 3];
        let (x, z) = ((cell % self.g.w) as i32 + dx * n as i32, (cell / self.g.w) as i32 + dz * n as i32);
        let ok = x >= 0 && z >= 0 && x < self.g.w as i32 && z < self.g.h as i32;
        ok.then(|| z as usize * self.g.w + x as usize)
    }
    /// Richtung von einem Feld zu seinem Nachbarn
    pub fn toward(&self, from: usize, to: usize) -> Option<u32> {
        (0..4).find(|d| self.step(from, *d) == Some(to))
    }
    /// Tabelle und Zeile dessen, was hier steht
    #[inline]
    pub fn at(&self, cell: usize) -> Option<(usize, usize)> {
        let v = *self.spot.get(cell)?;
        (v != 0).then(|| ((v >> ROW) as usize, (v & ((1 << ROW) - 1)) as usize - 1))
    }
    pub fn set(&mut self, cell: usize, to: Option<(usize, usize)>) {
        if let Some(s) = self.spot.get_mut(cell) {
            *s = to.map_or(0, |(t, r)| (t as u32) << ROW | (r as u32 + 1));
        }
    }
    /// Alle Felder unter einem Teil, dessen kleinstes `cell` ist
    pub fn foot(&self, cell: usize, size: [u32; 2], turn: u32) -> impl Iterator<Item = usize> + use<> {
        let ([w, h], row) = (wide(size, turn), self.g.w);
        (0..h as usize).flat_map(move |z| (0..w as usize).map(move |x| cell + z * row + x))
    }
    /// Kleinstes Feld eines Teils, dessen Mitte hier liegen soll. `None`: Es ragt über den Rand
    pub fn corner(&self, at: Vec2, size: [u32; 2], turn: u32) -> Option<usize> {
        let [w, h] = wide(size, turn);
        let p = (at - self.g.from) / self.g.cell - (Vec2::new(w as f32, h as f32) - 1.0) * 0.5;
        if !p.is_finite() {
            return None;
        }
        // Ein Hauch nach innen: Eine Mitte genau auf der Kante gehört immer zum selben Feld
        let (x, z) = ((p.x + 1e-3).floor(), (p.y + 1e-3).floor());
        let ok = x >= 0.0 && z >= 0.0 && x + w as f32 <= self.g.w as f32 && z + h as f32 <= self.g.h as f32;
        ok.then(|| z as usize * self.g.w + x as usize)
    }
    pub fn mid(&self, cell: usize, size: [u32; 2], turn: u32) -> Vec2 {
        let [w, h] = wide(size, turn);
        self.g.mid(cell) + (Vec2::new(w as f32, h as f32) - 1.0) * 0.5 * self.g.cell
    }
    /// Felder ringsum, ohne die Ecken, jedes mit der Richtung nach außen
    pub fn rim(&self, cell: usize, size: [u32; 2], turn: u32) -> Vec<(usize, u32)> {
        let [w, h] = wide(size, turn);
        let mut out = vec![];
        for dir in 0..4 {
            let n = if dir & 1 == 0 { w } else { h };
            for k in 0..n {
                let from = match dir {
                    0 => self.far(cell, 3, k),
                    1 => self.far(cell, 2, k),
                    2 => self.far(cell, 2, h - 1).and_then(|c| self.far(c, 3, k)),
                    _ => self.far(cell, 3, w - 1).and_then(|c| self.far(c, 2, k)),
                };
                out.extend(from.and_then(|c| self.step(c, dir)).map(|c| (c, dir)));
            }
        }
        out
    }
    /// Das Feld vor der Mitte der Vorderseite
    pub fn front(&self, cell: usize, size: [u32; 2], turn: u32) -> Option<usize> {
        let all: Vec<usize> = self.rim(cell, size, turn).into_iter().filter(|r| r.1 == turn & 3).map(|r| r.0).collect();
        all.get(all.len() / 2).copied()
    }
    /// Abstand in Feldern, die längere Seite zählt
    pub fn apart(&self, a: usize, b: usize) -> u32 {
        let at = |c: usize| ((c % self.g.w) as i32, (c / self.g.w) as i32);
        let ((ax, az), (bx, bz)) = (at(a), at(b));
        (ax - bx).abs().max((az - bz).abs()) as u32
    }
    /// Felder einer Linie durch diese Punkte, nur gerade und über Eck, jedes mit der Richtung, in die es weitergeht
    pub fn run(&self, points: &[Vec2]) -> Vec<(usize, u32)> {
        let mut cells: Vec<usize> = vec![];
        for p in points {
            let p = p.clamp(self.g.from, self.g.to() - self.g.cell * 0.5);
            let to = self.g.at(p.x, p.y);
            let Some(mut at) = cells.last().copied() else {
                cells.push(to);
                continue;
            };
            let gap = |at: usize| {
                let dx = (to % self.g.w) as i32 - (at % self.g.w) as i32;
                (dx, (to / self.g.w) as i32 - (at / self.g.w) as i32)
            };
            let (dx, dz) = gap(at);
            // Zuerst die lange Strecke, dann um die Ecke
            let legs = if dx.abs() >= dz.abs() { [(dx, 3, 1), (dz, 2, 0)] } else { [(dz, 2, 0), (dx, 3, 1)] };
            for (n, more, less) in legs {
                for _ in 0..n.abs() {
                    let Some(next) = self.step(at, if n > 0 { more } else { less }) else { break };
                    at = next;
                    cells.push(at);
                }
            }
        }
        let dir = |w: &[usize]| (w[0], self.toward(w[0], w[1]).unwrap_or(0));
        let mut out: Vec<(usize, u32)> = cells.windows(2).map(dir).collect();
        if let Some(last) = cells.last() {
            let d = out.last().map_or(0, |l| l.1);
            out.push((*last, d));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Grid {
        Grid::new([-10.0, -10.0, 10.0, 10.0], 1.0)
    }
    #[test]
    fn a_part_covers_its_cells_and_knows_its_rim() {
        let g = grid();
        let c = g.corner(Vec2::new(0.0, 0.5), [2, 3], 0).unwrap();
        assert_eq!(g.g.mid(c), Vec2::new(-0.5, -0.5));
        assert_eq!(g.mid(c, [2, 3], 0), Vec2::new(0.0, 0.5));
        assert_eq!((g.foot(c, [2, 3], 0).count(), g.rim(c, [2, 3], 0).len()), (6, 10));
        // Quer liegt es anders herum
        let q = g.corner(Vec2::new(0.5, 0.0), [2, 3], 1).unwrap();
        assert_eq!(g.mid(q, [2, 3], 1), Vec2::new(0.5, 0.0));
        let front = g.front(q, [2, 3], 1).unwrap();
        assert!(g.g.mid(front).x < -1.0, "{}", g.g.mid(front));
        assert!(g.corner(Vec2::new(-9.8, 0.0), [3, 3], 0).is_none());
        assert_eq!(g.corner(Vec2::new(-9.8, 0.0), [1, 1], 0), Some(g.g.at(-9.8, 0.0)));
    }
    #[test]
    fn a_line_turns_at_its_corner() {
        let g = grid();
        let r = g.run(&[Vec2::new(0.5, 0.5), Vec2::new(3.5, 1.5)]);
        assert_eq!(r.iter().map(|r| r.1).collect::<Vec<_>>(), [3, 3, 3, 2, 2]);
        assert_eq!(g.g.mid(r[3].0), Vec2::new(3.5, 0.5));
        assert_eq!((turn_of(90.0), turn_of(-90.0), turn_of(359.0), turn_of(44.0)), (1, 3, 0, 0));
        let mut g = g;
        g.set(7, Some((3, 0)));
        assert_eq!((g.at(7), g.at(8), g.at(1 << 30)), (Some((3, 0)), None, None));
    }
}
