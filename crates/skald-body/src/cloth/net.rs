//! Der Zuschnitt: Punkte in Spalten, Fäden dazwischen. Einmal je Modell gerechnet, von allen Figuren geteilt.
use super::quad::{Quad, bundle};
use glam::Vec3;

/// Was ein Faden tut
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tie {
    /// Hält die Länge, längs und schräg
    Warp,
    /// Hält gegen Dehnen, lässt sich aber zusammenschieben: So entstehen Falten
    Weft,
    /// Über einen Punkt hinweg, gegen das Knicken
    Bend,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Thread {
    pub a: u16,
    pub b: u16,
    /// Beweglichkeit der Enden, 0 = angenäht
    pub free: [f32; 2],
    pub len: f32,
    pub tie: Tie,
}
/// Fläche zwischen vier Punkten, für Luft und Stöße: oben links, oben rechts, unten links, unten rechts
#[derive(Clone, Copy, Debug)]
pub(super) struct Patch {
    pub at: [u16; 4],
}
/// Stelle auf dem Stoff, an der er den Körper spürt: ein Punkt, die Mitte eines Fadens oder einer Fläche
#[derive(Clone, Copy, Debug)]
pub(super) struct Feel {
    pub at: [u16; 4],
    pub n: u8,
    /// Anteil einer Verschiebung für jeden losen Punkt
    pub share: f32,
    /// Welche Punkte lose sind, je ein Bit
    pub free: u8,
}

#[derive(Clone, Debug)]
pub struct Net {
    pub cols: usize,
    pub rows: usize,
    pub closed: bool,
    /// Ruhelage in den Achsen des Knochens, an dem der Stoff hängt. Spaltenweise von oben nach unten
    pub rest: Vec<Vec3>,
    pub(super) threads: Vec<Thread>,
    pub(super) quads: Vec<Quad>,
    pub(super) patches: Vec<Patch>,
    pub(super) feels: Vec<Feel>,
    /// Stofflänge von der Naht bis zu jedem Punkt
    pub(super) drop: Vec<f32>,
    /// So oft zählt eine Fläche für jeden ihrer Punkte: Am Rand hat er weniger davon, aber auch weniger Gewicht
    pub(super) edge: Vec<f32>,
}
impl Net {
    /// `rest`: spaltenweise, `cols * rows` Punkte. Die oberste Reihe ist angenäht.
    pub fn new(rest: Vec<Vec3>, cols: usize, rows: usize, closed: bool) -> Self {
        assert!(rest.len() == cols * rows && rest.len() < u16::MAX as usize, "net of {cols} x {rows} points");
        let closed = closed && cols > 2;
        let id = |c: usize, r: usize| ((c % cols) * rows + r) as u16;
        let mut n = Self {
            cols,
            rows,
            closed,
            rest,
            threads: vec![],
            quads: vec![],
            patches: vec![],
            feels: vec![],
            drop: vec![],
            edge: vec![],
        };
        let wide = if closed { cols } else { cols - 1 };
        for c in 0..cols {
            let mut d = 0.0;
            for r in 0..rows {
                if r > 0 {
                    d += n.gap(id(c, r - 1), id(c, r));
                }
                n.drop.push(d);
            }
        }
        for i in 0..cols * rows {
            let (c, r) = (i / rows, i % rows);
            let side = if closed || (c > 0 && c + 1 < cols) { 1.0 } else { 2.0 };
            n.edge.push(if r + 1 == rows { side * 2.0 } else { side });
        }
        // Erst längs von oben nach unten: So kommt der Zug der Naht in einer Runde bis zum Saum
        for r in 1..rows {
            (0..cols).for_each(|c| n.tie(id(c, r - 1), id(c, r), Tie::Warp));
        }
        for r in 1..rows {
            (0..wide).for_each(|c| n.tie(id(c, r), id(c + 1, r), Tie::Weft));
        }
        for r in 1..rows {
            for c in 0..wide {
                n.tie(id(c, r - 1), id(c + 1, r), Tie::Weft);
                n.tie(id(c + 1, r - 1), id(c, r), Tie::Weft);
                n.patches.push(Patch { at: [id(c, r - 1), id(c + 1, r - 1), id(c, r), id(c + 1, r)] });
            }
        }
        for c in 0..cols {
            (2..rows).for_each(|r| n.tie(id(c, r - 2), id(c, r), Tie::Bend));
        }
        for r in 1..rows {
            let ends = if closed && cols > 4 { cols } else { cols.saturating_sub(2) };
            (0..ends).for_each(|c| n.tie(id(c, r), id(c + 2, r), Tie::Bend));
        }
        for r in 1..rows {
            for c in 0..cols {
                let (a, b) = (id(c, r), id(c, r - 1));
                n.feel([a; 4], 1);
                n.feel([a, b, a, b], 2);
            }
            (0..wide).for_each(|c| {
                let (a, b) = (id(c, r), id(c + 1, r));
                n.feel([a, b, a, b], 2);
            });
        }
        let quads: Vec<_> = n.patches.iter().map(|p| p.at).collect();
        quads.into_iter().for_each(|at| n.feel(at, 4));
        n.quads = bundle(&n.threads);
        n
    }
    fn gap(&self, a: u16, b: u16) -> f32 {
        self.rest[a as usize].distance(self.rest[b as usize])
    }
    fn tie(&mut self, a: u16, b: u16, tie: Tie) {
        let len = self.gap(a, b);
        let free = [a, b].map(|i| !self.sewn(i) as u8 as f32);
        if free != [0.0; 2] {
            self.threads.push(Thread { a, b, free, len, tie });
        }
    }
    fn feel(&mut self, at: [u16; 4], n: u8) {
        let free = (0..n).filter(|k| !self.sewn(at[*k as usize])).fold(0u8, |m, k| m | 1 << k);
        let share = (f32::from(n) / (free.count_ones() as f32).max(1.0)).min(2.0);
        self.feels.push(Feel { at, n, share, free });
    }
    /// Angenäht?
    fn sewn(&self, i: u16) -> bool {
        (i as usize).is_multiple_of(self.rows)
    }
}
