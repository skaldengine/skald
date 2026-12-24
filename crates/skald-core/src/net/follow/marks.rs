//! Zerbrochenes, Gefälltes und Gegrabenes, wie der Server es meldet. Was in einer Zone liegt, die hier fehlt, wartet auf sie.
use super::super::{
    Net,
    letters::{Hurt, Soil},
    stage::{Name, zone_of},
};
use crate::world::{Broken, World};

impl Net {
    pub(super) fn mark(&mut self, w: &mut World) {
        let Some(f) = self.role.follow() else { return };
        for id in std::mem::take(&mut f.felled) {
            w.fell(id);
        }
        for s in std::mem::take(&mut f.soil) {
            match s {
                Soil::Dig(d) => w.dig_like(d),
                Soil::Part(b) => {
                    if let Err(e) = w.lay_dug([&b[..]].into_iter()) {
                        log::warn!("the server sent dug ground that cannot be read, so the ground differs here: {e:#}");
                    }
                }
            }
        }
        if f.hurts.is_empty() {
            return;
        }
        for h in std::mem::take(&mut f.hurts) {
            f.scars.remove(&h.name);
            if h.how == Broken::GONE {
                continue;
            }
            if let Some(id) = self.stage.find(w, h.name) {
                w.break_like(id, &h.how, h.hit, h.late);
            }
            let whole = h.how.is_whole();
            // Kommt das Ding später noch einmal, steht es gleich so da
            if !whole {
                f.scars.insert(h.name, Hurt { hit: None, late: true, ..h });
            }
        }
    }
    /// Alles aus dieser Zone noch einmal
    pub(super) fn mark_zone(&mut self, zone: usize) {
        let there = |n: Name| if let Name::Scene(k) = n { zone_of(k).is_some_and(|z| z.0 == zone) } else { false };
        if let Some(f) = self.role.follow() {
            let old: Vec<Hurt> = f.scars.values().filter(|h| there(h.name)).cloned().collect();
            f.hurts.splice(0..0, old);
        }
    }
    /// Beim Server ist diese Zone neu und heil
    pub(super) fn heal_zone(&mut self, zone: usize) {
        if let Some(f) = self.role.follow() {
            let of = |n: &Name| if let Name::Scene(k) = n { zone_of(*k).map(|z| z.0) } else { None };
            let mut whole = vec![];
            f.scars.retain(|n, _| {
                let stays = of(n) != Some(zone);
                whole.extend((!stays).then(|| Hurt { name: *n, how: Broken::default(), hit: None, late: true }));
                stays
            });
            // Vor allem, was seitdem dort zerbrach
            f.hurts.splice(0..0, whole);
        }
    }
}
