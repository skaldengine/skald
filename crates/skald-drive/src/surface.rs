//! Worauf ein Rad rollt: Haftung, Weichheit und Rauheit der Beläge, und die Frage nach dem Boden.
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Surface {
    /// Reibung, trockener Asphalt = 1
    pub grip: f32,
    /// 0 = fest, 1 = lose: Reifen graben sich ein und halten am besten, wenn sie stärker rutschen
    pub loose: f32,
    /// Widerstand beim Rollen als Anteil der Last
    pub drag: f32,
    /// Höhe der Unebenheiten in Metern und ihre Länge
    pub rough: f32,
    pub wave: f32,
    /// Staub oder Brocken, die Räder aufwerfen, 0 bis 1
    pub dust: f32,
    pub color: [f32; 3],
    /// Wie dunkel ein rutschender Reifen darauf malt, 0 bis 1
    pub mark: f32,
    /// Anteil der Haftung, der bei Nässe noch dazu verloren geht (Farbe, Holz, Metall)
    pub slick: f32,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            grip: 1.0,
            loose: 0.0,
            drag: 0.0,
            rough: 0.0012,
            wave: 1.3,
            dust: 0.0,
            color: [0.3, 0.28, 0.25],
            mark: 1.0,
            slick: 0.0,
        }
    }
}

/// Alle Beläge nach Namen. Räder und Strecken merken sich ihre Nummer
#[derive(Clone, Debug)]
pub struct Surfaces {
    names: Vec<String>,
    all: Vec<Surface>,
}
const TEXT: &str = include_str!("../presets/surfaces.toml");

impl Default for Surfaces {
    fn default() -> Self {
        Self::parse("").expect("built-in surfaces")
    }
}
impl Surfaces {
    /// Eingebaute und die aus `surfaces.toml` eines Spiels
    pub fn parse(own: &str) -> Result<Self> {
        let mut all: toml::Table = TEXT.parse()?;
        crate::desc::merge(&mut all, own.parse().context("surfaces.toml")?);
        let all: BTreeMap<String, Surface> = toml::Value::Table(all).try_into().context("surfaces.toml")?;
        ensure!(all.len() < 256, "surfaces.toml: at most 255 surfaces");
        // `asphalt` ist die 0: Wer nichts sagt, fährt darauf
        let (mut names, mut list) = (vec![], vec![]);
        for first in [true, false] {
            for (n, s) in all.iter().filter(|s| (s.0 == "asphalt") == first) {
                names.push(n.clone());
                list.push(s.clone());
            }
        }
        Ok(Self { names, all: list })
    }
    pub fn find(&self, name: &str) -> Option<u8> {
        self.names.iter().position(|n| n == name).map(|i| i as u8)
    }
    pub fn need(&self, name: &str) -> Result<u8> {
        self.find(name).with_context(|| format!("surface '{name}' does not exist. Allowed: {}", self.names.join(", ")))
    }
    pub fn get(&self, i: u8) -> &Surface {
        self.all.get(i as usize).unwrap_or(&self.all[0])
    }
    pub fn name(&self, i: u8) -> &str {
        self.names.get(i as usize).map_or("asphalt", |n| n)
    }
}

/// Was ein Strahl vom Rad nach unten trifft
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub dist: f32,
    pub normal: Vec3,
    pub surface: u8,
    /// Faktor auf die Haftung des Belags, 1 = wie er in der Liste steht
    pub grip: f32,
    /// 0 trocken, 1 nass, darüber steht Wasser in Millimetern minus 1
    pub wet: f32,
    /// Glatt genug für eine einzige Probe je Rad
    pub even: bool,
    /// Wem die Fläche gehört, 0 = Boden, und wie schnell sie sich bewegt
    pub who: u32,
    pub vel: Vec3,
}
/// Der Boden, wie ihn Räder und Karosserie ertasten
pub trait Ground {
    /// `dir` ist auf 1 gebracht. Was über `from` liegt, zählt nicht
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot>;
}
/// Ebene in Höhe 0, für Prüfungen
pub struct Flat {
    pub surface: u8,
    pub wet: f32,
}
impl Ground for Flat {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let dist = -from.y / dir.y;
        (dir.y < 0.0 && (0.0..max).contains(&dist)).then_some(Spot {
            dist,
            normal: Vec3::Y,
            surface: self.surface,
            grip: 1.0,
            wet: self.wet,
            even: true,
            who: 0,
            vel: Vec3::ZERO,
        })
    }
}

/// Unebenheit an einer Stelle, −1 bis 1: immer dieselbe, ohne gespeicherte Karte
pub fn bumps(x: f32, z: f32) -> f32 {
    let dice = |i: i32, j: i32| {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77);
        h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
        ((h ^ h >> 15) & 0xffff) as f32 / 32767.5 - 1.0
    };
    let layer = |x: f32, z: f32| {
        let (i, j) = (x.floor(), z.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (u, v) = (s(x - i), s(z - j));
        let (i, j) = (i as i32, j as i32);
        let (a, b) = (dice(i, j) * (1.0 - u) + dice(i + 1, j) * u, dice(i, j + 1) * (1.0 - u) + dice(i + 1, j + 1) * u);
        a * (1.0 - v) + b * v
    };
    layer(x, z) * 0.68 + layer(x * 2.7 + 31.0, z * 2.7 - 7.0) * 0.32
}
