//! Karten aus dem Editor Tiled: `.tmj`, dazu Sätze als `.tsj` oder in der Karte. Jede Kachelebene wird eine Karte,
//! jedes Objekt mit einer Klasse ein Ding.
use super::{Cell, SetDesc, TileDesc, TileMap, TileSet};
use crate::Paper;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use glam::Vec2;
use serde_json::Value;
use std::{io::Read, sync::Arc};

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

impl Tiled {
    /// Klassen aller Objekte: die Prefabs, die diese Karte braucht
    pub fn classes(bytes: &[u8]) -> Vec<String> {
        let j: Value = serde_json::from_slice(bytes).unwrap_or_default();
        let layers = j["layers"].as_array().into_iter().flatten();
        let all = layers.flat_map(|l| l["objects"].as_array().into_iter().flatten());
        let mut v: Vec<String> =
            all.filter_map(|o| o["class"].as_str().or(o["type"].as_str())).map(Into::into).collect();
        v.retain(|c| !c.is_empty());
        v.sort();
        v.dedup();
        v
    }
    /// `file` im Ordner des Spiels, `texels`: Punkte je Meter der Szene
    pub fn load(file: &str, pos: Vec2, texels: f32, read: impl Fn(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let j = json(&read(file)?).with_context(|| file.to_string())?;
        let mut out = Self { files: vec![file.into()], ..Default::default() };
        out.fill(file, &j, pos, texels, &read).with_context(|| file.to_string())?;
        Ok(out)
    }
    fn fill(
        &mut self,
        file: &str,
        j: &Value,
        pos: Vec2,
        texels: f32,
        read: &dyn Fn(&str) -> Result<Vec<u8>>,
    ) -> Result<()> {
        ensure!(j["orientation"].as_str() == Some("orthogonal"), "only orthogonal maps from Tiled can be used");
        ensure!(j["infinite"].as_bool() != Some(true), "switch off \"infinite\" in the properties of the map in Tiled");
        let (w, h, tw) = (int(&j["width"]), int(&j["height"]), int(&j["tilewidth"]));
        ensure!(w > 0 && h > 0 && tw > 0 && int(&j["tileheight"]) == tw, "tiles have to be square");
        let mut sets = vec![];
        for s in j["tilesets"].as_array().into_iter().flatten() {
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
            let n = s["name"].as_str().unwrap_or("tiles").to_string();
            let set = set(&n, dir, s, read, &mut self.files).with_context(|| format!("tile set '{n}'"))?;
            sets.push(Set { first, set: Arc::new(set) });
        }
        ensure!(!sets.is_empty(), "the map has no tile set");
        let tile = tw as f32 / texels;
        let top = pos + Vec2::Y * h as f32 * tile;
        for l in j["layers"].as_array().into_iter().flatten().filter(|l| l["visible"].as_bool() != Some(false)) {
            let name = l["name"].as_str().unwrap_or_default();
            match l["type"].as_str() {
                Some("tilelayer") => {
                    let ids = data(l).with_context(|| format!("layer '{name}'"))?;
                    ensure!(ids.len() == (w * h) as usize, "layer '{name}' has the wrong number of tiles");
                    let layer = property(l, "layer").and_then(|v| v.as_str()).unwrap_or(name).to_string();
                    // Jeder Satz, der auf dieser Ebene vorkommt, gibt eine eigene Karte
                    for (i, s) in sets.iter().enumerate() {
                        let end = sets.get(i + 1).map_or(u32::MAX, |s| s.first);
                        let mut m = TileMap::empty(name, s.set.clone(), w, h, pos, tile);
                        for (k, g) in ids.iter().enumerate() {
                            let id = g & 0x1FFF_FFFF;
                            if id >= s.first && id < end {
                                let (x, y) = (k as u32 % w, h - 1 - k as u32 / w);
                                let turn = (g >> 31 & 1 | (g >> 30 & 1) << 1 | (g >> 29 & 1) << 2) as u8;
                                m.put(x as i32, y as i32, Cell { tile: (id - s.first + 1) as u16, turn });
                            }
                        }
                        if m.count() > 0 {
                            self.layers.push(TiledLayer { layer: layer.clone(), map: m });
                        }
                    }
                }
                Some("objectgroup") => {
                    for o in l["objects"].as_array().into_iter().flatten() {
                        let class = o["class"].as_str().or(o["type"].as_str()).unwrap_or_default();
                        if class.is_empty() {
                            continue;
                        }
                        let n = |k: &str| o[k].as_f64().unwrap_or(0.0) as f32 / tw as f32 * tile;
                        let size = Vec2::new(n("width"), n("height"));
                        // Kachelobjekte messen von unten, alle anderen von oben
                        let low = if o["gid"].is_u64() { 0.0 } else { size.y };
                        self.things.push(TiledThing {
                            class: class.into(),
                            name: o["name"].as_str().unwrap_or_default().into(),
                            pos: Vec2::new(top.x + n("x") + size.x * 0.5, top.y - n("y") - low),
                            size,
                        });
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
fn json(b: &[u8]) -> Result<Value> {
    serde_json::from_slice(b).context("this is not JSON. Save maps in Tiled as .tmj")
}
fn int(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}
/// Pfad neben einer Datei, `..` aufgelöst
fn join(file: &str, n: &str) -> String {
    let mut p: Vec<&str> = file.split('/').collect();
    p.pop();
    for part in n.split(['/', '\\']) {
        match part {
            ".." => drop(p.pop()),
            "." => {}
            o => p.push(o),
        }
    }
    p.join("/")
}
fn property<'a>(v: &'a Value, n: &str) -> Option<&'a Value> {
    v["properties"].as_array()?.iter().find(|p| p["name"].as_str() == Some(n)).map(|p| &p["value"])
}
/// Nummern der Kacheln, als Liste oder gepackt
fn data(l: &Value) -> Result<Vec<u32>> {
    if let Some(a) = l["data"].as_array() {
        return Ok(a.iter().map(int).collect());
    }
    let t = l["data"].as_str().context("there is no data")?;
    let raw = base64::engine::general_purpose::STANDARD.decode(t.trim()).context("the data is damaged")?;
    let mut out = vec![];
    match l["compression"].as_str().unwrap_or_default() {
        "" => out = raw,
        "zlib" => drop(flate2::read::ZlibDecoder::new(&raw[..]).read_to_end(&mut out)?),
        "gzip" => drop(flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut out)?),
        o => bail!("compression '{o}' cannot be read, choose CSV or zlib in the properties of the map"),
    }
    Ok(out.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}
fn set(
    name: &str,
    file: &str,
    s: &Value,
    read: &dyn Fn(&str) -> Result<Vec<u8>>,
    files: &mut Vec<String>,
) -> Result<TileSet> {
    let size = int(&s["tilewidth"]);
    ensure!(size > 0 && int(&s["tileheight"]) == size, "tiles have to be square");
    ensure!(int(&s["margin"]) == 0 && int(&s["spacing"]) == 0, "margin and spacing have to be 0");
    let image = join(file, s["image"].as_str().context("only tile sets made from one picture can be used")?);
    let color = Paper::read(&read(&image)?).with_context(|| image.clone())?;
    // Neben `cave.png` dürfen `cave_normal.png` und `cave_glow.png` liegen
    let more = |what: &str| {
        let f = image.replace(".png", &format!("_{what}.png"));
        read(&f).ok().and_then(|b| Paper::read(&b).ok()).map(|p| (f, p))
    };
    let (normal, glow) = (more("normal"), more("glow"));
    files.push(image.clone());
    files.extend([&normal, &glow].into_iter().flatten().map(|m| m.0.clone()));
    let columns = (color.w / size).max(1);
    let count = columns * (color.h / size);
    let mut d = SetDesc { size, ..Default::default() };
    // Namen in der Reihenfolge der Nummern, denn so stehen sie nachher in der Liste
    let label = |i: u32| format!("{i:05}");
    for i in 0..count {
        d.tile.insert(label(i), TileDesc { at: [i % columns, i / columns], ..Default::default() });
    }
    for t in s["tiles"].as_array().into_iter().flatten() {
        let i = int(&t["id"]);
        let Some(e) = d.tile.get_mut(&label(i)) else { continue };
        let word = |k: &str| property(t, k).map(|v| v.as_str().map_or_else(|| v.to_string(), String::from));
        e.solid = super::Shape::parse(&word("solid").unwrap_or_default()).with_context(|| format!("tile {i}"))?;
        e.one_way = word("one_way").as_deref() == Some("true");
        e.tags = word("tags")
            .map(|t| t.split([' ', ',']).filter(|t| !t.is_empty()).map(String::from).collect())
            .unwrap_or_default();
        if let Some(a) = t["animation"].as_array().filter(|a| a.len() > 1) {
            let step = int(&a[1]["tileid"]) as i64 - i as i64;
            let even = a.iter().enumerate().all(|(k, f)| int(&f["tileid"]) as i64 == i as i64 + step * k as i64);
            ensure!(even && step > 0, "tile {i}: the pictures of an animation have to lie in one row, in order");
            (e.frames, e.step) = (a.len() as u32, [step as u32 % columns, step as u32 / columns]);
            e.speed = 1000.0 / int(&a[0]["duration"]).max(1) as f32;
        }
    }
    TileSet::build(name, &d, [Some(color), normal.map(|n| n.1), glow.map(|g| g.1)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{Shape, solids};
    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbaImage::new(w, h).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }
    #[test]
    fn a_small_map_with_an_object() {
        let map = r#"{"orientation":"orthogonal","infinite":false,"width":2,"height":2,"tilewidth":16,"tileheight":16,
            "tilesets":[{"firstgid":1,"source":"../tiles/a.tsj"}],"layers":[
            {"type":"tilelayer","name":"main","data":[0,2147483650,1,1]},
            {"type":"objectgroup","name":"o","objects":[{"class":"coin","name":"c","x":16,"y":0,"width":16,"height":16}]}]}"#;
        let set = r#"{"name":"a","image":"a.png","tilewidth":16,"tileheight":16,"tiles":[
            {"id":0,"properties":[{"name":"solid","value":true}]},{"id":1,"properties":[{"name":"solid","value":"/"}]}]}"#;
        let read = |n: &str| match n {
            "maps/m.tmj" => Ok(map.as_bytes().to_vec()),
            "tiles/a.tsj" => Ok(set.as_bytes().to_vec()),
            "tiles/a.png" => Ok(png(32, 16)),
            o => bail!("{o}"),
        };
        let t = Tiled::load("maps/m.tmj", Vec2::ZERO, 16.0, read).unwrap();
        let m = &t.layers[0].map;
        assert_eq!(m.solid(0, 0), Some((Shape::Full, false)));
        // Gespiegelt aufgestellt: Die Schräge fällt nach rechts
        assert_eq!(m.solid(1, 1), Some((Shape::Slope(1.0, 0.0), false)));
        assert_eq!((solids(m).len(), t.things[0].pos), (2, Vec2::new(1.5, 1.0)));
        assert_eq!(t.files, ["maps/m.tmj", "tiles/a.tsj", "tiles/a.png"]);
    }
}
