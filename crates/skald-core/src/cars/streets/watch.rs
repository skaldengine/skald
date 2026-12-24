//! Wer zusieht, und was sonst noch auf den Straßen ist.
use super::{How, Streets};
use crate::world::{CHAR, World};
use glam::Vec3;
use skald_drive::street::{NONE, Thing};

/// Leute, die weiter weg sind, kümmern keinen, m
const PEOPLE: f32 = 60.0;

/// Der Nächste davon, m
pub(super) fn far(eyes: &[Vec3], p: Vec3) -> f32 {
    eyes.iter().map(|e| e.distance_squared(p)).fold(f32::MAX, f32::min).sqrt()
}
impl Streets {
    /// Von hier aus wird gemessen, wie genau ein Auto sein muss: Kameras, Mitspieler, und jedes Auto, das selbst fährt.
    /// In einer Runde, die alle gleich rechnen, zählen keine Kameras: Die stehen bei jedem woanders
    pub(super) fn watchers(&self, w: &World) -> Vec<Vec3> {
        let mut out: Vec<Vec3> = if w.base.is_some() {
            w.entities.of(CHAR).map(|e| e.pos).collect()
        } else {
            let here = !w.blind || w.seen;
            let own = w.cameras().filter(|_| here).map(|c| c.pos);
            own.chain(w.panes.guests.iter().copied()).collect()
        };
        let mine = self.mine();
        let cars = w.garage.iter().flat_map(|g| &g.cars);
        let cars = cars.filter(|(id, v)| {
            let moves = v.driver.is_some() || v.car.s.vel.length_squared() > 0.25;
            moves && mine.binary_search_by_key(*id, |m| m.0).is_err()
        });
        out.extend(cars.map(|(_, v)| v.car.origin()));
        out
    }
    /// Dinge der eigenen Autos mit ihrer Nummer im Verkehr, geordnet
    fn mine(&self) -> Vec<(u32, usize)> {
        let mut out: Vec<(u32, usize)> = self.near().map(|(i, id)| (id, i)).collect();
        out.sort_unstable();
        out
    }
    /// Andere Autos, freie Autos aus dem Verkehr und Leute
    pub(super) fn things(&mut self, w: &mut World, eyes: &[Vec3]) -> Vec<Thing> {
        // Wer in eines einsteigt, dem gehört es
        let mounts = w.entities.of(CHAR).filter_map(|e| Some(e.char.as_ref()?.mount.as_ref()?.on));
        let sat: Vec<u32> =
            mounts.filter(|on| self.seen.iter().any(|s| s.how == How::Near && s.thing == *on)).collect();
        for id in sat {
            self.give(w, id);
        }
        let mine = self.mine();
        let mut out = vec![];
        for (id, v) in w.garage.iter().flat_map(|g| &g.cars) {
            let own = mine.binary_search_by_key(id, |m| m.0).ok().map(|k| mine[k].1);
            if own.is_some_and(|i| !self.flow.agents[i].loose) {
                continue;
            }
            let [long, wide, _] = v.make.desc.size;
            out.push(Thing {
                who: own.map_or(NONE, |i| i as u32),
                pos: v.car.origin(),
                vel: v.car.s.vel,
                dir: v.car.forward(),
                long: long * 0.5,
                half: wide * 0.5,
            });
        }
        for e in w.entities.of(CHAR) {
            let Some(c) = e.char.as_ref().filter(|c| c.mount.is_none()) else { continue };
            if far(eyes, e.pos) < self.desc.near + PEOPLE {
                let dir = e.rot * Vec3::NEG_Z;
                let half = c.desc.radius.max(0.3);
                out.push(Thing { who: NONE, pos: e.pos, vel: c.vel, dir, long: half, half });
            }
        }
        out
    }
}
