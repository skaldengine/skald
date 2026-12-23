//! `tracks/<name>.toml`: Punkte einer Straße und was an ihr steht.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    Right,
    Both,
}
impl Side {
    /// 0 links, 1 rechts
    pub fn has(self, side: usize) -> bool {
        matches!((self, side), (Self::Both, _) | (Self::Left, 0) | (Self::Right, 1))
    }
    pub(super) fn swap(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Both => Self::Both,
        }
    }
}
/// Meter entlang der Strecke oder `"auto"`
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum From {
    At(f32),
    Word(String),
}
impl Default for From {
    fn default() -> Self {
        Self::At(0.0)
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KerbKind {
    Flat,
    Ridges,
    Sausage,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct KerbDesc {
    pub from: From,
    pub to: f32,
    pub side: Side,
    pub width: f32,
    pub height: f32,
    pub kind: KerbKind,
    /// Länge eines Farbfelds, m
    pub step: f32,
}
impl Default for KerbDesc {
    fn default() -> Self {
        let (width, height) = (1.0, 0.04);
        Self { from: From::default(), to: 0.0, side: Side::Both, width, height, kind: KerbKind::Ridges, step: 1.5 }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WallKind {
    Rail,
    Concrete,
    Tyres,
    Fence,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WallDesc {
    pub from: f32,
    pub to: f32,
    pub side: Side,
    /// Abstand vom Rand der Straße
    pub gap: f32,
    pub kind: WallKind,
    pub height: Option<f32>,
}
impl Default for WallDesc {
    fn default() -> Self {
        Self { from: 0.0, to: 0.0, side: Side::Both, gap: 4.0, kind: WallKind::Rail, height: None }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PatchDesc {
    pub from: f32,
    pub to: f32,
    pub side: Side,
    pub width: f32,
    pub gap: f32,
    pub surface: String,
}
impl Default for PatchDesc {
    fn default() -> Self {
        Self { from: 0.0, to: 0.0, side: Side::Both, width: 8.0, gap: 0.0, surface: "gravel".into() }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct GridDesc {
    pub slots: u32,
    pub gap: f32,
    pub lanes: u32,
}
impl Default for GridDesc {
    fn default() -> Self {
        Self { slots: 12, gap: 8.0, lanes: 2 }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Middle {
    None,
    Dashed,
    Solid,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LinesDesc {
    pub edge: f32,
    pub middle: Middle,
    pub rubber: f32,
}
impl Default for LinesDesc {
    fn default() -> Self {
        Self { edge: 0.12, middle: Middle::None, rubber: 0.7 }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Sectors {
    Count(u32),
    At(Vec<f32>),
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct TrackDesc {
    pub title: String,
    /// Land und Straße darin, der die Strecke folgt. Punkte, Breite und Neigung kommen von ihr, und der Boden des
    /// Landes trägt und zeigt sie
    pub land: String,
    pub spline: String,
    pub closed: bool,
    pub width: f32,
    pub points: String,
    pub columns: String,
    pub surface: String,
    pub verge: String,
    pub shoulder: f32,
    pub blend: f32,
    /// Höhenkarte, auf der die Strecke liegt. Ohne sie die des Spiels
    pub height: Option<String>,
    pub start: f32,
    /// Nur bei einer Etappe: so viele Meter vor dem Ende der Straße liegt das Ziel, der Rest ist Auslauf
    pub finish: f32,
    pub reverse: bool,
    pub sectors: Sectors,
    pub grid: GridDesc,
    pub lines: LinesDesc,
    pub kerb: Vec<KerbDesc>,
    pub wall: Vec<WallDesc>,
    pub patch: Vec<PatchDesc>,
    pub pit: Option<super::pit::PitDesc>,
    pub materials: BTreeMap<String, String>,
}
impl Default for TrackDesc {
    fn default() -> Self {
        Self {
            title: String::new(),
            land: String::new(),
            spline: String::new(),
            closed: true,
            width: 10.0,
            points: String::new(),
            columns: "x z y width bank".into(),
            surface: "asphalt".into(),
            verge: "grass".into(),
            shoulder: 2.5,
            blend: 20.0,
            height: None,
            start: 0.0,
            finish: 0.0,
            reverse: false,
            sectors: Sectors::Count(3),
            grid: GridDesc::default(),
            lines: LinesDesc::default(),
            kerb: vec![],
            wall: vec![],
            patch: vec![],
            pit: None,
            materials: BTreeMap::new(),
        }
    }
}
/// Ein Punkt der Mittellinie. Ohne `y` liegt er auf dem Gelände
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knot {
    pub x: f32,
    pub z: f32,
    pub y: Option<f32>,
    pub width: f32,
    /// Grad, positiv: rechts tiefer
    pub bank: f32,
}
pub const SLOTS: [&str; 9] = ["road", "line", "kerb_a", "kerb_b", "verge", "rail", "concrete", "tyres", "fence"];

impl TrackDesc {
    pub fn parse(text: &str) -> Result<Self> {
        let d: Self = toml::from_str(text)?;
        crate::desc::finite(&text.parse::<toml::Table>()?)?;
        d.check()?;
        if let Some(m) =
            d.materials.keys().find(|m| !SLOTS.contains(&m.as_str()) && d.patch.iter().all(|p| p.surface != **m))
        {
            bail!("materials.{m} does not exist. Allowed: {} and the surface of a [[patch]]", SLOTS.join(", "));
        }
        for k in &d.kerb {
            if let From::Word(w) = &k.from {
                ensure!(w == "auto", "kerb.from is a number of metres or \"auto\", not \"{w}\"");
            }
        }
        d.pit.iter().try_for_each(|p| p.check())?;
        if d.on_land() {
            ensure!(!d.spline.is_empty(), "land = \"{}\" also needs spline, the name of a road in it", d.land);
            let own = !d.points.is_empty() || !d.kerb.is_empty() || !d.wall.is_empty() || !d.patch.is_empty();
            ensure!(
                !own,
                "a track on a land takes its road from there: remove points, [[kerb]], [[wall]] and [[patch]]"
            );
            return Ok(d);
        }
        ensure!(d.spline.is_empty(), "spline also needs land, the file in lands/ it is in");
        let knots = d.knots()?;
        let n = knots.len();
        d.check_points(&knots)?;
        let least = if d.closed { 3 } else { 2 };
        ensure!(n >= least, "points: a lap needs at least 3 points and a stage 2, this one has {n}");
        Ok(d)
    }
    /// Folgt sie einer Straße, die ein Land gebaut hat?
    pub fn on_land(&self) -> bool {
        !self.land.is_empty()
    }
    pub fn knots(&self) -> Result<Vec<Knot>> {
        let columns: Vec<&str> = self.columns.split_whitespace().collect();
        const KNOWN: [&str; 5] = ["x", "z", "y", "width", "bank"];
        if let Some(c) = columns.iter().find(|c| !KNOWN.contains(c)) {
            bail!("columns: '{c}' does not exist. Allowed: {}", KNOWN.join(", "));
        }
        ensure!(columns.contains(&"x") && columns.contains(&"z"), "columns needs at least x and z");
        let mut out = vec![];
        for (n, line) in self.points.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut k = Knot { x: 0.0, z: 0.0, y: None, width: self.width, bank: 0.0 };
            let words: Vec<&str> = line.split_whitespace().collect();
            ensure!(words.len() <= columns.len(), "points, line {}: more values than columns", n + 1);
            for (c, w) in columns.iter().zip(&words) {
                if *w == "~" {
                    continue;
                }
                let v: f32 = w
                    .parse()
                    .ok()
                    .filter(|v: &f32| v.is_finite())
                    .with_context(|| format!("points, line {}: '{w}' is not a number", n + 1))?;
                match *c {
                    "x" => k.x = v,
                    "z" => k.z = v,
                    "y" => k.y = Some(v),
                    "width" => k.width = v,
                    _ => k.bank = v,
                }
            }
            out.push(k);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_track_on_a_land_brings_no_road() {
        let d = TrackDesc::parse("land = 'valley'\nspline = 'main road'").unwrap();
        assert!(d.on_land() && d.points.is_empty());
        for bad in ["land = 'valley'", "spline = 'x'", "land = 'v'\nspline = 'x'\n[[wall]]\nto = 9"] {
            assert!(TrackDesc::parse(bad).is_err(), "{bad}");
        }
    }
}
