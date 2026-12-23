//! Raster einer Karte: Quadrate, Rauten oder Sechsecke. Wo eine Zelle liegt, wer neben ihr liegt und welche Form sie
//! hat. Reihen zählen von unten, Orte in Metern ab der linken unteren Ecke der ganzen Karte.
use glam::Vec2;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GridKind {
    #[default]
    Square,
    /// Rauten: Spalten laufen nach rechts unten, Reihen nach links unten
    Iso,
    /// Rauten, jede zweite Reihe um eine halbe Zelle versetzt: Die Karte bleibt ein Rechteck
    Stagger,
    /// Sechsecke mit der Spitze nach oben, jede zweite Reihe versetzt
    Hex,
    /// Sechsecke mit einer Seite nach oben, jede zweite Spalte versetzt
    HexFlat,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub kind: GridKind,
    /// Breite und Höhe einer Zelle
    pub cell: Vec2,
    /// Sechseck: Länge der senkrechten oder waagerechten Seite
    pub side: f32,
    /// Versetzt ist die zweite Reihe von oben oder Spalte von links und jede zweite danach, sonst die erste
    pub second: bool,
}
impl Default for Grid {
    fn default() -> Self {
        Self { kind: GridKind::Square, cell: Vec2::ONE, side: 0.0, second: true }
    }
}
/// Nachbarn einer Zelle, so viele wie die Zahl sagt
pub type Around = ([(i32, i32); 8], usize);

