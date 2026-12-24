//! Womit gemalt wird: ein Zeichen oder ein Stück der Karte, das sich wiederholt.
use super::grid::{EMPTY, Grid};

/// Stelle in einer Karte: Spalte, Reihe von unten
pub type Spot = (i32, i32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ink {
    /// Spalten und Reihen
    pub size: [i32; 2],
    /// Unterste Reihe zuerst
    signs: Vec<char>,
}
impl Ink {
    pub fn one(c: char) -> Self {
        Self { size: [1, 1], signs: vec![c] }
    }
    /// Was zwischen zwei Ecken der Karte liegt
    pub fn read(g: &Grid, a: Spot, b: Spot) -> Self {
        let (lo, hi) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
        let signs = (lo.1..=hi.1).flat_map(|y| (lo.0..=hi.0).map(move |x| g.at(x, y))).collect();
        Self { size: [hi.0 - lo.0 + 1, hi.1 - lo.1 + 1], signs }
    }
    pub fn is_one(&self) -> bool {
        self.size == [1, 1]
    }
    pub fn first(&self) -> char {
        self.signs[0]
    }
    pub fn signs(&self) -> impl Iterator<Item = char> + '_ {
        self.signs.iter().copied()
    }
    /// Zeichen an einer Stelle. Bei `base` liegt die linke untere Ecke, von dort geht es nach allen Seiten weiter
    fn at(&self, base: Spot, c: Spot) -> char {
        let [w, h] = self.size;
        self.signs[((c.1 - base.1).rem_euclid(h) * w + (c.0 - base.0).rem_euclid(w)) as usize]
    }
    /// Was an diese Stellen kommt. Lücken in einem Stück lassen stehen, was da ist
    pub fn spread(&self, base: Spot, all: &[Spot]) -> Vec<(Spot, char)> {
        let all = all.iter().map(|c| (*c, self.at(base, *c)));
        all.filter(|(_, s)| self.is_one() || *s != EMPTY).collect()
    }
}
/// Wie viel die Maus auf einmal trifft
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tip {
    /// Spalten und Reihen
    pub size: [i32; 2],
    /// Ein Stück der Karte behält seine Ecken, ein Pinsel ist auf Sechsecken rund
    pub piece: bool,
}
/// Linke untere Ecke eines Stücks, dessen Mitte hier liegt
pub fn low(c: Spot, [w, h]: [i32; 2]) -> Spot {
    (c.0 - (w - 1) / 2, c.1 - (h - 1) / 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_piece_repeats_from_where_it_was_put_down() {
        let g = Grid::read("a.\nbc");
        let ink = Ink::read(&g, (1, 1), (0, 0));
        assert_eq!((ink.size, ink.at((5, 5), (5, 5)), ink.at((5, 5), (4, 6))), ([2, 2], 'b', EMPTY));
        // Die Lücke malt nicht
        assert_eq!(ink.spread((0, 0), &[(0, 1), (1, 1), (3, 0)]), [((0, 1), 'a'), ((3, 0), 'c')]);
        assert_eq!(Ink::one(EMPTY).spread((0, 0), &[(7, 7)]), [((7, 7), EMPTY)]);
    }
    #[test]
    fn the_mouse_holds_the_middle() {
        assert_eq!((low((4, 4), [1, 1]), low((4, 4), [3, 2]), low((4, 4), [4, 5])), ((4, 4), (3, 4), (3, 2)));
    }
}
