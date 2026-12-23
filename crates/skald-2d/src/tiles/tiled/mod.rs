//! Karten aus dem Editor Tiled: `.tmj`, dazu Sätze als `.tsj` oder in der Karte. Jede Kachelebene wird eine Karte,
//! jedes Objekt mit einer Klasse ein Ding.
pub(super) mod data;
pub(super) mod set;

use super::{Cell, Grid, GridKind, TileMap, TileSet};
use anyhow::{Context, Result, bail, ensure};
use data::{Piece, class, int, join, json, list, num, objects, pieces, property};
use glam::Vec2;
use serde_json::Value;
use std::sync::Arc;

/// Liest eine Datei aus dem Ordner des Spiels
pub type Read<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>>;

/// Eine Ebene mit Kacheln
#[derive(Clone, Debug)]
pub struct TiledLayer {
    /// Eigenschaft `layer`, sonst ihr Name
    pub layer: String,
    pub map: TileMap,
}
#[derive(Clone, Debug)]
pub struct TiledThing {
    /// Klasse des Objekts: Name eines Prefabs
    pub class: String,
    pub name: String,
    /// Mitte der Unterkante in Metern
    pub pos: Vec2,
    pub size: Vec2,
}
#[derive(Clone, Debug, Default)]
pub struct Tiled {
    pub layers: Vec<TiledLayer>,
    pub things: Vec<TiledThing>,
    pub files: Vec<String>,
}
struct Set {
    first: u32,
    set: Arc<TileSet>,
}
/// Lage der Karte, Maße in Punkten
struct Field {
    grid: Grid,
    /// Spalten und Reihen
    size: [i32; 2],
    /// Spalte und Reihe von oben, die bei Tiled links oben liegt. Ungleich 0 nur bei Karten ohne feste Größe
    from: [i32; 2],
    pos: Vec2,
    texels: f32,
}
impl Field {
    fn new(j: &Value, all: &[Piece], pos: Vec2, texels: f32) -> Result<Self> {
        let cell = Vec2::new(int(&j["tilewidth"]) as f32, int(&j["tileheight"]) as f32);
        ensure!(cell.min_element() > 1.0, "tilewidth and tileheight are missing");
        let across = j["staggeraxis"].as_str() == Some("x");
        let (kind, side) = match j["orientation"].as_str().unwrap_or_default() {
            "orthogonal" => (GridKind::Square, 0),
            "isometric" => (GridKind::Iso, 0),
            // Rauten mit versetzten Spalten sind Sechsecke, deren Seite nichts misst
            "staggered" if across => (GridKind::HexFlat, 0),
            "staggered" => (GridKind::Stagger, 0),
            "hexagonal" if across => (GridKind::HexFlat, int(&j["hexsidelength"])),
            "hexagonal" => (GridKind::Hex, int(&j["hexsidelength"])),
            o => bail!("maps with the orientation '{o}' cannot be used"),
        };
        let grid = Grid { kind, cell, side: side as f32, second: j["staggerindex"].as_str() != Some("even") };
        let (mut from, mut to) = ([0; 2], ["width", "height"].map(|k| int(&j[k]) as i32));
        if j["infinite"].as_bool() == Some(true) {
            (from, to) = ([i32::MAX; 2], [i32::MIN; 2]);
            for ([x, y, w, h], _) in all {
                (from, to) = ([from[0].min(*x), from[1].min(*y)], [to[0].max(x + w), to[1].max(y + h)]);
            }
            ensure!(from[0] < to[0] && from[1] < to[1], "the map is empty");
            // Gerade, damit versetzte Reihen versetzt bleiben
            from = from.map(|f| f & !1);
        }
        let size = [to[0] - from[0], to[1] - from[1]];
        ensure!(size[0] > 0 && size[1] > 0 && size[0].max(size[1]) <= 1 << 14, "the size of the map is not usable");
        Ok(Self { grid, size, from, pos, texels })
    }
    /// Punkte in Tiled, nach unten gezählt, in Metern der Szene. Auf Rauten zählt Tiled entlang der Karte
    fn spot(&self, p: Vec2) -> Vec2 {
        let (from, cell) = (Vec2::from(self.from.map(|f| f as f32)), self.grid.cell);
        let q = if self.grid.kind == GridKind::Iso {
            let t = p / cell.y - from;
            Vec2::new(t.x - t.y + self.size[1] as f32, t.x + t.y) * cell * 0.5
        } else {
            p - from * self.grid.stride()
        };
        self.pos + Vec2::new(q.x, self.grid.extent(self.size).y - q.y) / self.texels
    }
}

