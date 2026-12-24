//! Wie ein Feuer aussieht und was es übrig lässt: Flammen dort, wo es gerade brennt, schwarze Farbe, Asche.
use super::{Blaze, Bulk, World};
use crate::{fx::Patch, scene::EffectAt};
use glam::Vec3;
use skald_render::BurnDesc;

/// Farbe von Holzkohle, malgenommen mit der des Materials
const COAL: [f32; 3] = [0.09, 0.08, 0.075];

impl World {
    /// Flammen, Licht und Farbe zu diesem Stand
    pub(super) fn show_fire(&mut self, id: u32, b: &mut Blaze, bulk: &Bulk, d: &BurnDesc) {
        if b.effect == 0 {
            let at = EffectAt { name: d.effect.clone(), ..Default::default() };
            b.effect = self.play_on(&at, Some(id), None, Vec3::ZERO).unwrap_or_else(|e| {
                log::warn!("a burning thing: {e:#}");
                u32::MAX
            });
        }
        let size = b.reach.min(bulk.half.max_element()) * 2.0;
        let scale = (size.sqrt() * d.heat.sqrt()).clamp(0.6, 2.2);
        let burns = (6.3 * b.reach * b.reach).min(bulk.face());
        if let Some(s) = self.fx.sources.iter_mut().find(|s| s.id == b.effect) {
            s.patch = Some(Patch { at: b.heart(bulk), reach: b.reach, power: b.power });
            s.scale = scale;
            // Gleich dicht auf jedem Ding: Größere Flammen decken mehr. Was außerhalb des Feuers läge, lässt die Karte weg
            s.rate = (bulk.face() * 0.5 / (scale * scale) * b.power).clamp(0.0, 20.0);
            s.light = (burns * 0.5).sqrt().clamp(0.2, 3.0) / scale;
        }
        self.blacken(id, b, d);
    }
    pub(super) fn blacken(&mut self, id: u32, b: &Blaze, d: &BurnDesc) {
        let Some(e) = self.get_mut(id) else { return };
        // Außen ist es lange schwarz, bevor es verbrannt ist
        let k = d.char * (b.burnt * 1.6).min(1.0);
        let (old, a) = (b.was, b.was[3]);
        // Die vierte Zahl sagt, wie sehr die Farbe gilt: Davor galt sie nur zu diesem Teil
        let from = |i: usize| 1.0 + (old[i] - 1.0) * a;
        e.tint = if k <= 0.0 {
            old
        } else {
            let c = |i: usize| from(i) * (1.0 + (COAL[i] - 1.0) * k);
            [c(0), c(1), c(2), 1.0]
        };
        if d.away {
            e.dissolve = ((b.burnt - 0.6) / 0.4).clamp(0.0, 1.0);
        }
    }
    /// Zu Ende: Was ganz verbrennt, ist weg, und was Bruchstücke hat, fällt zusammen
    pub(super) fn fall_to_ash(&mut self, id: u32, d: &BurnDesc) {
        if !d.away {
            self.crumble(id);
            return;
        }
        if let Some(e) = self.get_mut(id) {
            e.visible = false;
        }
        self.set_solid(id, false);
    }
    fn set_solid(&mut self, id: u32, on: bool) {
        if self.get(id).is_some_and(|e| e.body.is_some())
            && let Err(e) = self.collider(id, on)
        {
            log::warn!("a burnt thing: {e:#}");
        }
    }
    /// Wie verbrannt es ist. 0 macht es wieder neu
    pub fn set_burnt(&mut self, id: u32, v: f32) {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        let Some(e) = self.get(id) else { return };
        let (tint, d) = (e.tint, self.fuel(&self.fires.kinds, e).cloned().unwrap_or_default());
        if v <= 0.0 && !self.fires.list.contains_key(&id) {
            return;
        }
        let b = self.fires.list.entry(id).or_insert_with(|| Blaze::new(tint));
        let was = std::mem::replace(&mut b.burnt, v);
        let b = b.clone();
        self.blacken(id, &b, &d);
        if was >= 1.0 && v < 1.0 && d.away {
            if let Some(e) = self.get_mut(id) {
                e.visible = true;
            }
            self.set_solid(id, true);
        }
        if v <= 0.0 && !b.lit {
            self.fires.list.remove(&id);
        } else if v >= 1.0 && was < 1.0 && !b.lit {
            self.fall_to_ash(id, &d);
        }
    }
}
