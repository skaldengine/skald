//! `[[layer]]`: eine Schicht der Form. Jede Art benutzt einen Teil der Schlüssel, die anderen meldet [`LayerDesc::check`].
use super::{
    Where,
    rows::{Columns, parse},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayerKind {
    Tilt,
    Hills,
    Mountains,
    Rough,
    Peak,
    Plateau,
    Valley,
    Terraces,
    Cliff,
    SeaFloor,
    Image,
    Erosion,
    Slump,
    Smooth,
    River,
    Lake,
    Strokes,
}
impl LayerKind {
    /// Braucht das ganze Land auf einmal und rechnet deshalb auf dem Raster
    pub fn whole(self) -> bool {
        matches!(self, Self::Erosion | Self::Slump | Self::Smooth | Self::River | Self::Lake)
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    #[default]
    Add,
    Set,
    Max,
    Min,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum StrokeMode {
    #[default]
    Raise,
    Flatten,
    Smooth,
    Paint,
    Plants,
}
/// Eine Zahl oder zwei
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Span {
    One(f32),
    Two([f32; 2]),
}
impl Span {
    pub fn both(self) -> [f32; 2] {
        match self {
            Self::One(a) => [a, a],
            Self::Two(a) => a,
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayerDesc {
    pub kind: LayerKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub off: bool,
    #[serde(default = "one")]
    pub strength: f32,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default, rename = "where")]
    pub place: Where,
    pub seed: Option<u32>,
    pub height: Option<Span>,
    pub size: Option<f32>,
    pub octaves: Option<u32>,
    pub rough: Option<f32>,
    pub sharp: Option<f32>,
    /// Wie oft eine Stufe aussetzt
    pub broken: Option<f32>,
    pub warp: Option<f32>,
    pub at: Option<[f32; 2]>,
    pub radius: Option<f32>,
    #[serde(default)]
    pub area: Vec<[f32; 2]>,
    pub soft: Option<f32>,
    #[serde(default)]
    pub rows: String,
    pub width: Option<Span>,
    pub depth: Option<f32>,
    pub step: Option<f32>,
    #[serde(default)]
    pub file: String,
    pub span: Option<f32>,
    pub amount: Option<f32>,
    pub rock: Option<f32>,
    pub fine: Option<f32>,
    pub angle: Option<f32>,
    /// Fluss
    pub from: Option<[f32; 2]>,
    pub to: Option<[f32; 2]>,
    #[serde(default)]
    pub via: Vec<[f32; 2]>,
    pub valley: Option<f32>,
    pub wind: Option<f32>,
    /// See
    pub level: Option<f32>,
    /// Schlüssel für das `[[water]]`, das entsteht. Diese Kiste kennt sie nicht
    pub water: Option<toml::Table>,
    /// Wie ein Fluss klingt
    #[serde(default)]
    pub sound: String,
    /// Pinsel
    #[serde(default)]
    pub mode: StrokeMode,
    #[serde(default)]
    pub ground: String,
    #[serde(default)]
    pub kinds: Vec<String>,
}
fn one() -> f32 {
    1.0
}
/// Ein Pinselstrich: Ort, Radius, Stärke, Zielhöhe
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub amount: f32,
    pub level: Option<f32>,
}

impl LayerDesc {
    pub fn new(kind: LayerKind) -> Self {
        Self {
            kind,
            name: String::new(),
            off: false,
            strength: 1.0,
            blend: Blend::Add,
            place: Where::default(),
            seed: None,
            height: None,
            size: None,
            octaves: None,
            rough: None,
            sharp: None,
            broken: None,
            warp: None,
            at: None,
            radius: None,
            area: vec![],
            soft: None,
            rows: String::new(),
            width: None,
            depth: None,
            step: None,
            file: String::new(),
            span: None,
            amount: None,
            rock: None,
            fine: None,
            angle: None,
            from: None,
            to: None,
            via: vec![],
            valley: None,
            wind: None,
            level: None,
            water: None,
            sound: String::new(),
            mode: StrokeMode::Raise,
            ground: String::new(),
            kinds: vec![],
        }
    }
    /// Höhe, wo die Art nur eine kennt
    pub fn tall(&self, or: f32) -> f32 {
        self.height.map_or(or, |h| h.both()[1])
    }
    pub fn wide(&self, or: f32) -> f32 {
        self.width.map_or(or, |w| w.both()[0])
    }
    /// Punkte aus `rows` für Täler und Klippen
    pub fn line(&self) -> Result<Vec<[f32; 2]>> {
        let r = parse(&self.rows, "x z", &Columns { known: &["x", "z"], least: 2 })?;
        ensure!(r.len() >= 2, "needs at least two rows");
        Ok(r.iter().map(|r| [r[0].unwrap_or(0.0), r[1].unwrap_or(0.0)]).collect())
    }
    pub fn strokes(&self) -> Result<Vec<Stroke>> {
        let c = Columns { known: &["x", "z", "radius", "amount", "level"], least: 3 };
        let r = parse(&self.rows, "x z radius amount level", &c)?;
        let one = |r: &Vec<Option<f32>>| Stroke {
            x: r[0].unwrap_or(0.0),
            z: r[1].unwrap_or(0.0),
            radius: r[2].unwrap_or(1.0).max(0.01),
            amount: r[3].unwrap_or(1.0),
            level: r[4],
        };
        Ok(r.iter().map(one).collect())
    }
    /// Schlüssel, die diese Art nicht kennt, und solche, die ihr fehlen
    pub fn check(&self) -> Result<()> {
        use LayerKind::*;
        let (uses, needs): (&[&str], &[&str]) = match self.kind {
            Tilt => (&["height", "angle"], &[]),
            Hills => (&["height", "size", "octaves", "rough"], &[]),
            Mountains => (&["height", "size", "octaves", "sharp", "warp"], &[]),
            Rough => (&["height", "size", "octaves", "rough"], &[]),
            Peak => (&["at", "radius", "height", "sharp"], &["at"]),
            Plateau => (&["at", "radius", "area", "height", "soft"], &[]),
            Valley => (&["rows", "width", "depth", "soft"], &["rows"]),
            Terraces => (&["step", "sharp", "broken"], &[]),
            Cliff => (&["rows", "height", "soft"], &["rows"]),
            SeaFloor => (&["width", "depth"], &[]),
            Image => (&["file", "height", "at", "span"], &["file"]),
            Erosion => (&["amount", "rock", "size", "fine"], &[]),
            Slump => (&["angle", "amount"], &[]),
            Smooth => (&["radius"], &[]),
            River => (&["from", "to", "via", "width", "depth", "valley", "wind", "water", "sound"], &["from", "name"]),
            Lake => (&["at", "level", "depth", "radius", "water"], &["at", "name"]),
            Strokes => (&["mode", "rows", "ground", "kinds"], &["rows"]),
        };
        let set = self.given();
        for k in &set {
            ensure!(
                uses.contains(k) || *k == "name",
                "{:?} does not use '{k}'. It knows: {}",
                self.kind,
                uses.join(", ")
            );
        }
        ensure!(self.place.cover.is_none(), "'cover' asks for plants, and they come after the shape of the land");
        for k in needs {
            ensure!(set.contains(k), "{:?} needs '{k}'", self.kind);
        }
        if self.kind == Plateau {
            ensure!(self.at.is_some() || self.area.len() > 2, "Plateau needs 'at' or 'area' with three points");
        }
        if matches!(self.kind, Valley | Cliff) {
            self.line().context("rows")?;
        }
        if self.kind == Strokes {
            self.strokes().context("rows")?;
            ensure!(self.mode != StrokeMode::Paint || !self.ground.is_empty(), "mode = \"paint\" needs 'ground'");
        }
        Ok(())
    }
    fn given(&self) -> Vec<&'static str> {
        [
            ("name", !self.name.is_empty()),
            ("height", self.height.is_some()),
            ("size", self.size.is_some()),
            ("octaves", self.octaves.is_some()),
            ("rough", self.rough.is_some()),
            ("sharp", self.sharp.is_some()),
            ("broken", self.broken.is_some()),
            ("warp", self.warp.is_some()),
            ("at", self.at.is_some()),
            ("radius", self.radius.is_some()),
            ("area", !self.area.is_empty()),
            ("soft", self.soft.is_some()),
            ("rows", !self.rows.trim().is_empty()),
            ("width", self.width.is_some()),
            ("depth", self.depth.is_some()),
            ("step", self.step.is_some()),
            ("file", !self.file.is_empty()),
            ("span", self.span.is_some()),
            ("amount", self.amount.is_some()),
            ("rock", self.rock.is_some()),
            ("fine", self.fine.is_some()),
            ("angle", self.angle.is_some()),
            ("from", self.from.is_some()),
            ("to", self.to.is_some()),
            ("via", !self.via.is_empty()),
            ("valley", self.valley.is_some()),
            ("wind", self.wind.is_some()),
            ("level", self.level.is_some()),
            ("water", self.water.is_some()),
            ("sound", !self.sound.is_empty()),
            ("mode", self.mode != StrokeMode::Raise),
            ("ground", !self.ground.is_empty()),
            ("kinds", !self.kinds.is_empty()),
        ]
        .into_iter()
        .filter_map(|(k, on)| on.then_some(k))
        .collect()
    }
}
