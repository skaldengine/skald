//! `tiles/<name>.toml`: ein Satz Kacheln.
use super::{
    Auto, DecoDesc, Fill, Grid, GridKind, RuleDesc, Shape, Tile,
    press::{Press, glue},
};
use crate::{Atlas, ENDINGS, Paper, Relief, aseprite};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Deserializer, de::Error};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SetDesc {
    pub image: String,
    pub normal: String,
    pub glow: String,
    pub relief: Option<Relief>,
    /// Glanz wie bei Bildern, 0 bis 1
    pub gloss: f32,
    /// Größe eines Bildes in Punkten: eine Kantenlänge oder Breite und Höhe
    #[serde(deserialize_with = "size")]
    pub size: [u32; 2],
    pub grid: GridKind,
    /// Breite und Höhe der Zelle, auf der ein Bild steht. Höhere Bilder ragen über sie hinaus
    pub cell: Option<[u32; 2]>,
    /// Sechsecke: Länge der senkrechten Seite, bei `hex_flat` der waagerechten
    pub side: Option<u32>,
    /// So weit liegt das Bild neben seiner Zelle, nach rechts und oben
    pub offset: [i32; 2],
    /// Punkte am Rand des Bogens und zwischen zwei Bildern
    pub margin: u32,
    pub spacing: u32,
    /// Punkte je Meter, ohne Angabe wie die Szene
    pub texels: Option<f32>,
    pub tile: BTreeMap<String, TileDesc>,
}
fn size<'de, D: Deserializer<'de>>(d: D) -> Result<[u32; 2], D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Any {
        One(u32),
        Two([u32; 2]),
    }
    Ok(match Any::deserialize(d).map_err(|_| D::Error::custom("size is one number or [width, height], in points"))? {
        Any::One(s) => [s, s],
        Any::Two(s) => s,
    })
}
impl SetDesc {
    /// Raster in Punkten
    pub fn grid(&self) -> Result<Grid> {
        let [w, h] = self.size;
        let cell = self.cell.unwrap_or(match self.grid {
            GridKind::Iso | GridKind::Stagger => [w, w / 2],
            _ => [w, h],
        });
        ensure!(cell[0] >= 2 && cell[1] >= 2, "cell is the width and height of a tile in points");
        let along = if self.grid == GridKind::HexFlat { cell[0] } else { cell[1] };
        let side = self.side.unwrap_or(along / 2);
        ensure!(self.side.is_none() || self.grid.is_hex(), "side is for the grids hex and hex_flat");
        ensure!(!self.grid.is_hex() || side > 0 && side < along, "side has to be shorter than the tile, {along}");
        Ok(Grid { kind: self.grid, cell: Vec2::from(cell.map(|c| c as f32)), side: side as f32, second: true })
    }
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
    /// Aus Tiled: Spalte und Reihe jedes Bildes der Bewegung, statt `frames` und `step`
    #[serde(skip)]
    pub film: Vec<[u32; 2]>,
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
            film: vec![],
            tags: vec![],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TileSet {
    pub name: String,
    pub atlas: Atlas,
    pub tiles: Vec<Tile>,
    /// Größe eines Bildes in Punkten
    pub size: [u32; 2],
    /// Raster in Punkten
    pub grid: Grid,
    pub offset: [i32; 2],
    pub texels: Option<f32>,
    pub gloss: f32,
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
        let mut more = |n: &str| -> Result<Option<Paper>> {
            if n.is_empty() {
                return Ok(None);
            }
            let f = format!("{dir}/{n}.png");
            let p = read(&f).and_then(|b| Paper::read(&b)).with_context(|| format!("{file}: {f}"))?;
            files.push(f);
            Ok(Some(p))
        };
        let (normal, glow) = (more(&d.normal)?, more(&d.glow)?);
        let stem = format!("{dir}/{}", if d.image.is_empty() { &own } else { &d.image });
        let all = ENDINGS.iter().map(|e| format!("{stem}.{e}"));
        let (f, b) = all.clone().find_map(|f| read(&f).ok().map(|b| (f, b))).with_context(|| {
            let names = all.collect::<Vec<_>>().join(", ");
            format!("{file}: the picture is missing, one of {names}")
        })?;
        // Aus Aseprite kommt alles zusammen, was daneben liegt, geht vor
        let own = aseprite::still(&b).unwrap_or_else(|| Ok([Some(Paper::read(&b)?), None, None]));
        let [color, n, g] = own.with_context(|| format!("{file}: {f}"))?;
        let src = [color, normal.or(n), glow.or(g)];
        files.push(f);
        let mut s = Self::build(name, &d, src).with_context(|| file)?;
        s.files = files;
        Ok(s)
    }
    pub fn build(name: &str, d: &SetDesc, mut src: [Option<Paper>; 3]) -> Result<Self> {
        ensure!(d.size[0] >= 2 && d.size[1] >= 2, "size is missing, the edge of a tile in points");
        let grid = d.grid()?;
        let c = src[0].as_ref().context("the picture is missing")?;
        let whole = [0, 0, c.w, c.h];
        if let (None, Some(r)) = (&src[1], &d.relief) {
            src[1] = Some(r.normal(src[0].as_ref().unwrap(), &[whole]));
        }
        let mut p = Press { src: &src, out: vec![], size: d.size, gaps: [d.margin, d.spacing], kind: d.grid };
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
        let (atlas, size, offset, texels) = (glue(p.out, d.size), d.size, d.offset, d.texels);
        Ok(Self { name: name.into(), atlas, tiles, size, grid, offset, texels, gloss: d.gloss, files: vec![] })
    }
    pub fn find(&self, name: &str) -> Option<u16> {
        self.tiles.iter().position(|t| t.name == name).map(|i| i as u16)
    }
    /// Nummer in einer Karte für das Bild an dieser Stelle des Satzes. Karten aus anderen Programmen nennen auch
    /// Bilder, die es nicht mehr gibt, wenn der Bogen kleiner geworden ist
    pub fn number(&self, i: u32) -> Result<u16> {
        let (n, have) = (u16::try_from(i as u64 + 1).unwrap_or(0), self.tiles.len());
        ensure!(
            n > 0 && n as usize <= have,
            "the map uses picture {i} of the tile set '{}', which has only {have}. Did its picture get smaller?",
            self.name
        );
        Ok(n)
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
    fn without_edges_the_filling_is_everywhere() {
        let d: SetDesc = toml::from_str(
            "size = 8\n[tile.sea]\nkey = '~'\nat = [0, 0]\nfill = { at = [0, 0], size = [2, 1] }\nframes = 2\n\
             step = [2, 0]\nspeed = 1\n",
        )
        .unwrap();
        let s = TileSet::build("a", &d, [Some(Paper::new(32, 8)), None, None]).unwrap();
        let sea = &s.tiles[0];
        assert_eq!([sea.cell(0, 0, 0, 0.0), sea.cell(1, 0, 0, 0.0)], [1, 2]);
        assert_eq!(sea.cell(0, 0, 0, 1.5), 4);
    }
    #[test]
    fn mistakes_name_the_tile() {
        let d: SetDesc = toml::from_str("size = 8\n[tile.a]\nat = [9, 0]").unwrap();
        let e = TileSet::build("a", &d, [Some(Paper::new(8, 8)), None, None]).unwrap_err();
        assert!(format!("{e:#}").contains("[tile.a]: column 9 row 0 lies outside"), "{e:#}");
        let d: SetDesc = toml::from_str("size = 8\n[tile.a]\nfill = { at = [0, 0], size = [0, 1] }").unwrap();
        let e = TileSet::build("a", &d, [Some(Paper::new(8, 8)), None, None]).unwrap_err();
        assert!(format!("{e:#}").contains("fill: size is at least"), "{e:#}");
    }
    #[test]
    fn a_map_cannot_name_a_picture_that_is_gone() {
        let d: SetDesc = toml::from_str("size = 8\n[tile.a]\n[tile.b]\nat = [1, 0]").unwrap();
        let s = TileSet::build("a", &d, [Some(Paper::new(16, 8)), None, None]).unwrap();
        assert_eq!((s.number(0).unwrap(), s.number(1).unwrap()), (1, 2));
        assert!(s.number(2).is_err() && s.number(65536).is_err() && s.number(u32::MAX).is_err());
    }
}
