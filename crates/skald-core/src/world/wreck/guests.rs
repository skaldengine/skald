//! Was auf einem Bauwerk lastet: Loses, das darauf liegt, und Dinge mit `falls`, die darauf stehen, auch übereinander.
use crate::world::{World, things::FALLS};
use glam::Vec3;
use std::collections::BTreeMap;

/// So weit neben dem Haus zählt noch, was mit einem Ende darauf liegt, m
const BESIDE: f32 = 2.0;
/// Mehr Dinge übereinander fragt niemand
const MOST: usize = 64;

impl World {
    /// kg auf jedem Stück
    pub(super) fn guests(&self, id: u32) -> Vec<f32> {
        let Some(w) = self.wrecks.list.get(&id) else { return vec![] };
        let mut out = vec![0.0; w.chips.len()];
        let mut put = |part: u32, kg: f32| {
            if let Some(x) = (part as usize).checked_sub(1).and_then(|k| out.get_mut(k)) {
                *x += kg;
            }
        };
        self.phys.laid_on(id).into_iter().for_each(|(part, kg)| put(part, kg));
        let Some((low, high)) = self.phys.bounds_of(id, None) else { return out };
        let (low, high) = (low - Vec3::new(BESIDE, 0.0, BESIDE), (high + BESIDE).with_y(f32::MAX));
        let mut upon: Vec<(u32, f32, f32)> = vec![];
        for e in self.entities.of(FALLS).filter(|e| e.id != id && !self.is_carried(e.id)) {
            let Some((a, b)) = self.phys.bounds_of(e.id, None) else { continue };
            if a.cmple(high).all() && b.cmpge(low).all() && upon.len() < MOST {
                upon.push((e.id, a.y, e.falls * self.wrecks.of(e).map_or(1.0, |w| w.standing())));
            }
        }
        // Von oben nach unten: Jedes gibt weiter, was es selbst trägt
        upon.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut carried: BTreeMap<u32, f32> = BTreeMap::new();
        for (e, _, kg) in upon {
            let kg = kg + carried.remove(&e).unwrap_or(0.0);
            let mut on = vec![];
            self.phys.feel_feet(e, None, |x, z| self.ground(x, z), |t| on.push(t));
            for t in on.iter().flatten() {
                let share = kg / on.len() as f32;
                if t.id == id { put(t.part, share) } else { *carried.entry(t.id).or_default() += share }
            }
        }
        out
    }
}
