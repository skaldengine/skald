//! `tiles/<name>.toml`: ein Satz Kacheln.
use super::{
    Auto, DecoDesc, Fill, RuleDesc, Shape, Tile,
    press::{Press, glue},
};
use crate::{Atlas, Paper, Relief};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SetDesc {
    pub image: String,
    pub normal: String,
    pub glow: String,
    pub relief: Option<Relief>,
    /// Kantenlänge einer Kachel in Punkten
    pub size: u32,
    /// Punkte je Meter, ohne Angabe wie die Szene
    pub texels: Option<f32>,
    pub tile: BTreeMap<String, TileDesc>,
}
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct TileDesc {
    /// Zeichen in den Zeilen einer Karte
    pub key: String,
    /// Spalte und Reihe im Bogen, bei `auto` die linke obere Ecke des Blocks
    pub at: [u32; 2],
    /// Weitere Bilder zur Auswahl, nur ohne `auto`
    pub or: Vec<[u32; 2]>,
    pub auto: Auto,
    pub fill: Option<Fill>,
    pub rule: Vec<RuleDesc>,
    pub deco: Vec<DecoDesc>,
    /// Andere Kacheln, die beim Zusammenfügen als dieselbe zählen. "*" = jede
    pub joins: Vec<String>,
    pub solid: Shape,
    /// Boden, durch den man von unten springen kann
    pub one_way: bool,
    pub shadow: Option<bool>,
    /// Bilder einer Bewegung, jedes `step` Kacheln neben dem vorigen
    pub frames: u32,
    pub speed: f32,
    pub step: [u32; 2],
    pub tags: Vec<String>,
}
impl Default for TileDesc {
    fn default() -> Self {
        Self {
            key: String::new(),
            at: [0; 2],
            or: vec![],
            auto: Auto::None,
            fill: None,
            rule: vec![],
            deco: vec![],
            joins: vec![],
            solid: Shape::None,
            one_way: false,
            shadow: None,
            frames: 1,
            speed: 6.0,
            step: [1, 0],
            tags: vec![],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TileSet {
    pub name: String,
    pub atlas: Atlas,
    pub tiles: Vec<Tile>,
    pub size: u32,
    pub texels: Option<f32>,
    pub files: Vec<String>,
}

impl TileSet {
    pub fn load(name: &str, read: impl Fn(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let file = format!("tiles/{name}.toml");
        let dir = name.rsplit_once('/').map_or("tiles".to_string(), |(d, _)| format!("tiles/{d}"));
        let text = String::from_utf8(read(&file)?).with_context(|| file.clone())?;
        let d: SetDesc = toml::from_str(&text).with_context(|| format!("error in {file}"))?;
        let mut files = vec![file.clone()];
        let own = name.rsplit('/').next().unwrap_or(name).to_string();
        let mut paper = |n: &str| -> Result<Option<Paper>> {
            if n.is_empty() {
                return Ok(None);
            }
            let f = format!("{dir}/{n}.png");
            let p = read(&f).and_then(|b| Paper::read(&b)).with_context(|| format!("{file}: {f}"))?;
            files.push(f);
            Ok(Some(p))
        };
        let src = [paper(if d.image.is_empty() { &own } else { &d.image })?, paper(&d.normal)?, paper(&d.glow)?];
        let mut s = Self::build(name, &d, src).with_context(|| file)?;
        s.files = files;
        Ok(s)
    }
    pub fn build(name: &str, d: &SetDesc, mut src: [Option<Paper>; 3]) -> Result<Self> {
        ensure!(d.size >= 2 && d.size.is_multiple_of(2), "size is the edge of a tile in points and has to be even");
        let c = src[0].as_ref().context("the picture is missing")?;
        let whole = [0, 0, c.w, c.h];
        if let (None, Some(r)) = (&src[1], &d.relief) {
            src[1] = Some(r.normal(src[0].as_ref().unwrap(), &[whole]));
        }
        let mut p = Press { src: &src, out: vec![], size: d.size };
        let names: Vec<&String> = d.tile.keys().collect();
        let mut tiles = vec![];
        for (n, t) in &d.tile {
            tiles.push(Tile::new(n, t, &names, &mut p).with_context(|| format!("[tile.{n}]"))?);
        }
        for (i, t) in tiles.iter().enumerate() {
            if let Some(o) = tiles[..i].iter().find(|o| o.key.is_some() && o.key == t.key) {
                anyhow::bail!("[tile.{}] and [tile.{}] have the same key", o.name, t.name);
            }
        }
        Ok(Self { name: name.into(), atlas: glue(p.out, d.size), tiles, size: d.size, texels: d.texels, files: vec![] })
    }
    pub fn find(&self, name: &str) -> Option<u16> {
        self.tiles.iter().position(|t| t.name == name).map(|i| i as u16)
    }
    pub fn by_key(&self, key: char) -> Option<u16> {
        self.tiles.iter().position(|t| t.key == Some(key)).map(|i| i as u16)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_set_from_text() {
        let d: SetDesc = toml::from_str(
            "size = 8\n[tile.rock]\nkey = '#'\nauto = 'blob'\nsolid = true\nfill = { at = [2, 0], size = [2, 1] }\n\
             [tile.lava]\nkey = '~'\nat = [2, 1]\nframes = 2\nspeed = 1\n",
        )
        .unwrap();
        let s = TileSet::build("a", &d, [Some(Paper::new(32, 24)), None, None]).unwrap();
        // Zwei Bilder Lava, 47 Fälle und zwei zum Füllen
        assert_eq!(s.atlas.cells.len(), 2 + 47 + 2);
        let lava = &s.tiles[s.by_key('~').unwrap() as usize];
        assert_eq!([lava.cell(0, 0, 0, 0.5), lava.cell(0, 0, 0, 1.5)], [0, 1]);
        let rock = &s.tiles[s.find("rock").unwrap() as usize];
        assert_eq!([rock.cell(0, 0, 255, 0.0), rock.cell(1, 5, 255, 0.0)], [49, 50]);
        assert_eq!(rock.cell(0, 0, 0, 0.0), 2);
    }
    #[test]
    fn mistakes_name_the_tile() {
        let d: SetDesc = toml::from_str("size = 8\n[tile.a]\nat = [9, 0]").unwrap();
        let e = TileSet::build("a", &d, [Some(Paper::new(8, 8)), None, None]).unwrap_err();
        assert!(format!("{e:#}").contains("[tile.a]: column 9 row 0 lies outside"), "{e:#}");
    }
}
