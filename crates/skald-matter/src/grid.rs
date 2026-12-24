//! Verbände: Ziegel, Platten, Fischgrät. Jede Stelle weiß, zu welchem Stück sie gehört und wie weit dessen Rand ist.
use glam::Vec2;
use skald_asset::make::rnd;

#[derive(Clone, Copy)]
pub struct Piece {
    /// Nummer des Stücks, wiederholt sich mit der Kachel
    pub id: (i32, i32),
    /// Stelle im Stück, 0..1
    pub at: Vec2,
    /// Meter bis zum nächsten Rand
    pub edge: f32,
}
impl Piece {
    /// Fester Zufall des Stücks
    pub fn rnd(&self, k: u32) -> f32 {
        rnd(self.id.0, self.id.1, 7000 + k)
    }
}
/// `n`: Stücke je Kachel, `shift`: Versatz jeder Reihe (0,5 = Läuferverband, dann braucht es gerade viele Reihen),
/// `size`: Kachel in Metern
pub fn bond(p: Vec2, n: [i32; 2], shift: f32, size: f32) -> Piece {
    let y = p.y * n[1] as f32;
    let row = y.floor();
    // Der Versatz der Reihe innerhalb der Kachel: Sonst trüge ein Stück jenseits des Randes eine andere Nummer
    let x = p.x * n[0] as f32 + row.rem_euclid(n[1] as f32) * shift;
    let (col, at) = (x.floor(), Vec2::new(x - x.floor(), y - row));
    let far = at.min(1.0 - at) * size / Vec2::new(n[0] as f32, n[1] as f32);
    Piece { id: ((col as i32).rem_euclid(n[0]), (row as i32).rem_euclid(n[1])), at, edge: far.min_element() }
}
/// Fischgrät aus Stäben 1 × `long`. `n`: Einheiten je Kachel, ein Vielfaches von 2·long
pub fn herringbone(p: Vec2, n: i32, long: i32, size: f32) -> Piece {
    let q = p * n as f32;
    let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
    let f = q - q.floor();
    // Auf jeder Diagonale wechseln sich liegende und stehende Stäbe ab
    let k = (x - y).rem_euclid(2 * long);
    let unit = size / n as f32;
    let (id, at) = if k < long {
        ((x - k, y), Vec2::new((k as f32 + f.x) / long as f32, f.y))
    } else {
        // y wächst nach unten durch den Stab
        let j = 2 * long - 1 - k;
        ((x, y - j), Vec2::new((j as f32 + f.y) / long as f32, f.x))
    };
    let far = at.min(1.0 - at) * Vec2::new(long as f32, 1.0) * unit;
    let wrap = |v: i32| v.rem_euclid(n);
    let stand = if k < long { 0 } else { 4096 };
    Piece { id: (wrap(id.0) + stand, wrap(id.1)), at, edge: far.min_element() }
}
/// Eine Reihe ungleich breiter Stücke, `n` je Kachel. `row` (von 0 an, je Kachel gleich) würfelt ihre Fugen. Liefert
/// Nummer, Stelle im Stück 0..1 und dessen Breite, 1 = die mittlere
pub fn uneven(x: f32, n: i32, row: i32, s: u32) -> (i32, f32, f32) {
    let cut = |i: i32| i as f32 + 0.6 * (rnd(i.rem_euclid(n), row, 7500 + s) - 0.5);
    let x = x * n as f32;
    let i = x.floor() as i32;
    let i = if x < cut(i) {
        i - 1
    } else if x >= cut(i + 1) {
        i + 1
    } else {
        i
    };
    let (a, b) = (cut(i), cut(i + 1));
    (i.rem_euclid(n), (x - a) / (b - a), b - a)
}
/// Sechsecke, `n` Spalten und passend viele Reihen. Liefert auch, wie weit die Kachel in y gedehnt ist
pub fn hexagons(p: Vec2, n: [i32; 2], size: f32) -> Piece {
    let q = p * Vec2::new(n[0] as f32, n[1] as f32);
    // Zwei versetzte Rechteckgitter, die nähere Mitte gewinnt
    let ratio = 3f32.sqrt();
    let near = |o: Vec2| {
        let c = ((q - o) * Vec2::new(1.0, 0.5)).round();
        let m = c * Vec2::new(1.0, 2.0) + o;
        (m, (q - m) * Vec2::new(1.0, ratio / 2.0))
    };
    let (a, b) = (near(Vec2::ZERO), near(Vec2::new(0.5, 1.0)));
    let (m, d) = if a.1.length_squared() < b.1.length_squared() { a } else { b };
    let e = d.abs();
    let far = 0.5 - e.x.max(e.x * 0.5 + e.y * ratio / 2.0);
    let id = ((m.x * 2.0).round() as i32, m.y.round() as i32);
    Piece { id: (id.0.rem_euclid(2 * n[0]), id.1.rem_euclid(n[1])), at: d + 0.5, edge: far * size / n[0] as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Verbogene Stellen fallen über den Rand der Kachel, und unter einem Dachziegel schaut der nächste hervor
    #[test]
    fn a_bond_goes_on_beyond_the_edge() {
        for k in 0..400 {
            let p = Vec2::new((k % 20) as f32 + 0.5, (k / 20) as f32 + 0.5) / 20.0;
            let id = |p: Vec2| bond(p, [10, 12], 0.5, 1.8).id;
            assert!(id(p) == id(p + Vec2::Y) && id(p) == id(p - Vec2::Y) && id(p) == id(p + Vec2::X), "{p}");
        }
    }
    #[test]
    fn uneven_pieces_fill_the_row() {
        for k in 0..2000 {
            let x = k as f32 / 2000.0;
            let (id, at, wide) = uneven(x, 7, 3, 1);
            assert!(
                (0..7).contains(&id) && (0.0..=1.0).contains(&at) && (0.39..1.61).contains(&wide),
                "{id} {at} {wide}"
            );
            let far = uneven(x + 1.0, 7, 3, 1);
            assert!(far.0 == id && (far.1 - at).abs() < 1e-3, "{x} does not tile");
        }
    }
    /// Jedes Stück hat dieselbe Fläche, also gibt es keine Lücken und keine halben Stäbe
    #[test]
    fn pieces_have_equal_size() {
        let n = 240;
        type F = fn(Vec2) -> Piece;
        let all: [(F, usize); 3] = [
            (|p| bond(p, [4, 6], 0.5, 1.0), 24),
            (|p| herringbone(p, 12, 3, 1.0), 48),
            (|p| hexagons(p, [6, 6], 1.0), 36),
        ];
        for (f, want) in all {
            let mut count = std::collections::HashMap::new();
            for i in 0..n * n {
                let p = Vec2::new((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) / n as f32;
                let q = f(p);
                assert!(q.edge > -1e-4, "edge {}", q.edge);
                *count.entry(q.id).or_insert(0) += 1;
            }
            assert_eq!(count.len(), want);
            let (lo, hi) = (count.values().min().unwrap(), count.values().max().unwrap());
            assert!(*hi < lo * 5 / 4, "{lo} to {hi}");
        }
    }
}
