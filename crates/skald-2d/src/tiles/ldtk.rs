//! Karten aus dem Editor LDtk: ein `.ldtk` mit einem oder allen Levels, auch wenn sie in eigenen Dateien liegen. Alle
//! Levels einer Ebene werden zusammen eine Karte. Namen gelten klein geschrieben, denn LDtk macht sie selbst groß.
use super::{
    Cell, Grid, MapDesc, Read, SetDesc, Shape, TileDesc, TileMap, TileSet, Tiled, TiledLayer, TiledThing,
    tiled::{
        data::{int, join, json, list, num, sint},
        set::sheets,
    },
};
use crate::Paper;
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

/// Ein Level und seine linke obere Ecke in Punkten
struct Level {
    j: Value,
    at: [i32; 2],
}
struct World {
    levels: Vec<Level>,
    /// Linke obere und rechte untere Ecke aller Levels
    min: [i32; 2],
    max: [i32; 2],
}
/// Reihenfolge der Karten: Ebene von hinten nach vorn, dann wie weit oben im Stapel. Dazu Verschiebung und Satz
type Key = (usize, usize, [i32; 2], i64);
type Sets = BTreeMap<(i64, u32), Arc<TileSet>>;

fn name(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_lowercase()
}
/// Aus Namen in LDtk: `Solid`, `One_way`, `OneWay`, `SlopeUp`, …
fn plain(n: &str) -> String {
    n.to_lowercase().replace('_', "")
}
fn split(file: &str) -> (&str, Option<&str>) {
    file.split_once('#').map_or((file, None), |(f, l)| (f, Some(l)))
}
/// Levels holen und aufstellen
fn world(file: &str, j: &Value, only: Option<&str>, read: Read, files: &mut Vec<String>) -> Result<World> {
    // Mit mehreren Welten in einer Datei gilt die erste, außer das Level heißt anders
    let worlds: Vec<&Value> = if list(&j["levels"]).next().is_some() { vec![j] } else { list(&j["worlds"]).collect() };
    let mut out = World { levels: vec![], min: [i32::MAX; 2], max: [i32::MIN; 2] };
    let mut have = vec![];
    for w in worlds {
        let line = w["worldLayout"].as_str().unwrap_or_default();
        let mut next = [0, 0];
        for l in list(&w["levels"]) {
            let own = l["identifier"].as_str().unwrap_or_default();
            have.push(own);
            let size = [sint(&l["pxWid"]), sint(&l["pxHei"])];
            // In einer Reihe stehen keine Orte
            let at = match line {
                "LinearHorizontal" | "LinearVertical" => next,
                _ => [sint(&l["worldX"]), sint(&l["worldY"])],
            };
            next[usize::from(line == "LinearVertical")] += size[usize::from(line == "LinearVertical")];
            if only.is_some_and(|n| n != own) {
                continue;
            }
            let mut j = l.clone();
            if let Some(n) = l["externalRelPath"].as_str().filter(|_| !l["layerInstances"].is_array()) {
                let n = join(file, n);
                j = json(&read(&n)?).with_context(|| n.clone())?;
                files.push(n);
            }
            out.min = [0, 1].map(|i| out.min[i].min(at[i]));
            out.max = [0, 1].map(|i| out.max[i].max(at[i] + size[i]));
            out.levels.push(Level { j, at });
        }
        if !out.levels.is_empty() {
            break;
        }
    }
    let what = only.unwrap_or("any level");
    ensure!(!out.levels.is_empty(), "there is no level '{what}', only {}", have.join(", "));
    Ok(out)
}
/// Welche Prefabs die Dinge der Karte brauchen
pub fn classes(file: &str, read: Read) -> Result<Vec<String>> {
    let (file, only) = split(file);
    let j = json(&read(file)?).with_context(|| file.to_string())?;
    let w = world(file, &j, only, read, &mut vec![]).with_context(|| file.to_string())?;
    let layers = w.levels.iter().flat_map(|l| list(&l.j["layerInstances"]));
    let all = layers.filter(|l| l["visible"] != false).flat_map(|l| list(&l["entityInstances"]));
    let mut v: Vec<String> = all.map(|e| name(&e["__identifier"])).collect();
    v.sort();
    v.dedup();
    Ok(v)
}
pub fn load(d: &MapDesc, texels: f32, read: Read) -> Result<Tiled> {
    let (file, only) = split(&d.file);
    let mut out = Tiled { files: vec![file.into()], ..Default::default() };
    let j = json(&read(file)?).with_context(|| file.to_string())?;
    let w = world(file, &j, only, read, &mut out.files).with_context(|| file.to_string())?;
    let mut b = Builder { d, file, j: &j, w: &w, texels, read, sets: Sets::new(), maps: BTreeMap::new(), out };
    for l in &w.levels {
        b.level(l).with_context(|| format!("{file}, level '{}'", l.j["identifier"].as_str().unwrap_or_default()))?;
    }
    b.out.layers = b.maps.into_values().filter(|l| l.map.count() > 0).collect();
    Ok(b.out)
}
struct Builder<'a> {
    d: &'a MapDesc,
    file: &'a str,
    j: &'a Value,
    w: &'a World,
    texels: f32,
    read: Read<'a>,
    sets: Sets,
    maps: BTreeMap<Key, TiledLayer>,
    out: Tiled,
}
impl Builder<'_> {
    fn level(&mut self, l: &Level) -> Result<()> {
        // LDtk nennt die vorderste Ebene zuerst
        let all: Vec<&Value> = list(&l.j["layerInstances"]).collect();
        for (i, v) in all.iter().rev().enumerate().filter(|v| v.1["visible"] != false) {
            self.layer(l, i, v).with_context(|| format!("layer '{}'", name(&v["__identifier"])))?;
        }
        Ok(())
    }
    fn layer(&mut self, l: &Level, depth: usize, v: &Value) -> Result<()> {
        let by = [sint(&v["__pxTotalOffsetX"]), sint(&v["__pxTotalOffsetY"])];
        for e in list(&v["entityInstances"]) {
            self.thing(l, by, e);
        }
        let grid = int(&v["__gridSize"]);
        let g = grid as i32;
        ensure!(g > 1, "__gridSize is missing");
        let far = [0, 1].iter().all(|i| (self.w.max[*i] as i64 - self.w.min[*i] as i64) / g as i64 <= 1 << 14);
        ensure!(far, "the levels lie too far apart for one map, take one of them with file = \"name.ldtk#Level\"");
        // Ab hier Zellen der ganzen Welt, von oben gezählt
        let from = [0, 1].map(|i| l.at[i] - self.w.min[i]);
        let csv: Vec<u32> = list(&v["intGridCsv"]).map(int).collect();
        let tiles = || list(&v["gridTiles"]).chain(list(&v["autoLayerTiles"]));
        if csv.iter().all(|c| *c == 0) && tiles().next().is_none() {
            return Ok(());
        }
        let even = from.iter().all(|f| f % g == 0);
        ensure!(even, "move the level so that its corner lies on the grid of {g} points of the other levels");
        let (first, columns) = (from.map(|f| f / g), int(&v["__cWid"]).max(1) as i32);
        if csv.iter().any(|c| *c > 0) {
            let set = self.values(v, grid)?;
            let (names, _) = values_of(self.j, v);
            let m = self.map((depth, 0, by, -1), v, &set, g);
            m.hidden = true;
            for (i, c) in csv.iter().enumerate().filter(|c| *c.1 > 0) {
                let (x, y) = (first[0] + i as i32 % columns, first[1] + i as i32 / columns);
                let tile = names.get(c).and_then(|n| m.set.find(n)).map_or(0, |t| t + 1);
                m.put(x, m.h as i32 - 1 - y, Cell { tile, turn: 0 });
            }
        }
        let uid = v["__tilesetDefUid"].as_i64().unwrap_or(-1);
        if tiles().next().is_none() {
            return Ok(());
        }
        let (set, def) = (self.set(uid, v, grid)?, self.tileset(uid));
        let (size, gap, edge) = (set.size[0], int(&def["spacing"]), int(&def["padding"]));
        let wide = columns_of(int(&def["pxWid"]), size, gap, edge);
        // Mehrere Kacheln an einer Stelle liegen übereinander, jede weitere in einer Karte darüber
        let mut stack: BTreeMap<[i32; 2], usize> = BTreeMap::new();
        for t in tiles() {
            let at = [0usize, 1].map(|i| (sint(&t["px"][i]) + g / 2).div_euclid(g) + first[i]);
            let src = [0usize, 1].map(|i| int(&t["src"][i]).saturating_sub(edge) / (size + gap));
            let tile = set.number(src[1].saturating_mul(wide).saturating_add(src[0]))?;
            let n = stack.entry(at).or_insert(0);
            *n += 1;
            let m = self.map((depth, *n, by, uid), v, &set, g);
            // Bit 0: links und rechts vertauscht, Bit 1: oben und unten
            m.put(at[0], m.h as i32 - 1 - at[1], Cell { tile, turn: (int(&t["f"]) & 3) as u8 });
        }
        Ok(())
    }
    /// Die Karte für eine Ebene, beim ersten Mal leer angelegt
    fn map(&mut self, key: Key, v: &Value, set: &Arc<TileSet>, g: i32) -> &mut TileMap {
        let (w, texels, layer) = (self.w, self.texels, name(&v["__identifier"]));
        let size = [0, 1].map(|i| (w.max[i] - w.min[i] + g - 1) / g);
        // Reihen zählen von oben: Was unten übersteht, hängt unter der Welt
        let over = (size[1] * g - (w.max[1] - w.min[1])) as f32;
        let pos = Vec2::from(self.d.pos) + Vec2::new(key.2[0] as f32, -key.2[1] as f32 - over) / texels;
        let make = || {
            let grid = Grid { cell: Vec2::splat(g as f32 / texels), ..Default::default() };
            let map = TileMap::empty(&layer, set.clone(), size.map(|s| s as u32), pos, grid, texels);
            // Was nur fest ist, gehört auf die Spielebene, egal wie es heißt
            TiledLayer { layer: if key.3 < 0 { String::new() } else { layer.clone() }, map }
        };
        &mut self.maps.entry(key).or_insert_with(make).map
    }
    fn thing(&mut self, l: &Level, by: [i32; 2], e: &Value) {
        let size = Vec2::new(num(&e["width"]), num(&e["height"]));
        let pivot = Vec2::new(num(&e["__pivot"][0]), num(&e["__pivot"][1]));
        let at = Vec2::new(num(&e["px"][0]), num(&e["px"][1])) + (Vec2::new(0.5, 1.0) - pivot) * size;
        let left = (l.at[0] - self.w.min[0] + by[0]) as f32;
        let down = (self.w.max[1] - l.at[1] - by[1]) as f32;
        self.out.things.push(TiledThing {
            class: name(&e["__identifier"]),
            name: String::new(),
            pos: Vec2::from(self.d.pos) + Vec2::new(left + at.x, down - at.y) / self.texels,
            size: size / self.texels,
        });
    }
    fn tileset(&self, uid: i64) -> Value {
        list(&self.j["defs"]["tilesets"]).find(|t| t["uid"].as_i64() == Some(uid)).cloned().unwrap_or_default()
    }
    /// Ein Satz mit seinem Bild. Merkmale der Kacheln kommen aus den Enums, die ihm in LDtk zugeordnet sind
    fn set(&mut self, uid: i64, v: &Value, grid: u32) -> Result<Arc<TileSet>> {
        if let Some(s) = self.sets.get(&(uid, grid)) {
            return Ok(s.clone());
        }
        let t = self.tileset(uid);
        let own = t["identifier"].as_str().unwrap_or("tiles");
        let image = v["__tilesetRelPath"].as_str().or(t["relPath"].as_str());
        let image = image.with_context(|| format!("the tile set '{own}' has no picture of its own"))?;
        let mut files = vec![];
        let papers = sheets(&join(self.file, image), self.read, &mut files)?;
        let c = papers[0].as_ref().context("the picture is missing")?;
        let (s, gap, edge) = (int(&t["tileGridSize"]), int(&t["spacing"]), int(&t["padding"]));
        ensure!(s > 1, "the tile set '{own}' has no tileGridSize");
        let (nx, ny) = (columns_of(c.w, s, gap, edge), columns_of(c.h, s, gap, edge));
        // LDtk stellt Kacheln mit der linken oberen Ecke in die Zelle
        let over = s as i32 - grid as i32;
        let mut d = SetDesc { size: [s; 2], cell: Some([grid; 2]), offset: [over / 2, -over], ..Default::default() };
        (d.margin, d.spacing) = (edge, gap);
        let label = |i: u32| format!("{i:05}");
        for i in 0..nx * ny {
            d.tile.insert(label(i), TileDesc { at: [i % nx, i / nx], ..Default::default() });
        }
        for tag in list(&t["enumTags"]) {
            let n = name(&tag["enumValueId"]);
            for i in list(&tag["tileIds"]).map(int) {
                let Some(e) = d.tile.get_mut(&label(i)) else { continue };
                match plain(&n).as_str() {
                    "solid" => e.solid = Shape::Full,
                    "oneway" => (e.solid, e.one_way) = (Shape::Full, true),
                    "slopeup" => e.solid = Shape::Slope(0.0, 1.0),
                    "slopedown" => e.solid = Shape::Slope(1.0, 0.0),
                    _ => {}
                }
                e.tags.push(n.clone());
            }
        }
        let set = Arc::new(TileSet::build(own, &d, papers).with_context(|| format!("tile set '{own}'"))?);
        self.out.files.extend(files);
        self.sets.insert((uid, grid), set.clone());
        Ok(set)
    }
    /// Satz ohne Bilder für die Werte eines IntGrid
    fn values(&mut self, v: &Value, grid: u32) -> Result<Arc<TileSet>> {
        let (names, uid) = values_of(self.j, v);
        // Sätze mit Bildern zählen ab 0
        let key = (-2 - uid, grid);
        if let Some(s) = self.sets.get(&key) {
            return Ok(s.clone());
        }
        let mut d = SetDesc { size: [2; 2], cell: Some([grid; 2]), ..Default::default() };
        let own = !self.d.solid.is_empty() || !self.d.one_way.is_empty();
        for n in names.values() {
            let named = |l: &[String]| l.iter().any(|o| o.to_lowercase() == *n);
            let (full, thin) = match own {
                true => (named(&self.d.solid), named(&self.d.one_way)),
                false => (["solid", "wall", "walls", "ground"].contains(&n.as_str()), plain(n) == "oneway"),
            };
            let solid = if full || thin { Shape::Full } else { Shape::None };
            let tags = vec![n.clone()];
            d.tile.insert(n.clone(), TileDesc { solid, one_way: thin, tags, ..Default::default() });
        }
        for n in self.d.solid.iter().chain(&self.d.one_way) {
            let all = || names.values().cloned().collect::<Vec<_>>().join(", ");
            ensure!(d.tile.contains_key(&n.to_lowercase()), "there is no value '{n}' in the IntGrid, only {}", all());
        }
        let s = Arc::new(TileSet::build(&name(&v["__identifier"]), &d, [Some(Paper::new(2, 2)), None, None])?);
        self.sets.insert(key, s.clone());
        Ok(s)
    }
}
/// Spalten oder Reihen eines Bogens mit Rand und Lücken
fn columns_of(all: u32, size: u32, gap: u32, edge: u32) -> u32 {
    (all + gap).saturating_sub(edge) / (size + gap).max(1)
}
/// Namen der Werte einer Ebene, ohne Namen ihre Nummer. Dazu die Nummer der Ebene
fn values_of(j: &Value, v: &Value) -> (BTreeMap<u32, String>, i64) {
    let uid = v["layerDefUid"].as_i64().unwrap_or(0);
    let def = list(&j["defs"]["layers"]).find(|d| d["uid"].as_i64() == Some(uid));
    let all = def.into_iter().flat_map(|d| list(&d["intGridValues"]));
    let named = all.map(|v| {
        let (n, own) = (int(&v["value"]), name(&v["identifier"]));
        (n, if own.is_empty() { n.to_string() } else { own })
    });
    (named.collect(), uid)
}

#[cfg(test)]
mod tests;
