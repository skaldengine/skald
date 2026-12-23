//! `[[map]]`: eine Karte aus Text, ein Zeichen je Kachel, oder aus Tiled.
use super::{
    Grid, Shape, TileSet,
    auto::luck,
    drawn::{is_drawn, is_ldtk},
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MapDesc {
    pub name: String,
    /// `tiles/<tiles>.toml`
    pub tiles: String,
    pub layer: String,
    pub order: f32,
    /// Linke untere Ecke in Metern
    pub pos: [f32; 2],
    /// Oberste Reihe zuerst, `.` und Leerzeichen sind leer
    pub rows: String,
    /// Statt `rows`: dieselben Zeilen in `maps/<name>.txt` oder eine Karte aus einem Editor, `.tmj` oder `.ldtk`
    pub file: String,
    /// Zeichen, die keine Kacheln sind, sondern ein Prefab, das dort steht. Bei Karten aus einem Editor statt des
    /// Zeichens die Klasse eines Objekts; ohne Prefab bleibt es weg
    pub things: BTreeMap<String, String>,
    /// LDtk: Werte des IntGrid, die fest sind und die nur von oben tragen
    pub solid: Vec<String>,
    pub one_way: Vec<String>,
    pub tint: Option<[f32; 3]>,
}
impl MapDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.rows.is_empty() || self.file.is_empty(), "either rows or file, not both");
        ensure!(
            !self.rows.is_empty() || !self.file.is_empty(),
            "a map needs rows or the file of a map from Tiled or LDtk"
        );
        let drawn = is_drawn(&self.file);
        let known = self.file.is_empty() || drawn || self.file.ends_with(".txt");
        ensure!(known, "file has to be a map from Tiled, .tmj, one from LDtk, .ldtk, or rows in a .txt");
        ensure!(!self.tiles.is_empty() || drawn, "tiles is missing, the name of a file in tiles/");
        for k in self.things.keys().filter(|_| !drawn) {
            ensure!(k.chars().count() == 1, "things: '{k}' has to be a single sign");
        }
        let grid = !self.solid.is_empty() || !self.one_way.is_empty();
        ensure!(!grid || is_ldtk(&self.file), "solid and one_way are for maps from LDtk, a tile set has its own");
        Ok(())
    }
}
/// Eine Stelle der Karte: Nummer der Kachel ab 1, 0 = leer
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub tile: u16,
    /// Aus Tiled: 1 = links und rechts vertauscht, 2 = oben und unten, 4 = an der Diagonale
    pub turn: u8,
}
#[derive(Clone, Debug)]
pub struct TileMap {
    pub name: String,
    pub set: Arc<TileSet>,
    pub w: u32,
    pub h: u32,
    /// Breite einer Kachel in Metern
    pub tile: f32,
    /// Form und Lage der Kacheln, in Metern
    pub grid: Grid,
    /// Halbe Größe der Bilder und ihre Mitte über der Mitte der Kachel, in Metern
    pub look: [Vec2; 2],
    pub pos: Vec2,
    /// Nur fest, nicht zu sehen
    pub hidden: bool,
    /// Unterste Reihe zuerst
    cells: Vec<Cell>,
    /// Zählt Änderungen
    pub version: u32,
}
/// Ein Ding, das in der Karte steht: Zeichen und Mitte der Unterkante seiner Kachel, sonst ihre Mitte
pub type Spot = (char, Vec2);

