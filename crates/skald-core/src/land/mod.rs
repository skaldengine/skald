//! Landschaften aus `lands/`: laden, aufheben, in Szenen stellen. Was ein Land ist, weiß `skald-land`.
mod furnish;
mod keep;
mod model;
mod open;
mod waters;

pub use model::Part;
pub use open::Lands;
pub use waters::{REACH, Waters};

use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Carpet, Dug, Flora, Land, Shell, Use};
use skald_scene::Soil;
use std::sync::Arc;

/// Name des Materials für einen Boden
pub fn material(land: &str, ground: &str) -> String {
    format!("land_{land}_{ground}")
}
/// Ein Land, wie es alle benutzen: Boden, Bewuchs, Straßen, Höhlen
pub struct Country {
    pub name: String,
    pub land: Arc<Land>,
    pub flora: Arc<Flora>,
    /// Straßen, Brücken, Mauern und Höhlen als Modelle
    pub parts: Vec<Part>,
    /// Netze der Höhlen und Überhänge in Weltkoordinaten
    pub shells: Arc<Vec<Shell>>,
    pub waters: Waters,
    /// Höhen für Füße
    near: Carpet,
    /// Höhen für alles, was weiter weg geschieht
    wide: Carpet,
    hollow: bool,
}
/// Abstand der Punkte, wo es auf Zentimeter nicht ankommt
const WIDE: f32 = 1.0;

/// Für `Height`, das nichts von Ländern weiß
impl Soil for Country {
    fn at(&self, p: Vec2) -> f32 {
        Self::at(self, p)
    }
    fn normal(&self, p: Vec2) -> Vec3 {
        Self::normal(self, p)
    }
    fn wide(&self, p: Vec2) -> f32 {
        Self::wide(self, p)
    }
    fn gap(&self, p: Vec3) -> bool {
        Self::gap(self, p)
    }
    fn open(&self, p: Vec2) -> bool {
        Self::open(self, p)
    }
    fn size(&self) -> (f32, usize) {
        let d = &self.land.desc;
        (d.size, (d.size / d.grid()) as usize + 1)
    }
}
impl Country {
    fn new(name: &str, land: Land, flora: Flora, parts: Vec<Part>, shells: Vec<Shell>, waters: Waters) -> Self {
        Self {
            waters,
            name: name.into(),
            near: Carpet::new(land.desc.cell),
            wide: Carpet::new(land.desc.cell.max(WIDE)),
            hollow: land.volumes.iter().any(|v| v.hollow()),
            land: Arc::new(land),
            flora: Arc::new(flora),
            parts,
            shells: Arc::new(shells),
        }
    }
    pub fn at(&self, p: Vec2) -> f32 {
        self.near.at(&self.land, p)
    }
    pub fn normal(&self, p: Vec2) -> Vec3 {
        self.near.normal(&self.land, p)
    }
    /// Auf einen Meter genau, dafür auch weit herum schnell
    pub fn wide(&self, p: Vec2) -> f32 {
        self.wide.at(&self.land, p)
    }
    /// Einmal gefragt und nie wieder: ohne sich etwas zu merken
    pub fn once(&self, p: Vec2) -> f32 {
        self.land.height(p, WIDE, Use::Walk)
    }
    /// Ist hier Luft, obwohl der Boden höher liegt? Dann ist man in einer Höhle
    pub fn gap(&self, p: Vec3) -> bool {
        self.hollow && self.land.volumes.iter().any(|v| v.opens(p))
    }
    /// Trägt der Boden hier nicht, weil ein Eingang in ihm ist?
    pub fn open(&self, p: Vec2) -> bool {
        self.hollow && self.gap(Vec3::new(p.x, self.at(p), p.y))
    }
    /// So tief sinkt man hier ein, in Metern
    pub fn soft(&self, p: Vec3, dug: Option<&Dug>) -> f32 {
        let kind = self.land.kind_on(p.xz(), dug);
        self.land.desc.ground.iter().find(|g| g.name == kind).map_or(0.0, |g| g.soft)
    }
    /// So schnell füllen sich Spuren hier wieder, in Metern je Sekunde
    pub fn heal(&self, p: Vec3, dug: Option<&Dug>) -> f32 {
        let kind = self.land.kind_on(p.xz(), dug);
        self.land.desc.ground.iter().find(|g| g.name == kind).map_or(0.0, |g| g.heal / 60.0)
    }
    /// Boden an dieser Stelle, wie ihn das Land nennt
    pub fn kind(&self, p: Vec3) -> &str {
        self.land.kind_at(p.xz())
    }
}