impl GridKind {
    pub fn is_hex(self) -> bool {
        matches!(self, Self::Hex | Self::HexFlat)
    }
    /// Maske, bei der alle Nachbarn dazugehören
    pub fn full(self) -> u8 {
        if self.is_hex() { 63 } else { 255 }
    }
}
impl Grid {
    pub fn is_square(&self) -> bool {
        self.kind == GridKind::Square
    }
    /// In einem anderen Maß, etwa Meter statt Punkte
    pub fn scaled(self, k: f32) -> Self {
        Self { cell: self.cell * k, side: self.side * k, ..self }
    }
    /// So viel fehlt an jeder Ecke des Rechtecks um die Zelle
    pub fn cut(&self) -> Vec2 {
        match self.kind {
            GridKind::Square => Vec2::ZERO,
            GridKind::Iso | GridKind::Stagger => self.cell * 0.5,
            GridKind::Hex => Vec2::new(self.cell.x, self.cell.y - self.side) * 0.5,
            GridKind::HexFlat => Vec2::new(self.cell.x - self.side, self.cell.y) * 0.5,
        }
    }
    /// So weit rückt eine Karte, wenn links und unten je eine Zelle dazukommt
    pub fn stride(&self) -> Vec2 {
        match self.kind {
            GridKind::Square | GridKind::Iso => self.cell,
            GridKind::Hex | GridKind::Stagger => Vec2::new(self.cell.x, self.cell.y - self.cut().y),
            GridKind::HexFlat => Vec2::new(self.cell.x - self.cut().x, self.cell.y),
        }
    }
    /// Ist diese Zelle nach rechts oder nach unten versetzt? `h`: Reihen der Karte
    fn shifted(&self, x: i32, y: i32, h: i32) -> bool {
        let n = if self.kind == GridKind::HexFlat { x } else { h - 1 - y };
        (n.rem_euclid(2) == 1) == self.second
    }
    /// Mitte einer Zelle in einer Karte mit `w` Spalten und `h` Reihen
    pub fn middle(&self, x: i32, y: i32, [w, h]: [i32; 2]) -> Vec2 {
        let (fx, fy, step) = (x as f32, y as f32, self.stride());
        let late = || if self.shifted(x, y, h) { 0.5 } else { 0.0 };
        match self.kind {
            GridKind::Square => (Vec2::new(fx, fy) + 0.5) * self.cell,
            GridKind::Iso => Vec2::new((x + y + 1) as f32, (w - x + y) as f32) * self.cell * 0.5,
            GridKind::Hex | GridKind::Stagger => {
                Vec2::new((fx + 0.5 + late()) * self.cell.x, self.cell.y * 0.5 + fy * step.y)
            }
            GridKind::HexFlat => Vec2::new(self.cell.x * 0.5 + fx * step.x, (fy + 1.0 - late()) * self.cell.y),
        }
    }
    /// Breite und Höhe der ganzen Karte
    pub fn extent(&self, [w, h]: [i32; 2]) -> Vec2 {
        let (fw, fh, step) = (w as f32, h as f32, self.stride());
        match self.kind {
            GridKind::Square => Vec2::new(fw, fh) * self.cell,
            GridKind::Iso => self.cell * 0.5 * (fw + fh),
            GridKind::Hex | GridKind::Stagger => Vec2::new((fw + 0.5) * self.cell.x, self.cell.y + (fh - 1.0) * step.y),
            GridKind::HexFlat => Vec2::new(self.cell.x + (fw - 1.0) * step.x, (fh + 0.5) * self.cell.y),
        }
    }
    /// Zelle an einer Stelle, auch außerhalb der Karte
    pub fn find(&self, p: Vec2, size: [i32; 2]) -> (i32, i32) {
        let (q, half) = (p / self.cell, self.cell * 0.5);
        let guess = match self.kind {
            GridKind::Square => {
                let q = q.floor();
                return (q.x as i32, q.y as i32);
            }
            GridKind::Iso => {
                let w = size[0] as f32 * 0.5;
                return ((q.x - q.y + w).floor() as i32, (q.x + q.y - w).floor() as i32);
            }
            GridKind::Hex | GridKind::Stagger => {
                let y = ((p.y - half.y) / self.stride().y).round() as i32;
                (q.x.floor() as i32, y)
            }
            GridKind::HexFlat => (((p.x - half.x) / self.stride().x).round() as i32, q.y.floor() as i32),
        };
        // Von den Zellen ringsum die, in der sie am weitesten innen liegt
        let near = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (guess.0 + x, guess.1 + y)));
        let deep = |c: &(i32, i32)| self.gauge(p - self.middle(c.0, c.1, size));
        near.min_by(|a, b| deep(a).total_cmp(&deep(b))).unwrap_or(guess)
    }
    /// Wie weit draußen eine Stelle liegt: 0 = Mitte, 1 = am Rand
    fn gauge(&self, q: Vec2) -> f32 {
        let (q, half, c) = (q.abs(), self.cell * 0.5, self.cut());
        let slant = q.x * c.y + q.y * c.x;
        let edge = half.x * c.y + (half.y - c.y) * c.x;
        (q / half).max_element().max(if edge > 0.0 { slant / edge } else { 0.0 })
    }
    /// Nachbarn im Uhrzeigersinn. Acht bei Quadraten und Rauten: Seite, Ecke, Seite, …, beginnend mit der Reihe
    /// darüber. Sechs bei Sechsecken: beginnend oben, bei einer Spitze oben rechts davon
    pub fn around(&self, x: i32, y: i32, h: i32) -> Around {
        let s = self.shifted(x, y, h) as i32;
        let mut n = [(0, 0); 8];
        let count = match self.kind {
            GridKind::Square | GridKind::Iso => {
                n = super::auto::AROUND;
                8
            }
            GridKind::Stagger => {
                n = [(s, 1), (1, 0), (s, -1), (0, -2), (s - 1, -1), (-1, 0), (s - 1, 1), (0, 2)];
                8
            }
            GridKind::Hex => {
                n[..6].copy_from_slice(&[(s, 1), (1, 0), (s, -1), (s - 1, -1), (-1, 0), (s - 1, 1)]);
                6
            }
            GridKind::HexFlat => {
                n[..6].copy_from_slice(&[(0, 1), (1, 1 - s), (1, -s), (0, -1), (-1, -s), (-1, 1 - s)]);
                6
            }
        };
        (n.map(|(dx, dy)| (x + dx, y + dy)), count)
    }
    /// Ecken einer Zelle um ihre Mitte, gegen den Uhrzeiger
    pub fn outline(&self) -> Vec<Vec2> {
        corners(self.cell * 0.5, self.cut())
    }
}
/// Ecken eines Rechtecks mit abgeschnittenen Ecken, gegen den Uhrzeiger. Was zusammenfällt, steht nur einmal da
pub fn corners(half: Vec2, cut: Vec2) -> Vec<Vec2> {
    let (a, b) = (half - cut, half);
    let all = [(b.x, -a.y), (b.x, a.y), (a.x, b.y), (-a.x, b.y), (-b.x, a.y), (-b.x, -a.y), (-a.x, -b.y), (a.x, -b.y)];
    let mut out: Vec<Vec2> = all.map(|(x, y)| Vec2::new(x, y)).to_vec();
    out.dedup_by(|a, b| a.distance(*b) < 1e-5);
    if out.len() > 1 && out[0].distance(out[out.len() - 1]) < 1e-5 {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZE: [i32; 2] = [5, 6];
    fn all() -> Vec<Grid> {
        let g = |kind, x, y, side| Grid { kind, cell: Vec2::new(x, y), side, second: true };
        let mut v = vec![
            g(GridKind::Square, 1.0, 0.5, 0.0),
            g(GridKind::Iso, 2.0, 1.0, 0.0),
            g(GridKind::Stagger, 2.0, 1.0, 0.0),
            g(GridKind::Hex, 1.0, 1.2, 0.6),
            g(GridKind::HexFlat, 1.2, 1.0, 0.6),
        ];
        v.extend(v.clone().into_iter().map(|g| Grid { second: false, ..g }));
        v
    }
    #[test]
    fn every_cell_is_found_at_its_middle_and_near_its_corners() {
        for g in all() {
            for y in 0..SIZE[1] {
                for x in 0..SIZE[0] {
                    let m = g.middle(x, y, SIZE);
                    assert_eq!(g.find(m, SIZE), (x, y), "{g:?}");
                    for c in g.outline() {
                        assert_eq!(g.find(m + c * 0.95, SIZE), (x, y), "{g:?} {c}");
                    }
                    let (low, high) = (m - g.cell * 0.5, m + g.cell * 0.5 - g.extent(SIZE));
                    assert!(low.min_element() > -1e-4 && high.max_element() < 1e-4, "{g:?} {x} {y}");
                }
            }
        }
    }
    #[test]
    fn whoever_is_across_an_edge_is_a_neighbour_and_knows_it() {
        for g in all() {
            let (m, o) = (g.middle(2, 3, SIZE), g.outline());
            let (n, count) = g.around(2, 3, SIZE[1]);
            for i in 0..o.len() {
                let there = g.find(m + o[i] + o[(i + 1) % o.len()], SIZE);
                assert!(n[..count].contains(&there), "{g:?} {i} {there:?}");
                let (back, count) = g.around(there.0, there.1, SIZE[1]);
                assert!(back[..count].contains(&(2, 3)), "{g:?} {i}");
            }
            // Im Uhrzeigersinn, der erste zeigt nach oben
            let dirs: Vec<Vec2> = n[..count].iter().map(|c| g.middle(c.0, c.1, SIZE) - m).collect();
            assert!(dirs[0].y > 0.0 && dirs[0].x >= 0.0, "{g:?}");
            for i in 0..count {
                assert!(dirs[i].perp_dot(dirs[(i + 1) % count]) < 0.0, "{g:?} {i}");
            }
        }
    }
    #[test]
    fn a_hexagon_has_six_corners_and_a_rhombus_four() {
        let count: Vec<usize> = all()[..5].iter().map(|g| g.outline().len()).collect();
        assert_eq!(count, [4, 4, 4, 6, 6]);
    }
    #[test]
    fn more_cells_around_do_not_move_the_old_ones() {
        for g in all() {
            let more = [SIZE[0] + 8, SIZE[1] + 8];
            let was = g.middle(1, 2, SIZE);
            let now = g.middle(1 + 4, 2 + 4, more) - g.stride() * 4.0;
            assert!(was.distance(now) < 1e-4, "{g:?}: {was} {now}");
        }
    }
}
