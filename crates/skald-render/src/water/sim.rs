//! Schlüssel für Wasser, dessen Stand gerechnet wird: Raster, Ränder, Zuläufe, Anfangsstand.
use super::{SEA_SIZE, WaterDesc};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Was am Rand des gerechneten Gebiets geschieht
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    /// Dahinter geht dasselbe Wasser weiter: sein Stand und seine Dünung laufen herein, Wellen laufen hinaus
    Sea,
    /// Nichts kommt hinaus
    Wall,
    /// Wasser läuft über den Rand davon
    Open,
}
/// `sim = { cell = 0.25 }`: Dieses Wasser fließt, füllt Räume und läuft ab
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SimDesc {
    /// Kante einer Zelle in Metern
    pub cell: f32,
    /// Nur dieser Teil des Wassers wird gerechnet: Mitte und Kanten in x und z. Ohne `size` das ganze
    pub center: Option<[f32; 2]>,
    pub size: Option<[f32; 2]>,
    /// Vorgabe: `sea`, wenn nur ein Teil gerechnet wird, sonst `wall`
    pub edge: Option<Edge>,
    /// Reibung am Grund: 0 = Glas, 1 = Kies, 3 = Gestrüpp
    pub rough: f32,
    /// Weiter weg von der Kamera steht das Wasser still
    pub reach: f32,
}
impl Default for SimDesc {
    fn default() -> Self {
        Self { cell: 0.25, center: None, size: None, edge: None, rough: 1.0, reach: 160.0 }
    }
}
impl SimDesc {
    pub fn edge(&self) -> Edge {
        self.edge.unwrap_or(if self.size.is_some() { Edge::Sea } else { Edge::Wall })
    }
}
/// Zulauf oder Abfluss
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SpringDesc {
    pub name: String,
    pub pos: Vec3,
    pub radius: f32,
    /// Kubikmeter je Sekunde, negativ = Abfluss
    pub rate: f32,
    /// Geschwindigkeit, mit der es hereinkommt
    pub vel: Vec3,
}
impl Default for SpringDesc {
    fn default() -> Self {
        Self { name: String::new(), pos: Vec3::ZERO, radius: 0.5, rate: 0.0, vel: Vec3::ZERO }
    }
}
/// Mehr Zellen je Kante gibt es nicht
pub const MOST: usize = 1024;

impl WaterDesc {
    /// Ecke, Zellen je Kante und Kante einer Zelle des gerechneten Gebiets
    pub fn area(&self) -> Option<(Vec2, [usize; 2], f32)> {
        let s = self.sim.as_ref()?;
        let mid = s.center.map_or(Vec2::new(self.pos.x, self.pos.z), Vec2::from);
        let size = Vec2::from(s.size.unwrap_or(self.size));
        let cell = s.cell.max(0.05).max(size.max_element() / MOST as f32);
        let n = (size / cell).ceil().max(Vec2::splat(8.0));
        // Auf ganze Zellen gelegt, damit benachbarte Gebiete zusammenpassen
        let corner = ((mid - n * cell * 0.5) / cell).round() * cell;
        Some((corner, [n.x as usize, n.y as usize], cell))
    }
    /// Ein Meer ohne `size` reicht bis hinter den Horizont
    pub fn whole(&self) -> Self {
        let size = if self.sea.is_some() { self.size.map(|s| if s > 0.0 { s } else { SEA_SIZE }) } else { self.size };
        Self { size, ..self.clone() }
    }
    /// An einen anderen Ort
    pub fn shift(&mut self, by: Vec3) {
        self.pos += by;
        self.path.iter_mut().for_each(|p| (p[0], p[1], p[2]) = (p[0] + by.x, p[1] + by.y, p[2] + by.z));
        self.fill.iter_mut().for_each(|p| *p += by);
        self.springs.iter_mut().for_each(|s| s.pos += by);
        self.top.iter_mut().chain(&mut self.bottom).for_each(|y| *y += by.y);
        if let Some(c) = self.sim.as_mut().and_then(|s| s.center.as_mut()) {
            *c = [c[0] + by.x, c[1] + by.z];
        }
    }
    /// Was an dieser Beschreibung nicht zusammenpasst
    pub fn complaint(&self) -> Option<&'static str> {
        let flat = self.path.is_empty();
        if !(self.path.len() >= 2 || flat && (self.sea.is_some() || self.size[0] > 0.0 && self.size[1] > 0.0)) {
            return Some("needs either a path with at least two points [x, y, z, width] or a size");
        }
        if !flat && (self.sim.is_some() || self.swell.is_some() || !self.fill.is_empty() || !self.springs.is_empty()) {
            return Some("has a path. sim, swell, fill and springs only work for water with pos and size");
        }
        if !flat && self.sea.is_some() {
            return Some("has a path. sea only works for water with pos");
        }
        if self.sim.is_none() && !(self.fill.is_empty() && self.springs.is_empty()) {
            return Some("has fill or springs, they only work together with sim");
        }
        (self.volume != 0.0 && flat).then_some("has a volume, which only works for a river with a path. Use springs")
    }
}
