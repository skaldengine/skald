//! Eine Landschaft im Spiel: Wasser um die Kamera, Gegenden mit ihrem Wetter, Stämme um die Figuren, was gefällt ist.
mod dig;
mod fall;
mod grove;
pub mod region;
mod room;
mod trunks;

pub(crate) use dig::PART;
pub(crate) use grove::Grove;
pub(crate) use trunks::{Rooted, is_plant};

use super::World;
use crate::{
    assets::Height,
    land::{Country, REACH},
    scene::SceneDesc,
};
use glam::{Vec2, Vec3Swizzles};
use region::Place;
use room::{House, Lot};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};
use trunks::Cell;

/// So weit darf die Kamera wandern, bevor das Wasser nachrückt
const DRIFT: f32 = 90.0;

pub struct Scape {
    pub country: Arc<Country>,
    /// Trägt das Wasser, das gerade gilt, wie die Szene einer Zone
    pub(super) scene: SceneDesc,
    /// Um diese Stellen liegt es, je Kamera eine
    centers: Vec<Vec2>,
    /// Gefällte und gepflückte Pflanzen
    pub felled: Arc<HashSet<u64>>,
    /// Pflanzen, an deren Stelle etwas aus der Szene steht, und je Haus dieselben
    built: Arc<HashSet<u64>>,
    /// Pflanzen, denen jemand den Boden unter den Wurzeln genommen oder sie zugeschüttet hat
    torn: Arc<HashSet<u64>>,
    lots: Vec<Lot>,
    /// Diese haben noch keinen Platz
    wait: Vec<House>,
    /// Alle zusammen: Diese gibt es hier nicht
    pub gone: Arc<HashSet<u64>>,
    /// Feste Stämme um die Figuren
    trunks: BTreeMap<(i32, i32), Cell>,
    /// Umgeworfene Bäume und wie lange sie schon liegen
    fallen: Vec<(u32, f32)>,
    next: u32,
    /// Wo jede Kamera ist
    places: Vec<Place>,
    tick: u32,
    ask_all: bool,
    region_tick: u32,
}
impl Scape {
    /// Gewässer des Landes, die gerade um die Kamera liegen
    pub(crate) fn waters(&self) -> &[skald_render::WaterDesc] {
        &self.scene.water
    }
    /// So weit weg von jeder Kamera, dass dort kein Wasser in der Welt steht
    pub(super) fn is_far(&self, p: Vec2) -> bool {
        self.centers.iter().all(|c| (p - *c).abs().max_element() > REACH)
    }
    pub(super) fn eyes(&self) -> &[Vec2] {
        &self.centers
    }
    pub fn new(h: Option<&Arc<Height>>) -> Option<Box<Self>> {
        let country = h?.soil::<Country>()?;
        Some(Box::new(Self {
            country,
            scene: SceneDesc::default(),
            centers: vec![],
            felled: Arc::default(),
            built: Arc::default(),
            torn: Arc::default(),
            lots: vec![],
            wait: vec![],
            gone: Arc::default(),
            trunks: BTreeMap::new(),
            fallen: vec![],
            next: 0,
            places: vec![],
            tick: 0,
            ask_all: false,
            region_tick: 0,
        }))
    }
}
impl World {
    /// Ein anderes Land unter derselben Szene. Gefälltes bleibt gefällt
    pub(super) fn renew_scape(&mut self) {
        let old = std::mem::replace(&mut self.scape, Scape::new(self.height.as_ref()));
        for t in old.iter().flat_map(|s| s.trunks.values()).flat_map(|c| c.bodies()) {
            self.phys.remove(t);
        }
        self.settle_pools();
        let torn = self.scape.as_ref().map(|s| Scape::torn_by(&s.country, self.dug())).unwrap_or_default();
        self.scape.iter_mut().for_each(|s| s.torn = torn.clone());
        self.recall_plants();
        self.tend_trunks(true);
    }
    /// Wasser um die Kameras nachziehen. Rückgabe: Es ist neues da, und es hat Eile
    pub(super) fn tend_scape(&mut self) -> (bool, bool) {
        let eyes = || std::iter::once(self.eye).chain(self.panes.more.iter().map(|m| m.0.pos)).map(|p| p.xz());
        let Some(s) = self.scape.as_mut().filter(|s| s.country.waters.any()) else { return (false, false) };
        if s.centers.len() == eyes().count() && s.centers.iter().zip(eyes()).all(|(c, e)| c.distance(e) < DRIFT) {
            return (false, false);
        }
        let first = s.centers.is_empty();
        s.centers = eyes().collect();
        let new = s.country.waters.near(&s.centers);
        let change = new != s.scene.water;
        s.scene.water = new;
        (change, first)
    }
    /// Eine Pflanze fällen oder pflücken. `false`: Dort steht keine mit dieser Nummer
    pub fn cut_plant(&mut self, id: u64) -> bool {
        if self.others.follows() {
            // Das entscheidet der Server. Hier steht sie noch, bis er es sagt
            let s = self.scape.as_ref().filter(|s| !s.gone.contains(&id));
            return s.is_some_and(|s| s.country.flora.plant(&s.country.land, id).is_some());
        }
        let cut = self.fell(id);
        if cut {
            self.others.felled(id);
            self.note_plants();
        }
        cut
    }
    /// Sie ist fort. `false`: Dort steht keine
    pub(crate) fn fell(&mut self, id: u64) -> bool {
        let Some(s) = &mut self.scape else { return false };
        let Some(p) = s.country.flora.plant(&s.country.land, id).filter(|_| !s.gone.contains(&id)) else {
            return false;
        };
        Arc::make_mut(&mut s.felled).insert(id);
        s.count_gone();
        let trunk = s.trunks.values_mut().find_map(|c| c.take(id));
        if let Some(t) = trunk {
            self.phys.remove(t);
        }
        // Wo sie stand, führt jetzt ein Weg
        if let Some(n) = &mut self.ai.nav {
            n.regrow(p.pos - 2.0, p.pos + 2.0);
        }
        true
    }
    /// Gefälltes gehört in den Spielstand
    fn note_plants(&mut self) {
        let Some(s) = self.scape.as_ref().filter(|_| !self.others.follows()) else { return };
        let mut ids: Vec<u64> = s.felled.iter().copied().collect();
        ids.sort_unstable();
        let all = self.store.entry("_felled").or_insert_with(|| json!({}));
        if let Some(all) = all.as_object_mut() {
            all.insert(s.country.name.clone(), json!(ids));
        }
        self.store_dirty = true;
    }
    /// Nach dem Laden eines Spielstands
    pub(crate) fn recall_plants(&mut self) {
        let Some(s) = &mut self.scape else { return };
        let list = self.store.get("_felled").and_then(|f| f.get(&s.country.name)).and_then(Value::as_array);
        s.felled = Arc::new(list.into_iter().flatten().filter_map(Value::as_u64).collect());
        s.count_gone();
        for id in s.felled.iter().copied() {
            if let Some(t) = s.trunks.values_mut().find_map(|c| c.take(id)) {
                self.phys.remove(t);
            }
            if let Some(n) = &mut self.ai.nav
                && let Some(p) = s.country.flora.plant(&s.country.land, id)
            {
                n.regrow(p.pos - 2.0, p.pos + 2.0);
            }
        }
    }
    /// Die Szene wird verlassen und nichts aus ihr behalten
    pub(crate) fn forget_plants(&mut self) {
        if let (Some(s), Some(all)) = (&self.scape, self.store.get_mut("_felled").and_then(Value::as_object_mut)) {
            all.remove(&s.country.name);
        }
    }
}
