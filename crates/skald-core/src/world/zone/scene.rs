//! Was eine Zone außer Dingen mitbringt: Boden, Licht, Wasser und Schwaden.
use super::{PATIENCE, World, Zone};
use crate::{
    scene::SceneDesc,
    world::{Event, plot::Plot},
};
use anyhow::Result;
use glam::Vec3;
use skald_render::{Room, WaterSet};
use std::{
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};

/// Neue Wasserkarte im Bau
pub(in crate::world) struct Flood {
    set: Arc<OnceLock<Arc<WaterSet>>>,
    work: JoinHandle<()>,
    age: u32,
}

impl Zone {
    /// Liegt sie als Ganzes drinnen, weil es in ihrer Datei so steht?
    pub fn indoor(&self) -> Option<Room> {
        let (d, amount) = (&self.desc, self.scene.env.indoor);
        let half = Vec3::new(d.size[0] * 0.5, 1e4, d.size[1] * 0.5);
        (amount > 0.0).then_some(Room { pos: d.pos, half, turn: 0.0, amount, fade: 1.0 })
    }
}
impl World {
    /// Boden und Licht zuerst, die Dinge folgen
    pub(super) fn arrive(&mut self, k: usize, p: &mut Plot, wet: &mut bool) {
        let z = &mut self.zones[k];
        (z.scene, z.height) = (std::mem::take(&mut p.scene), p.height.take());
        *wet |= !z.scene.water.is_empty();
        let stuck = !z.scene.decal.is_empty();
        z.fields = p.fields.iter().map(|f| f.key).collect();
        self.fields.append(&mut p.fields);
        if let Some(h) = &z.height {
            let new = self.height.as_ref().map_or_else(|| h.clone(), |old| old.with(h));
            self.phys.renew_soil_where(self.height.as_ref().and_then(|old| new.changes(old)));
            self.height = Some(Arc::new(new));
        }
        if stuck {
            self.collect_decals();
        }
    }
    pub(super) fn depart(&mut self, k: usize, wet: &mut bool) {
        self.announce(k, false);
        let z = &mut self.zones[k];
        let old = std::mem::take(&mut z.scene);
        *wet |= !old.water.is_empty();
        let gone = std::mem::take(&mut z.fields);
        self.fields.retain(|f| !gone.contains(&f.key));
        z.need = Default::default();
        if let (Some(h), Some(all)) = (z.height.take(), &self.height) {
            let new = all.without(&h);
            self.phys.renew_soil_where(new.changes(all));
            self.height = Some(Arc::new(new));
        }
        if !old.decal.is_empty() {
            self.collect_decals();
        }
    }
    pub(super) fn announce(&mut self, k: usize, here: bool) {
        self.events.push(Event::Zone { name: self.zones[k].desc.scene.clone(), here });
        self.others.zones.iter_mut().for_each(|n| n.push((k, here)));
    }
    /// Alles, was Licht, Wasser und Schwaden hat: die Szene selbst und ihre Zonen
    pub(crate) fn places(&self) -> impl Iterator<Item = &SceneDesc> {
        std::iter::once(&self.scene)
            .chain(self.zones.iter().map(|z| &z.scene))
            .chain(self.scape.iter().map(|s| &s.scene))
    }
    /// `wet`: Es gibt anderes Wasser. `now`: Es gilt schon in diesem Bild
    pub(in crate::world) fn tend_water(&mut self, wet: bool, now: bool) -> Result<()> {
        if wet {
            let list: Vec<_> = self.places().flat_map(|s| s.water.clone()).collect();
            let set = Arc::new(OnceLock::new());
            let told = set.clone();
            let work = move || drop(told.set(Arc::new(WaterSet::new(&list))));
            let work = std::thread::Builder::new().name("water".into()).spawn(work)?;
            self.flood = Some(Flood { set, work, age: 0 });
        }
        if let Some(f) = self.flood.as_mut().map(|f| (f.age, f.age += 1).0)
            && (now || f >= PATIENCE / 3)
        {
            let f = self.flood.take().unwrap();
            let _ = f.work.join();
            self.water = f.set.get().cloned().unwrap_or_default();
            self.pools.follow(&self.water);
        }
        Ok(())
    }
    /// Das Wasser, das gleich gelten wird
    pub fn water_ahead(&self) -> Option<&Arc<WaterSet>> {
        self.flood.as_ref()?.set.get()
    }
}