impl Tiled {
    /// Klassen aller Objekte: die Prefabs, die diese Karte braucht
    pub fn classes(file: &str, read: Read) -> Result<Vec<String>> {
        let j = json(&read(file)?).with_context(|| file.to_string())?;
        let mut v = vec![];
        for (l, _) in flat(&j) {
            v.extend(objects(file, l, read)?.iter().map(|o| class(o).to_string()));
        }
        v.retain(|c| !c.is_empty());
        v.sort();
        v.dedup();
        Ok(v)
    }
    /// `file` im Ordner des Spiels, `texels`: Punkte je Meter der Szene
    pub fn load(file: &str, pos: Vec2, texels: f32, read: Read) -> Result<Self> {
        let j = json(&read(file)?).with_context(|| file.to_string())?;
        let mut out = Self { files: vec![file.into()], ..Default::default() };
        out.fill(file, &j, pos, texels, read).with_context(|| file.to_string())?;
        Ok(out)
    }
    fn fill(&mut self, file: &str, j: &Value, pos: Vec2, texels: f32, read: Read) -> Result<()> {
        let layers = flat(j);
        let mut tiles = vec![];
        for (l, by) in &layers {
            if l["type"].as_str() == Some("tilelayer") {
                let name = l["name"].as_str().unwrap_or_default();
                let all = pieces(l).with_context(|| format!("layer '{name}'"))?;
                tiles.push((name, *l, *by, all));
            }
        }
        let every: Vec<Piece> = tiles.iter().flat_map(|t| t.3.iter().map(|p| (p.0, vec![]))).collect();
        let f = Field::new(j, &every, pos, texels)?;
        let sets = self.sets(file, j, &f, read)?;
        let [w, h] = f.size;
        for (name, l, by, all) in &tiles {
            let layer = property(l, "layer").and_then(|v| v.as_str()).unwrap_or(name);
            let pos = pos + *by / texels;
            // Jeder Satz, der auf dieser Ebene vorkommt, gibt eine eigene Karte
            for (i, s) in sets.iter().enumerate() {
                let end = sets.get(i + 1).map_or(u32::MAX, |s| s.first);
                let grid = f.grid.scaled(1.0 / texels);
                let mut m = TileMap::empty(name, s.set.clone(), [w as u32, h as u32], pos, grid, texels);
                for ([px, py, pw, _], ids) in all {
                    for (k, g) in ids.iter().enumerate() {
                        let (g, id) = (*g, g & 0x0FFF_FFFF);
                        if id >= s.first && id < end {
                            let (x, y) = (px + k as i32 % pw - f.from[0], h - 1 - (py + k as i32 / pw - f.from[1]));
                            // Oben in der Nummer: gespiegelt, gestürzt, an der Diagonale, um 120 Grad gedreht
                            let turn = (0..4u32).map(|b| (g >> (31 - b) & 1) << b).sum::<u32>() as u8;
                            let tile = s.set.number(id - s.first).with_context(|| format!("layer '{name}'"))?;
                            m.put(x, y, Cell { tile, turn });
                        }
                    }
                }
                m.hidden = property(l, "hidden").and_then(|v| v.as_bool()).unwrap_or(false);
                if m.count() > 0 {
                    self.layers.push(TiledLayer { layer: layer.into(), map: m });
                }
            }
        }
        for (l, by) in &layers {
            for o in objects(file, l, read)? {
                self.thing(&f, &o, *by);
            }
        }
        Ok(())
    }
    fn thing(&mut self, f: &Field, o: &Value, by: Vec2) {
        let class = class(o);
        if class.is_empty() {
            return;
        }
        let at = Vec2::new(num(&o["x"]), num(&o["y"]));
        let size = Vec2::new(num(&o["width"]), num(&o["height"]));
        // Kachelobjekte messen von unten, alle anderen von oben. Auf Rauten steht ein Ding in der Mitte seiner Fläche
        let foot = match (o["gid"].is_u64(), f.grid.kind == GridKind::Iso) {
            (true, true) => Vec2::ZERO,
            (false, true) => size * 0.5,
            (true, false) => Vec2::new(size.x * 0.5, 0.0),
            (false, false) => Vec2::new(size.x * 0.5, size.y),
        };
        self.things.push(TiledThing {
            class: class.into(),
            name: o["name"].as_str().unwrap_or_default().into(),
            pos: f.spot(at + foot) + by / f.texels,
            size: size / f.texels,
        });
    }
    fn sets(&mut self, file: &str, j: &Value, f: &Field, read: Read) -> Result<Vec<Set>> {
        let mut sets = vec![];
        for s in list(&j["tilesets"]) {
            let first = int(&s["firstgid"]);
            let (at, own);
            let (dir, s) = match s["source"].as_str() {
                None => (file, s),
                Some(n) => {
                    ensure!(!n.ends_with(".tsx"), "save the tile set '{n}' as .tsj, the JSON format");
                    at = join(file, n);
                    own = json(&read(&at)?).with_context(|| at.clone())?;
                    self.files.push(at.clone());
                    (at.as_str(), &own)
                }
            };
            let n = s["name"].as_str().unwrap_or("tiles");
            let cell = [f.grid.cell.x as u32, f.grid.cell.y as u32];
            let set = set::set(n, dir, s, f.grid.kind, cell, read, &mut self.files);
            sets.push(Set { first, set: Arc::new(set.with_context(|| format!("tile set '{n}'"))?) });
        }
        ensure!(!sets.is_empty(), "the map has no tile set");
        Ok(sets)
    }
}
/// Alle sichtbaren Ebenen, auch die in Gruppen, jede mit ihrer Verschiebung in Punkten, y nach oben
fn flat(j: &Value) -> Vec<(&Value, Vec2)> {
    fn go<'a>(v: &'a Value, by: Vec2, out: &mut Vec<(&'a Value, Vec2)>) {
        for l in list(&v["layers"]).filter(|l| l["visible"].as_bool() != Some(false)) {
            let by = by + Vec2::new(num(&l["offsetx"]), -num(&l["offsety"]));
            if l["type"].as_str() == Some("group") { go(l, by, out) } else { out.push((l, by)) }
        }
    }
    let mut out = vec![];
    go(j, Vec2::ZERO, &mut out);
    out
}

#[cfg(test)]
mod tests;
