//! Wann ein Ding eine Spur bekommt. Die meisten stehen nur da und brauchen keine: erst, wenn es sich rührt, zerbricht,
//! verschwindet oder fortgenommen wird. Der erste Eintrag sagt dann, wie es davor war.
use super::{
    RATE, Reel,
    keys::{Keys, Lay, Track},
};
use crate::world::{Entity, Things, World};

/// Geht mehr auf einmal, war es eine Zone oder die ganze Szene: Das fehlt der Aufnahme nicht
const MANY: usize = 256;

fn lay(e: &Entity) -> Lay {
    Lay { pos: e.pos, rot: e.rot, scale: e.scale, visible: e.is_drawn() && e.dissolve < 1.0 }
}
fn track(e: &Entity, now: f32, born: bool, keys: Keys) -> Track {
    Track {
        model: e.model.clone(),
        glow: e.glow,
        tint: e.tint,
        born: born.then_some(now),
        gone: None,
        since: now,
        on: e.parent().unwrap_or(0),
        keys,
    }
}
impl Reel {
    /// Nur was sich bewegt, neu ist, zerbrach oder verschwand, bekommt eine Spur, und nur bei Änderungen einen Eintrag.
    /// `shown`: Es war bei der letzten Aufnahme zu sehen, `None` = unbekannt
    pub(super) fn thing(&mut self, now: f32, e: &Entity, broken: bool, shown: Option<bool>) {
        let lay = lay(e);
        if let Some(t) = self.things.get_mut(&e.id) {
            t.keys.add(now, lay);
            t.on = e.parent().unwrap_or(0);
            return;
        }
        let (born, turned) = (e.id >= self.first, shown.is_some_and(|s| s != lay.visible));
        if born || broken || turned || e.prev != e.xform() {
            let mut keys = Keys::default();
            if !born {
                let (scale, rot, pos) = e.prev.to_scale_rotation_translation();
                keys.add(now - 1.0 / RATE, Lay { pos, rot, scale, visible: shown.unwrap_or(lay.visible) });
            }
            keys.add(now, lay);
            self.things.insert(e.id, track(e, now, born, keys));
        }
    }
    /// Zwischen zwei Aufnahmen: Was nur jetzt einen Satz macht, stünde bei der nächsten schon wieder still
    pub(super) fn glimpse(&mut self, now: f32, all: &Things) {
        let mut k = 0;
        while let Some(i) = all.next_touched(k) {
            k = i + 1;
            let e = &all[i];
            let still = e.char.is_some() || e.held.is_some() || e.id >= self.first || e.prev == e.xform();
            if !still && !self.things.contains_key(&e.id) {
                self.thing(now, e, false, None);
            }
        }
    }
    /// Gleich ist es fort und stand bisher nur da. Ohne Spur fehlte es auch in der Zeit davor
    fn farewell(&mut self, now: f32, e: &Entity) {
        let plain = e.char.is_none() && e.held.is_none() && !e.model.is_empty() && e.id < self.first;
        if plain && !self.things.contains_key(&e.id) {
            let mut keys = Keys::default();
            keys.add(now - 1.0 / RATE, lay(e));
            self.things.insert(e.id, Track { gone: Some(now), ..track(e, now, false, keys) });
        }
    }
}
impl World {
    /// Diese Dinge werden gleich entfernt
    pub(crate) fn tape_last(&mut self, ids: &[u32]) {
        let Some(r) = self.reel.as_mut().filter(|r| r.last > f32::MIN && ids.len() <= MANY) else { return };
        let now = r.clock(self.time);
        for i in ids.iter().filter_map(|id| self.entities.at(*id)) {
            r.farewell(now, &self.entities[i]);
        }
    }
}
