//! Eine Karte als Zeichen: lesen, ändern, wachsen lassen, zurückschreiben. x zählt von links, y von unten, wie in der
//! Welt.
use skald_core::scene::flat2d::tiles::{Grid as Net, GridKind};
use std::collections::HashSet;

/// Nichts
pub const EMPTY: char = '.';
/// Größer wird keine Karte durch Malen
const EDGE: i32 = 2048;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Grid {
    /// Oberste Reihe zuerst
    rows: Vec<Vec<char>>,
}
impl Grid {
    /// Leere Zeilen am Anfang und Ende zählen nicht, wie beim Laden
    pub fn read(t: &str) -> Self {
        let mut rows: Vec<Vec<char>> = t.lines().map(|l| l.trim_end().chars().collect()).collect();
        while rows.last().is_some_and(|r| r.is_empty()) {
            rows.pop();
        }
        let first = rows.iter().take_while(|r| r.is_empty()).count();
        rows.drain(..first);
        Self { rows }
    }
    pub fn text(&self) -> String {
        let line = |r: &Vec<char>| if r.is_empty() { EMPTY.to_string() } else { r.iter().collect() };
        self.rows.iter().map(|r| line(r) + "\n").collect()
    }
    /// Spalten und Reihen
    pub fn size(&self) -> [i32; 2] {
        [self.rows.iter().map(Vec::len).max().unwrap_or(0) as i32, self.rows.len() as i32]
    }
    pub fn has(&self, x: i32, y: i32) -> bool {
        let [w, h] = self.size();
        x >= 0 && y >= 0 && x < w && y < h
    }
    pub fn at(&self, x: i32, y: i32) -> char {
        let r = usize::try_from(self.rows.len() as i32 - 1 - y).ok().and_then(|r| self.rows.get(r));
        let c = r.and_then(|r| r.get(usize::try_from(x).ok()?)).copied().unwrap_or(EMPTY);
        if c == ' ' { EMPTY } else { c }
    }
    /// Setzt ein Zeichen, notfalls wächst die Karte. Rückgabe: So weit rückten ihre Zeichen dabei nach rechts und oben
    pub fn put(&mut self, mut x: i32, mut y: i32, c: char) -> (i32, i32) {
        let [w, h] = self.size();
        // Radieren macht nichts größer
        if self.at(x, y) == c || w.max(x + 1) - x.min(0) > EDGE || h.max(y + 1) - y.min(0) > EDGE {
            return (0, 0);
        }
        let by = ((-x).max(0), (-y).max(0));
        for r in &mut self.rows {
            drop(r.splice(..0, std::iter::repeat_n(EMPTY, by.0 as usize)));
        }
        (x, y) = (x + by.0, y + by.1);
        self.rows.extend(std::iter::repeat_n(vec![], by.1 as usize));
        while self.rows.len() as i32 <= y {
            self.rows.insert(0, vec![]);
        }
        let nr = self.rows.len() - 1 - y as usize;
        let row = &mut self.rows[nr];
        if row.len() <= x as usize {
            row.resize(x as usize + 1, EMPTY);
        }
        row[x as usize] = c;
        by
    }
    /// Dasselbe auf einem Raster. Versetzte Reihen zählen von oben, versetzte Spalten von links: Dort kommen immer zwei
    /// dazu, sonst rückten alle um eine halbe Zelle
    pub fn put_on(&mut self, kind: GridKind, x: i32, y: i32, c: char) -> (i32, i32) {
        let was = self.size()[1];
        let mut by = self.put(x, y, c);
        match kind {
            GridKind::Hex | GridKind::Stagger if (self.size()[1] - was - by.1) % 2 != 0 => self.rows.insert(0, vec![]),
            GridKind::HexFlat if by.0 % 2 != 0 => {
                self.rows.iter_mut().for_each(|r| r.insert(0, EMPTY));
                by.0 += 1;
            }
            _ => {}
        }
        by
    }
    /// Alle zusammenhängenden Stellen mit demselben Zeichen, innerhalb der Karte
    pub fn flood(&self, net: &Net, x: i32, y: i32) -> Vec<(i32, i32)> {
        if !self.has(x, y) {
            return vec![];
        }
        let (what, h) = (self.at(x, y), self.size()[1]);
        let (mut open, mut seen) = (vec![(x, y)], HashSet::from([(x, y)]));
        let mut out = vec![];
        while let Some((x, y)) = open.pop() {
            out.push((x, y));
            // Von acht Nachbarn liegen vier nur an einer Ecke
            let (near, count) = net.around(x, y, h);
            for q in near.into_iter().take(count).step_by(if count == 8 { 2 } else { 1 }) {
                if self.has(q.0, q.1) && self.at(q.0, q.1) == what && seen.insert(q) {
                    open.push(q);
                }
            }
        }
        out
    }
}
/// Alle Stellen von hier nach dort, damit schnelles Ziehen keine Lücken lässt
pub fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dx.abs().max(dy.abs()).max(1);
    let at = |i: i32, d: i32| (i as f32 * d as f32 / n as f32).round() as i32;
    (0..=n).map(|i| (a.0 + at(i, dx), a.1 + at(i, dy))).collect()
}
/// Rechteck zwischen zwei Ecken
pub fn area(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_map_is_read_and_written() {
        let g = Grid::read("\n##..\n#\n\n");
        assert_eq!((g.size(), g.at(0, 0), g.at(1, 1), g.at(3, 0)), ([4, 2], '#', '#', EMPTY));
        assert_eq!(g.text(), "##..\n#\n");
    }
    #[test]
    fn it_grows_to_every_side() {
        let mut g = Grid::read("#");
        assert_eq!(g.put(2, 1, 'o'), (0, 0));
        assert_eq!(g.text(), "..o\n#\n");
        assert_eq!(g.put(-1, -2, 'x'), (1, 2));
        assert_eq!(g.text(), "...o\n.#\n.\nx\n");
        assert_eq!((g.put(-3, 0, EMPTY), g.size()), ((0, 0), [4, 4]));
        let mut n = Grid::default();
        n.put(0, 0, '#');
        assert_eq!(n.text(), "#\n");
    }
    #[test]
    fn filling_stops_at_other_signs() {
        let g = Grid::read("..#.\n..#.\n####");
        let n = |x, y| g.flood(&Net::default(), x, y).len();
        assert_eq!((n(0, 1), n(3, 2), n(2, 1), n(9, 9)), (4, 2, 6, 0));
    }
    #[test]
    fn a_fast_line_has_no_gaps() {
        assert_eq!(line((0, 0), (3, 1)), [(0, 0), (1, 0), (2, 1), (3, 1)]);
        assert_eq!((line((2, 2), (2, 2)).len(), area((1, 1), (0, 2)).len()), (2, 4));
    }
}
