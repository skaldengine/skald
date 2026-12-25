use super::{State, World, Zone};
use crate::assets::{Assets, Needs};
use glam::Vec3;
use std::hash::{DefaultHasher, Hash, Hasher};

pub(super) const FADE: u32 = 40;
const LATE: u32 = 300;

#[derive(Default)]
pub(super) struct Face {
    pub id: Option<u32>,
    gone: u32,
    late: u32,
    pub idle: u32,
}
#[derive(Default)]
pub(in crate::world) struct Horizon {
    pub(super) need: Needs,
    pub(super) key: u64,
    pub(super) speed: Vec3,
    short: bool,
}
#[derive(serde::Serialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct ZoneCount {
    pub all: usize,
    pub here: usize,
    pub coming: usize,
    pub far_views: usize,
}

impl World {
    pub(in crate::world) fn plan_zones(&mut self, a: &Assets) {
        let names = a.outlooks(&self.scene, self.height.as_ref());
        let mut need = Needs::default();
        for (desc, far) in self.scene.zone.clone().into_iter().zip(names) {
            let auto = desc.is_auto();
            let mut model = if auto { far.unwrap_or_default() } else { desc.stand_in.clone() };
            if auto && !model.is_empty() && !need.models.contains(&model) {
                match a.outlook_needs(&model) {
                    Ok(n) => need.add(&n),
                    Err(e) => {
                        log::warn!("Zone '{}' has no far view: {e:#}", desc.scene);
                        model.clear();
                    }
                }
            }
            let id = (!desc.stand_in.is_empty()).then(|| {
                let id = self.add("", &model);
                let e = self.entities.last_mut().unwrap();
                (e.pos, e.rt) = (desc.pos, auto);
                e.prev = e.xform();
                id
            });
            let (scene, need, state) = Default::default();
            let face = Face { id, ..Default::default() };
            self.zones.push(Zone { desc, state, face, height: None, scene, need, fields: vec![] });
        }
        let mut h = DefaultHasher::new();
        need.models.hash(&mut h);
        let key = if need.models.is_empty() { 0 } else { h.finish() };
        self.horizon = Horizon { need, key, ..Default::default() };
    }
    pub fn await_zones(&mut self, short: bool) {
        self.horizon.short = short;
    }
    pub(super) fn tend_faces(&mut self, now: bool) {
        let short = self.horizon.short;
        for k in 0..self.zones.len() {
            let z = &mut self.zones[k];
            let Some(id) = z.face.id else { continue };
            let old = z.face.gone;
            z.face.turn(matches!(z.state, State::Here(_)), short, now);
            let gone = z.face.gone;
            if gone != old
                && let Some(e) = self.get_mut(id)
            {
                (e.visible, e.dissolve) = (gone < FADE, 0.0 - gone as f32 / FADE as f32);
            }
        }
    }
    pub fn zone_count(&self) -> ZoneCount {
        let of = |f: fn(&&Zone) -> bool| self.zones.iter().filter(f).count();
        ZoneCount {
            all: self.zones.len(),
            here: of(|z| z.in_world()),
            coming: of(|z| matches!(z.state, State::Coming(..))),
            far_views: self.horizon.need.models.len(),
        }
    }
}
impl Face {
    fn turn(&mut self, here: bool, short: bool, now: bool) {
        self.late = if here { self.late.saturating_add(1) } else { 0 };
        self.gone = match here {
            true if now => FADE,
            true if short && self.late < LATE => self.gone,
            true => (self.gone + 1).min(FADE),
            false if now => 0,
            false => self.gone.saturating_sub(1),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_far_view_waits_for_the_real_zone_and_is_back_before_it_goes() {
        let mut f = Face::default();
        let mut run = |n: u32, here, short| {
            (0..n).for_each(|_| f.turn(here, short, false));
            f.gone
        };
        assert_eq!(run(100, true, true), 0, "its meshes are not there yet");
        assert_eq!(run(FADE, true, false), FADE);
        assert_eq!(run(FADE - 1, false, false), 1);
        assert_eq!(run(1, false, true), 0);
        assert_eq!(run(LATE + FADE, true, true), FADE, "it does not wait for ever");
    }
    #[test]
    fn a_cut_shows_no_transition() {
        let mut f = Face::default();
        f.turn(true, true, true);
        assert_eq!(f.gone, FADE);
        f.turn(false, false, true);
        assert_eq!(f.gone, 0);
    }
}
