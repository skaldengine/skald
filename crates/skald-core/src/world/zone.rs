//! Zonen kommen und gehen mit der Kamera. Gebaut wird auf einem eigenen Thread, hingestellt nach einer festen Zahl von
//! Bildern und in kleinen Portionen: So ruckelt nichts, und jeder Lauf verläuft gleich.
use super::{
    Event, World,
    plot::{Job, Plot},
};
use crate::{
    assets::{Assets, Height, Needs},
    scene::{SceneDesc, ZoneDesc},
};
use anyhow::Result;
use glam::Vec3;
use skald_render::{Room, WaterSet};
use std::{
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};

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
    stand_in: Option<u32>,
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
    Leaving(Vec<u32>),
}
/// Neue Wasserkarte im Bau
pub(super) struct Flood {
    set: Arc<OnceLock<Arc<WaterSet>>>,
    work: JoinHandle<()>,
    age: u32,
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
    /// Liegt sie als Ganzes drinnen, weil es in ihrer Datei so steht?
    pub fn indoor(&self) -> Option<Room> {
        let (d, amount) = (&self.desc, self.scene.env.indoor);
        let half = Vec3::new(d.size[0] * 0.5, 1e4, d.size[1] * 0.5);
        (amount > 0.0).then_some(Room { pos: d.pos, half, turn: 0.0, amount, fade: 1.0 })
    }
}
impl World {
    /// Die Zonen der Szene anlegen, alle noch fern
    pub(super) fn plan_zones(&mut self) {
        for desc in self.scene.zone.clone() {
            let stand_in = (!desc.stand_in.is_empty()).then(|| {
                let id = self.add("", &desc.stand_in);
                let e = self.entities.last_mut().unwrap();
                (e.pos, e.rt) = (desc.pos, false);
                e.prev = e.xform();
                id
            });
            let (scene, need) = Default::default();
            self.zones.push(Zone { desc, state: State::Away, stand_in, height: None, scene, need, fields: vec![] });
        }
    }
    /// Alle Zonen fortnehmen, samt dem, was sie mitgebracht haben: Der Editor plant sie danach neu
    pub(super) fn drop_zones(&mut self) -> Result<()> {
        let mut wet = false;
        for k in 0..self.zones.len() {
            let z = &mut self.zones[k];
            let (in_world, stand_in) = (z.in_world(), z.stand_in);
            let mut ids = match std::mem::take(&mut z.state) {
                State::Here(ids) => ids.into_iter().map(|i| i.0).collect(),
                State::Leaving(ids) => ids,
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
        self.eye = eye;
        let (mut wet, mut moved) = (false, false);
        for k in 0..self.zones.len() {
            let mut s = std::mem::take(&mut self.zones[k].state);
            let now = now || self.others.hurry(&self.zones[k].desc);
            let first = std::mem::discriminant(&s);
            loop {
                let before = std::mem::discriminant(&s);
                s = self.tend(a, k, s, now, &mut wet)?;
                if !now || std::mem::discriminant(&s) == before {
                    break;
                }
            }
            moved |= std::mem::discriminant(&s) != first && matches!(s, State::Here(_) | State::Away);
            self.zones[k].state = s;
        }
        if moved {
            // Ihre Häuser verdrängen, was die Landschaft dort wachsen ließ
            self.make_room(now);
        }
        let (more, first) = self.tend_scape();
        self.tend_water(wet || more, now || first)?;
        if now {
            self.settle_nav();
        }
        Ok(())
    }
    fn tend(&mut self, a: &Assets, k: usize, s: State, now: bool, wet: &mut bool) -> Result<State> {
        let z = &self.zones[k];
        let more = self.panes.more.iter().map(|m| z.desc.distance(m.0.pos));
        let d = more.fold(z.desc.distance(self.eye), f32::min).min(self.others.distance(&z.desc));
        let part = if now { usize::MAX } else { PORTION };
        Ok(match s {
            State::Away if d <= z.desc.near => {
                let j = Job::begin(self, a, &z.desc)?;
                self.zones[k].need = j.need.clone();
                State::Coming(j, 0)
            }
            State::Coming(j, n) if !now && n < PATIENCE => State::Coming(j, n + 1),
            State::Coming(j, _) => {
                let mut p = j.finish(&z.desc)?;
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
                    let wired = |i: &u32| self.get(*i).is_some_and(|e| e.parts.is_some());
                    let new: Vec<u32> = ids.iter().map(|i| i.0).filter(wired).collect();
                    self.unwired.extend(new);
                    State::Here(own.into_iter().map(|id| (id, 0)).chain(ids).collect())
                }
            },
            State::Here(ids) if d > z.desc.near * SLACK + 20.0 => {
                let name = z.desc.scene.clone();
                self.leave_zone(&name);
                self.depart(k, wet);
                State::Leaving(ids.into_iter().map(|i| i.0).collect())
            }
            State::Leaving(mut ids) => {
                let rest = ids.split_off(ids.len().min(part));
                self.remove_all(&ids);
                if rest.is_empty() { State::Away } else { State::Leaving(rest) }
            }
            s => s,
        })
    }
    /// Boden und Licht zuerst, die Dinge folgen
    fn arrive(&mut self, k: usize, p: &mut Plot, wet: &mut bool) {
        let z = &mut self.zones[k];
        (z.scene, z.height) = (std::mem::take(&mut p.scene), p.height.take());
        *wet |= !z.scene.water.is_empty();
        let stuck = !z.scene.decal.is_empty();
        z.fields = p.fields.iter().map(|f| f.key).collect();
        self.fields.append(&mut p.fields);
        if let Some(h) = &z.height {
            self.height = Some(Arc::new(self.height.as_ref().map_or_else(|| h.clone(), |old| old.with(h))));
            self.phys.renew_soil();
        }
        if stuck {
            self.collect_decals();
        }
    }
    fn depart(&mut self, k: usize, wet: &mut bool) {
        self.announce(k, false);
        let z = &mut self.zones[k];
        let old = std::mem::take(&mut z.scene);
        *wet |= !old.water.is_empty();
        let gone = std::mem::take(&mut z.fields);
        self.fields.retain(|f| !gone.contains(&f.key));
        z.need = Default::default();
        if let (Some(h), Some(all)) = (z.height.take(), &self.height) {
            self.height = Some(Arc::new(all.without(&h)));
            self.phys.renew_soil();
        }
        if !old.decal.is_empty() {
            self.collect_decals();
        }
    }
    fn announce(&mut self, k: usize, here: bool) {
        let z = &self.zones[k];
        self.events.push(Event::Zone { name: z.desc.scene.clone(), here });
        self.others.zones.iter_mut().for_each(|n| n.push((k, here)));
        if let Some(e) = z.stand_in.and_then(|id| self.get_mut(id)) {
            e.visible = !here;
        }
    }
    /// Alles, was Licht, Wasser und Schwaden hat: die Szene selbst und ihre Zonen
    pub(crate) fn places(&self) -> impl Iterator<Item = &SceneDesc> {
        std::iter::once(&self.scene)
            .chain(self.zones.iter().map(|z| &z.scene))
            .chain(self.scape.iter().map(|s| &s.scene))
    }
    /// `wet`: Es gibt anderes Wasser. `now`: Es gilt schon in diesem Bild
    pub(super) fn tend_water(&mut self, wet: bool, now: bool) -> Result<()> {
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
    /// Was die Zonen auf der Karte brauchen: die, die da sind, und die, die kommen. Ändert sich nur mit `zone_key`.
    pub fn zone_needs(&self) -> (Needs, Needs) {
        let (mut here, mut coming) = (Needs::default(), Needs::default());
        for z in &self.zones {
            if let Some(n) = z.need.get() {
                if z.in_world() { &mut here } else { &mut coming }.add(n);
            }
        }
        (here, coming)
    }
    pub fn zone_key(&self) -> u64 {
        key_of(self.zones.iter().map(|z| (z.in_world(), z.need.get().is_some())))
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
