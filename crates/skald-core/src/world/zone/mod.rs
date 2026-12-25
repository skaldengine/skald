//! Zonen kommen und gehen mit der Kamera. Gebaut wird auf einem eigenen Thread, hingestellt nach einer festen Zahl von
//! Bildern und in kleinen Portionen: So ruckelt nichts, und jeder Lauf verläuft gleich.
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
    assets::{Assets, Height, Needs},
    scene::{SceneDesc, ZoneDesc},
};
use anyhow::Result;
use face::{FADE, Face};
use std::sync::{Arc, OnceLock};

/// So viele Bilder hat eine Zone, um fertig zu werden
const PATIENCE: u32 = 150;
/// So viele Dinge kommen oder gehen in einem Bild
const PORTION: usize = 200;
/// Eine Zone geht erst, wenn die Kamera deutlich weiter weg ist, als sie zum Kommen nah sein muss
const SLACK: f32 = 1.2;
/// Weiter bewegt sich keine Kamera in einem Bild, sie ist gesprungen
pub(super) const JUMP: f32 = 25.0;

pub struct Zone {
    pub desc: ZoneDesc,
    state: State,
    /// Was aus der Ferne für sie dasteht
    face: Face,
    /// Kam mit eigenem Boden
    height: Option<Height>,
    /// Lichter, Wasser und Schwaden, solange sie da ist
    pub(super) scene: SceneDesc,
    need: Arc<OnceLock<Needs>>,
    /// Ihre Felder in `World::fields`
    fields: Vec<u64>,
}
#[derive(Default)]
enum State {
    #[default]
    Away,
    /// Entsteht seit so vielen Bildern
    Coming(Job, u32),
    Filling(Box<Plot>),
    /// Nummern in der Welt und in der Datei, 0 = kam dazu
    Here(Vec<(u32, u32)>),
    /// Was noch geht, und so viele Bilder bleibt es noch: So lange kommt die Fernsicht zurück
    Leaving(Vec<u32>, u32),
}
/// Wie es um eine Zone in diesem Bild steht
struct Turn {
    /// Abstand, der zählt, siehe `ahead.rs`
    away: f32,
    /// Darf sie jetzt entstehen?
    go: bool,
    now: bool,
}

impl Zone {
    pub fn is_here(&self) -> bool {
        matches!(self.state, State::Here(_))
    }
    /// Steht schon in der Welt, wenn auch noch nicht mit allem
    pub fn in_world(&self) -> bool {
        matches!(self.state, State::Here(_) | State::Filling(_))
    }
    pub(super) fn things(&self) -> &[(u32, u32)] {
        if let State::Here(ids) = &self.state { ids } else { &[] }
    }
}
impl World {
    /// Alle Zonen fortnehmen, samt dem, was sie mitgebracht haben: Der Editor plant sie danach neu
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
    /// Einmal je Bild. `now`: Die Kamera ist gesprungen, was dort steht, muss sofort da sein.
    pub fn tend_zones(&mut self, a: &Assets, now: bool) -> Result<()> {
        let eye = self.seen_from.unwrap_or(self.cam.pos);
        let now = now || eye.distance(self.eye) > JUMP;
        self.follow_speed(eye, now);
        self.eye = eye;
        let (mut wet, mut moved) = (false, false);
        for (k, t) in self.turns(now).into_iter().enumerate() {
            let mut s = std::mem::take(&mut self.zones[k].state);
            let first = std::mem::discriminant(&s);
            loop {
                let before = std::mem::discriminant(&s);
                s = self.tend(a, k, s, &t, &mut wet)?;
                if !t.now || std::mem::discriminant(&s) == before {
                    break;
                }
            }
            moved |= std::mem::discriminant(&s) != first && matches!(s, State::Here(_) | State::Away);
            self.zones[k].state = s;
        }
        self.tend_faces(now);
        if moved {
            // Ihre Häuser verdrängen, was die Landschaft dort wachsen ließ
            self.make_room(now);
        }
        let (more, first) = self.tend_scape();
        self.tend_water(wet || more, now || first)?;
        // In einer Runde springt nur die Kamera dieses Spielers, die anderen warten auf ihr Netz so lange wie immer
        if now && self.base.is_none() {
            self.settle_nav();
        }
        Ok(())
    }
    fn tend(&mut self, a: &Assets, k: usize, s: State, t: &Turn, wet: &mut bool) -> Result<State> {
        let part = if t.now { usize::MAX } else { PORTION };
        Ok(match s {
            State::Away if t.go => {
                let j = Job::begin(self, a, &self.zones[k].desc)?;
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
                    // Gelenke zählen von der Stelle, an der die Szene ihre Dinge hinstellt, und brauchen auch die, die
                    // es gleich nicht mehr gibt
                    let own = self.furnish_yard(Some(k))?;
                    // Räder und Seile einer Zone hat jeder Mitspieler selbst
                    self.others.births.iter_mut().for_each(|b| b.retain(|b| !own.contains(&b.0)));
                    self.watch(&name, p.born());
                    self.restore_place(&name);
                    self.announce(k, true);
                    let ids = p.ids();
                    // Erst jetzt wissen die Dinge, wohin sie gehören, und stehen alle da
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
    /// Was die Zonen auf der Karte brauchen: die, die da sind, und die, die kommen. Fernsichten gehören immer dazu.
    /// Ändert sich nur mit `zone_key`.
    pub fn zone_needs(&self) -> (Needs, Needs) {
        let (mut here, mut coming) = (self.horizon.need.clone(), Needs::default());
        for z in &self.zones {
            if let Some(n) = z.need.get() {
                if z.in_world() { &mut here } else { &mut coming }.add(n);
            }
        }
        (here, coming)
    }
    pub fn zone_key(&self) -> u64 {
        self.horizon.key ^ key_of(self.zones.iter().map(|z| (z.in_world(), z.need.get().is_some())))
    }
}
/// Jede Zone zählt darin, egal wie viele es sind: Nur zwei Bit je Zone reichten für 32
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
