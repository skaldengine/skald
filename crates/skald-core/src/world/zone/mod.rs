mod ahead;
mod face;
mod scene;

pub(super) use face::Horizon;
pub use face::ZoneCount;
pub(super) use scene::Flood;

use super::{
    World,
    plot::{Job, Plot},
};
use crate::{
    assets::{Assets, Height, Needs, Steady},
    scene::{SceneDesc, ZoneDesc},
};
use anyhow::Result;
use face::{FADE, Face};
use skald_work::through;
use std::sync::{Arc, OnceLock};

const PATIENCE: u32 = 150;
const PORTION: usize = 200;
const SLACK: f32 = 1.2;
pub(super) const JUMP: f32 = 25.0;

pub struct Zone {
    pub desc: ZoneDesc,
    state: State,
    face: Face,
    height: Option<Height>,
    pub(super) scene: SceneDesc,
    need: Arc<OnceLock<Needs>>,
    fields: Vec<u64>,
}
#[derive(Default)]
enum State {
    #[default]
    Away,
    Coming(Job, u32),
    Filling(Box<Plot>),
    Here(Vec<(u32, u32)>),
    Leaving(Vec<u32>, u32),
}
struct Turn {
    away: f32,
    go: bool,
    now: bool,
}

impl Zone {
    pub fn is_here(&self) -> bool {
        matches!(self.state, State::Here(_))
    }
    pub fn in_world(&self) -> bool {
        matches!(self.state, State::Here(_) | State::Filling(_))
    }
    pub(super) fn things(&self) -> &[(u32, u32)] {
        if let State::Here(ids) = &self.state { ids } else { &[] }
    }
}
impl World {
    pub(super) fn drop_zones(&mut self) -> Result<()> {
        let mut wet = false;
        for k in 0..self.zones.len() {
            let z = &mut self.zones[k];
            let (in_world, stand_in) = (z.in_world(), z.face.id);
            let mut ids = match std::mem::take(&mut z.state) {
                State::Here(ids) => ids.into_iter().map(|i| i.0).collect(),
                State::Leaving(ids, _) => ids,
                State::Filling(p) => p.ids().into_iter().map(|i| i.0).collect(),
                State::Away | State::Coming(..) => vec![],
            };
            if in_world {
                self.depart(k, &mut wet);
            }
            ids.extend(stand_in);
            self.remove_all(&ids);
        }
        self.zones.clear();
        self.tend_water(wet, true)
    }
    pub fn tend_zones(&mut self, a: &Assets, now: bool) -> Result<()> {
        through(self.tend_zones_in_pieces(a, now))
    }
    pub(super) async fn tend_zones_in_pieces(&mut self, a: &Assets, now: bool) -> Result<()> {
        if crate::FLAT {
            return Ok(());
        }
        let eye = self.seen_from.unwrap_or(self.cam.pos);
        let now = now || eye.distance(self.eye) > JUMP;
        self.follow_speed(eye, now);
        self.eye = eye;
        let (mut wet, mut moved, mut same) = (false, false, None);
        for (k, t) in self.turns(now).into_iter().enumerate() {
            let mut s = std::mem::take(&mut self.zones[k].state);
            let first = std::mem::discriminant(&s);
            loop {
                let before = std::mem::discriminant(&s);
                s = self.tend(a, k, s, &t, &mut wet, &mut same)?;
                if !t.now || std::mem::discriminant(&s) == before {
                    break;
                }
                let job = if let State::Coming(j, _) = &s { Some(j.settled()) } else { None };
                if let Some(job) = job {
                    job.await;
                }
            }
            moved |= std::mem::discriminant(&s) != first && matches!(s, State::Here(_) | State::Away);
            self.zones[k].state = s;
        }
        self.tend_faces(now);
        if moved {
            self.make_room();
        }
        let (more, first) = self.tend_scape();
        self.tend_water(wet || more, now || first)?;
        if now && self.base.is_none() {
            self.settle_nav();
        }
        Ok(())
    }
    fn tend(
        &mut self,
        a: &Assets,
        k: usize,
        s: State,
        t: &Turn,
        wet: &mut bool,
        same: &mut Option<Arc<Steady>>,
    ) -> Result<State> {
        let part = if t.now { usize::MAX } else { PORTION };
        Ok(match s {
            State::Away if t.go => {
                let a = a.steady_with(same.get_or_insert_with(Default::default));
                let j = Job::begin(self, a, &self.zones[k].desc);
                self.zones[k].need = j.need.clone();
                State::Coming(j, 0)
            }
            State::Coming(j, n) if !t.now && n < PATIENCE => State::Coming(j, n + 1),
            State::Coming(j, _) => {
                let mut p = j.finish(&self.zones[k].desc)?;
                self.arrive(k, &mut p, wet);
                State::Filling(Box::new(p))
            }
            State::Filling(mut p) => match p.settle(self, part)? {
                false => State::Filling(p),
                true => {
                    let name = self.zones[k].desc.scene.clone();
                    let own = self.furnish_yard(Some(k))?;
                    self.others.births.iter_mut().for_each(|b| b.retain(|b| !own.contains(&b.0)));
                    self.watch(&name, p.born());
                    self.restore_place(&name);
                    self.announce(k, true);
                    let ids = p.ids();
                    let wired = |i: &u32| self.get(*i).is_some_and(|e| e.parts.is_some() || e.components.is_some());
                    let new: Vec<u32> = ids.iter().map(|i| i.0).filter(wired).collect();
                    self.unwired.extend(new);
                    State::Here(own.into_iter().map(|id| (id, 0)).chain(ids).collect())
                }
            },
            State::Here(ids) if self.zones[k].is_left(t) => {
                let name = self.zones[k].desc.scene.clone();
                self.leave_zone(&name);
                self.depart(k, wet);
                let stay = if self.zones[k].face.id.is_some() { FADE } else { 0 };
                State::Leaving(ids.into_iter().map(|i| i.0).collect(), stay)
            }
            State::Leaving(ids, n) if !t.now && n > 0 => State::Leaving(ids, n - 1),
            State::Leaving(mut ids, _) => {
                let rest = ids.split_off(ids.len().min(part));
                self.remove_all(&ids);
                if rest.is_empty() { State::Away } else { State::Leaving(rest, 0) }
            }
            s => s,
        })
    }
    pub fn zone_needs(&self) -> (Needs, Needs) {
        let (mut here, mut coming) = (self.horizon.need.clone(), Needs::default());
        for z in &self.zones {
            if let Some(n) = z.need.get() {
                if z.in_world() { &mut here } else { &mut coming }.add(n);
            }
        }
        here.models.extend(self.scape.iter().flat_map(|s| &s.country.parts).map(|p| p.model.clone()));
        (here, coming)
    }
    pub fn zone_key(&self) -> u64 {
        self.horizon.key ^ key_of(self.zones.iter().map(|z| (z.in_world(), z.need.get().is_some())))
    }
}
fn key_of(all: impl Iterator<Item = (bool, bool)>) -> u64 {
    all.fold(1, |k: u64, (here, known)| (k ^ (here as u64 * 2 + known as u64)).wrapping_mul(0x100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_one_of_many_zones_counts() {
        let away = [(false, false); 100];
        let key = |all: &[(bool, bool)]| key_of(all.iter().copied());
        for k in 0..away.len() {
            for state in [(false, true), (true, true)] {
                let mut all = away;
                all[k] = state;
                assert_ne!(key(&all), key(&away), "zone {k}");
            }
        }
    }
}