impl TileMap {
    /// `grid` in Metern, `texels`: Punkte der Bilder je Meter
    pub fn empty(name: &str, set: Arc<TileSet>, [w, h]: [u32; 2], pos: Vec2, grid: Grid, texels: f32) -> Self {
        let half = Vec2::new(set.size[0] as f32, set.size[1] as f32) * 0.5 / texels;
        let lift = Vec2::from(set.offset.map(|o| o as f32 / texels)) + Vec2::Y * (half.y - grid.cell.y * 0.5);
        let cells = vec![Cell::default(); (w * h) as usize];
        let look = [half, lift];
        Self { name: name.into(), set, w, h, tile: grid.cell.x, grid, look, pos, hidden: false, cells, version: 0 }
    }
    fn size(&self) -> [i32; 2] {
        [self.w as i32, self.h as i32]
    }
    /// Aus Zeilen. `texels`: Punkte je Meter der Szene
    pub fn parse(d: &MapDesc, set: Arc<TileSet>, texels: f32) -> Result<(Self, Vec<Spot>)> {
        let mut rows: Vec<&str> = d.rows.lines().map(|l| l.trim_end()).collect();
        while rows.last().is_some_and(|r| r.is_empty()) {
            rows.pop();
        }
        let first = rows.iter().take_while(|r| r.is_empty()).count();
        rows.drain(..first);
        let (w, h) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(0), rows.len());
        ensure!(w > 0, "rows are empty");
        let texels = set.texels.unwrap_or(texels);
        let grid = set.grid.scaled(1.0 / texels);
        let mut m = Self::empty(&d.name, set, [w as u32, h as u32], d.pos.into(), grid, texels);
        let low = if grid.is_square() { grid.cell.y * 0.5 } else { 0.0 };
        let mut spots = vec![];
        for (i, r) in rows.iter().enumerate() {
            let y = h - 1 - i;
            for (x, c) in r.chars().enumerate() {
                if c == '.' || c == ' ' {
                    continue;
                }
                if d.things.keys().any(|k| k.starts_with(c)) {
                    spots.push((c, m.middle(x as i32, y as i32) - Vec2::Y * low));
                    continue;
                }
                let Some(t) = m.set.by_key(c) else {
                    let have: String = m.set.tiles.iter().filter_map(|t| t.key).collect();
                    bail!("row {}: '{c}' is neither a tile of '{}' ({have}) nor listed in things", i + 1, m.set.name)
                };
                m.cells[y * w + x] = Cell { tile: t + 1, turn: 0 };
            }
        }
        Ok((m, spots))
    }
    fn slot(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32;
        inside.then(|| (y * self.w as i32 + x) as usize)
    }
    pub fn at(&self, x: i32, y: i32) -> Cell {
        self.slot(x, y).map_or(Cell::default(), |i| self.cells[i])
    }
    pub fn put(&mut self, x: i32, y: i32, c: Cell) {
        if let Some(i) = self.slot(x, y)
            && self.cells[i] != c
        {
            self.cells[i] = c;
            self.version += 1;
        }
    }
    /// Kachel nach Namen setzen, ohne Namen wegnehmen
    pub fn set(&mut self, x: i32, y: i32, name: Option<&str>) -> Result<()> {
        let tile = match name {
            None => 0,
            Some(n) => {
                self.set.find(n).with_context(|| format!("tiles/{}: there is no tile '{n}'", self.set.name))? + 1
            }
        };
        self.put(x, y, Cell { tile, turn: 0 });
        Ok(())
    }
    pub fn name_at(&self, x: i32, y: i32) -> Option<&str> {
        let t = self.at(x, y).tile;
        (t > 0).then(|| self.set.tiles[t as usize - 1].name.as_str())
    }
    /// Reihe und Spalte an einer Stelle in Metern
    pub fn find(&self, p: Vec2) -> (i32, i32) {
        self.grid.find(p - self.pos, self.size())
    }
    /// Mitte einer Kachel
    pub fn middle(&self, x: i32, y: i32) -> Vec2 {
        self.pos + self.grid.middle(x, y, self.size())
    }
    /// Rechte obere Ecke der ganzen Karte
    pub fn high(&self) -> Vec2 {
        self.pos + self.grid.extent(self.size())
    }
    /// Welche Nachbarn dazugehören. Jenseits des Randes geht alles so weiter, wie es am Rand ist
    pub fn mask(&self, x: i32, y: i32) -> u8 {
        let me = self.at(x, y).tile;
        let Some(t) = (me > 0).then(|| &self.set.tiles[me as usize - 1]) else { return 0 };
        let mut m = 0;
        let (around, count) = self.grid.around(x, y, self.h as i32);
        for (i, (nx, ny)) in around.into_iter().take(count).enumerate() {
            let (nx, ny) = (nx.clamp(0, self.w as i32 - 1), ny.clamp(0, self.h as i32 - 1));
            let o = self.at(nx, ny).tile;
            if o == me || o > 0 && (t.any || t.joins.contains(&(o - 1))) {
                m |= 1 << i;
            }
        }
        m
    }
    /// Feste Form einer Kachel, und ob sie nur von oben trägt
    pub fn solid(&self, x: i32, y: i32) -> Option<(Shape, bool)> {
        let c = self.at(x, y);
        let t = (c.tile > 0).then(|| &self.set.tiles[c.tile as usize - 1])?;
        let s = match t.solid {
            Shape::None => return None,
            Shape::Slope(l, r) if c.turn & 1 != 0 => Shape::Slope(r, l),
            s => s,
        };
        Some((s, t.one_way))
    }
    /// Form für den Schatten
    pub fn shade(&self, x: i32, y: i32) -> Shape {
        let c = self.at(x, y);
        let on = c.tile > 0 && self.set.tiles[c.tile as usize - 1].shadow;
        if !on {
            return Shape::None;
        }
        self.solid(x, y).map_or(Shape::Full, |s| s.0)
    }
    /// Dieselbe Karte nur mit dem, was Schatten wirft, und `more` Kacheln weiter nach allen Seiten: Der Rand geht
    /// weiter, wie er aufhört, sonst schiene am Ende der Karte Licht in den Fels. `more` ist gerade, damit versetzte
    /// Reihen versetzt bleiben
    pub fn shades(&self, more: i32) -> Self {
        let (w, h) = (self.w as i32, self.h as i32);
        let at = |x: i32, y: i32| {
            let (a, b) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
            let slope = matches!(self.shade(a, b), Shape::Slope(..)) && (a, b) != (x, y);
            if slope || self.shade(a, b) == Shape::None { Cell::default() } else { self.at(a, b) }
        };
        let rows = (-more..h + more).flat_map(|y| (-more..w + more).map(move |x| (x, y)));
        let cells = rows.map(|(x, y)| at(x, y)).collect();
        let pos = self.pos - self.grid.stride() * more as f32;
        Self { cells, w: (w + more * 2) as u32, h: (h + more * 2) as u32, pos, ..self.clone() }
    }
    /// Kacheln in diesem Ausschnitt: von, bis, ohne das Ende
    pub fn range(&self, min: Vec2, max: Vec2) -> [i32; 4] {
        // Bei Rauten liegen die äußersten Reihen und Spalten in den anderen beiden Ecken
        let at = [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y)].map(|p| self.find(p));
        let edge = i32::from(!self.grid.is_square());
        let low = at.iter().fold((i32::MAX, i32::MAX), |a, c| (a.0.min(c.0), a.1.min(c.1)));
        let high = at.iter().fold((i32::MIN, i32::MIN), |a, c| (a.0.max(c.0), a.1.max(c.1)));
        let [w, h] = self.size();
        [(low.0 - edge).max(0), (low.1 - edge).max(0), (high.0 + edge + 1).min(w), (high.1 + edge + 1).min(h)]
    }
    /// Alle Stellen mit einer Kachel, die dieses Merkmal hat
    pub fn tagged<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = (i32, i32)> + 'a {
        let on = move |c: &Cell| c.tile > 0 && self.set.tiles[c.tile as usize - 1].tags.iter().any(|t| t == tag);
        self.cells
            .iter()
            .enumerate()
            .filter(move |c| on(c.1))
            .map(|c| (c.0 as i32 % self.w as i32, c.0 as i32 / self.w as i32))
    }
    pub fn count(&self) -> usize {
        self.cells.iter().filter(|c| c.tile > 0).count()
    }
    /// Fester Zufall für eine Stelle, damit Gras nicht im Takt weht
    pub fn seed(x: i32, y: i32) -> f32 {
        luck(x, y, 77) * 60.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Paper, solid::Form, tiles::*};
    fn map(rows: &str) -> TileMap {
        let d: SetDesc = toml::from_str(
            "size = 16\n[tile.rock]\nkey = '#'\nsolid = true\n[tile.up]\nkey = '/'\nsolid = '/'\njoins = ['rock']\n\
             [tile.thin]\nkey = '-'\nsolid = true\none_way = true\n",
        )
        .unwrap();
        let set = Arc::new(TileSet::build("a", &d, [Some(Paper::new(16, 16)), None, None]).unwrap());
        TileMap::parse(&MapDesc { rows: rows.into(), ..Default::default() }, set, 16.0).unwrap().0
    }
    #[test]
    fn rows_start_at_the_top() {
        let m = map("\n#..\n###\n");
        assert_eq!((m.w, m.h), (3, 2));
        assert_eq!([m.name_at(0, 1), m.name_at(1, 1), m.name_at(2, 0)], [Some("rock"), None, Some("rock")]);
        assert_eq!(m.find(Vec2::new(0.5, 1.5)), (0, 1));
    }
    #[test]
    fn neighbours_merge_into_large_boxes() {
        let s = solids(&map("....\n####\n####\n####"));
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].min, s[0].max), (Vec2::ZERO, Vec2::new(4.0, 3.0)));
        let s = solids(&map("--.\n../\n###"));
        assert_eq!(s.iter().map(|s| s.one_way).collect::<Vec<_>>(), [false, true, false]);
        assert_eq!(s[2].form, Form::Slope(0.0, 1.0));
    }
    #[test]
    fn the_outline_has_no_inner_edges() {
        let e = edges(&map("....\n.##.\n.##.\n...."));
        assert_eq!(e.len(), 4, "{e:?}");
        assert!(e.iter().all(|e| (e[1] - e[0]).length() == 2.0));
        // Eine Schräge neben einem Block: unten, links nichts, schräg, rechts am Block weiter
        let e = edges(&map("....\n./#.\n...."));
        let long: f32 = e.iter().map(|e| (e[1] - e[0]).length()).sum();
        assert!((long - (2.0 + 1.0 + 1.0 + 2f32.sqrt())).abs() < 1e-4, "{e:?}");
        assert_eq!(triangles(&map("--\n##").shades(0)).len(), 6);
    }
    #[test]
    fn things_stand_on_the_lower_edge() {
        let set = map("#").set;
        let things = [("o".to_string(), "coin".to_string())].into();
        let d = MapDesc { rows: "o.\n##".into(), things, ..Default::default() };
        let (m, s) = TileMap::parse(&d, set, 16.0).unwrap();
        assert_eq!((s, m.count()), (vec![('o', Vec2::new(0.5, 1.0))], 2));
    }
}
