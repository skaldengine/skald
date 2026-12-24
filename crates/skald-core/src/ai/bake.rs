//! Kacheln bauen, auf welchem Thread auch immer: Abzug der Welt nehmen, Zutaten sammeln, nachsehen, ob es das Ergebnis
//! schon gibt.
use crate::{assets::Height, phys::Rock, world::Grove};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_nav::{Body, Key, Mark, Raster, Shape, Site, Tile};
use skald_render::{WaterDesc, WaterSet};
use std::{collections::BTreeMap, sync::Arc};

/// Früher gebaute Kacheln nach ihrem Inhalt
pub(super) type Store = BTreeMap<u128, Arc<Tile>>;

/// Abzug der Welt, aus dem Kacheln entstehen
#[derive(Clone)]
pub(super) struct Quarry {
    pub rocks: Vec<Rock>,
    pub height: Option<Arc<Height>>,
    pub water: Arc<WaterSet>,
    /// Bäume, Felsen und Wasser einer Landschaft, auch wo gerade niemand ist
    pub grove: Option<Grove>,
    pub marks: Arc<Vec<Mark>>,
    pub bodies: Arc<Vec<Body>>,
    pub raster: Raster,
    pub store: Arc<Store>,
}
/// Auftrag: Netz, Kachel und der Inhalt, den sie bisher hatte
pub(super) type Want = (usize, (i32, i32), u128);
/// Fertig: Netz, Inhalt, Kachel. Fehlt sie, hat sich nichts geändert.
pub(super) type Made = (usize, u128, Option<Arc<Tile>>);

impl Quarry {
    pub fn make(&self, (net, at, had): Want) -> Made {
        let b = &self.bodies[net];
        let (size, rim) = (self.raster.size(), skald_nav::rim(b, &self.raster));
        let low = Vec3::new(at.0 as f32 * size - rim, f32::MIN, at.1 as f32 * size - rim);
        let high = Vec3::new(low.x + size + 2.0 * rim, f32::MAX, low.z + size + 2.0 * rim);
        let grown = self.grove.as_ref().map_or(vec![], |g| g.rocks(low.xz(), high.xz()));
        let shapes: Vec<Shape> = self
            .rocks
            .iter()
            .chain(&grown)
            .filter(|r| r.low.x <= high.x && r.high.x >= low.x && r.low.z <= high.z && r.high.z >= low.z)
            .map(|r| {
                let mut tris = vec![];
                // Eine Kugel um den Ursprung hat keine unendlichen Ecken, der Quader schon
                r.tris(low.with_y(r.low.y - 1.0), high.with_y(r.high.y + 1.0), &mut tris);
                Shape { tris }
            })
            .collect();
        let over = |m: &&Mark| {
            let (x, z) = (m.ring.iter().map(|p| p.x), m.ring.iter().map(|p| p.y));
            let within = |i: &mut dyn Iterator<Item = f32>, a: f32, b: f32| {
                let (lo, hi) = i.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
                lo <= b && hi >= a
            };
            within(&mut { x }, low.x, high.x) && within(&mut { z }, low.z, high.z)
        };
        let marks: Vec<Mark> = self.marks.iter().filter(over).cloned().collect();
        let key = self.key(b, at, &shapes, &marks, (low, high));
        if key == had {
            return (net, key, None);
        }
        let build = || {
            let h = self.height.as_deref();
            let land = |x: f32, z: f32| {
                let at = h.map_or((0.0, 1.0), |h| (h.at(x, z), h.normal(x, z).y));
                (at.0 > -9e4).then_some(at)
            };
            let hollow = |p: Vec3| self.grove.as_ref().is_some_and(|g| g.country.gap(p));
            let water = |x: f32, z: f32| self.wet(x, z);
            let site = Site { shapes: &shapes, land: &land, hollow: &hollow, water: &water, marks: &marks };
            Arc::new(skald_nav::build(&site, b, &self.raster, at))
        };
        (net, key, Some(self.store.get(&key).cloned().unwrap_or_else(build)))
    }
    /// Das Wasser einer Landschaft liegt nur um die Kamera, das Netz braucht es überall
    fn wet(&self, x: f32, z: f32) -> Option<f32> {
        let land = self.grove.as_ref().and_then(|g| g.country.land.water(Vec2::new(x, z)));
        // Die Karte kennt es auch, mit etwas breiterem Ufer und nur bei der Kamera: Davon darf keine Kachel abhängen
        let own = |w: &&WaterDesc| self.grove.is_some() && w.land;
        let scene = || {
            let level = self.water.at(x, z)?.y;
            let who = self.water.who_at(Vec3::new(x, 0.0, z));
            self.water.list.get(who).filter(|w| !own(w)).map(|_| level)
        };
        land.or_else(scene)
    }
    fn key(&self, b: &Body, at: (i32, i32), shapes: &[Shape], marks: &[Mark], (low, high): (Vec3, Vec3)) -> u128 {
        let mut k = Key::new(b, &self.raster, at);
        shapes.iter().for_each(|s| k.bytes(bytemuck::cast_slice(&s.tris)));
        marks.iter().for_each(|m| k.mark(m));
        let grid = |step: f32| {
            let n = ((high.x - low.x) / step).ceil() as i32;
            (0..=n).flat_map(move |i| (0..=n).map(move |j| (low.x + i as f32 * step, low.z + j as f32 * step)))
        };
        if let Some(h) = &self.height {
            grid(0.45).for_each(|(x, z)| k.num(h.at(x, z)));
        }
        if !self.water.list.is_empty() || self.grove.is_some() {
            grid(1.0).for_each(|(x, z)| k.num(self.wet(x, z).unwrap_or(f32::MIN)));
        }
        k.done()
    }
}
