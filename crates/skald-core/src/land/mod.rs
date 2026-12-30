mod furnish;
mod keep;
mod known;
mod model;
mod open;
mod states;
mod waters;

pub use known::Reads;
pub use model::Part;
pub use open::Lands;
pub use states::Used;
pub use waters::{REACH, Waters};

use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Carpet, Dug, Flora, Land, Shell, Use};
use skald_scene::Soil;
use std::sync::Arc;

pub fn material(land: &str, ground: &str) -> String {
    format!("land_{land}_{ground}")
}
pub struct Country {
    pub name: String,
    pub land: Arc<Land>,
    pub flora: Arc<Flora>,
    pub parts: Vec<Part>,
    pub shells: Arc<Vec<Shell>>,
    pub waters: Waters,
    used: Option<Arc<Used>>,
    near: Carpet,
    wide: Carpet,
    hollow: bool,
}
const WIDE: f32 = 1.0;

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
            used: None,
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
    fn with_plants(&self, land: Land, flora: Flora) -> Self {
        Self {
            name: self.name.clone(),
            near: Carpet::new(land.desc.cell),
            wide: Carpet::new(land.desc.cell.max(WIDE)),
            land: Arc::new(land),
            flora: Arc::new(flora),
            parts: self.parts.clone(),
            shells: self.shells.clone(),
            waters: self.waters.clone(),
            used: self.used.clone(),
            hollow: self.hollow,
        }
    }
    pub(crate) fn has_the_ground_of(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.shells, &o.shells)
    }
    pub fn at(&self, p: Vec2) -> f32 {
        self.near.at(&self.land, p)
    }
    pub fn normal(&self, p: Vec2) -> Vec3 {
        self.near.normal(&self.land, p)
    }
    pub fn wide(&self, p: Vec2) -> f32 {
        self.wide.at(&self.land, p)
    }
    pub fn once(&self, p: Vec2) -> f32 {
        self.land.height(p, WIDE, Use::Walk)
    }
    pub fn gap(&self, p: Vec3) -> bool {
        self.hollow && self.land.volumes.iter().any(|v| v.opens(p))
    }
    pub fn open(&self, p: Vec2) -> bool {
        self.hollow && self.gap(Vec3::new(p.x, self.at(p), p.y))
    }
    pub fn soft(&self, p: Vec3, dug: Option<&Dug>) -> f32 {
        let kind = self.land.kind_on(p.xz(), dug);
        self.land.desc.ground.iter().find(|g| g.name == kind).map_or(0.0, |g| g.soft)
    }
    pub fn heal(&self, p: Vec3, dug: Option<&Dug>) -> f32 {
        let kind = self.land.kind_on(p.xz(), dug);
        self.land.desc.ground.iter().find(|g| g.name == kind).map_or(0.0, |g| g.heal / 60.0)
    }
    pub fn kind(&self, p: Vec3) -> &str {
        self.land.kind_at(p.xz())
    }
}
