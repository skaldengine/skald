mod ask;
mod lamps;
mod lay;
mod loose;
mod pose;
mod show;
mod watch;

use super::Make;
use crate::{
    scene::EntityDesc,
    world::{AudioCmd, Event, Ring, World},
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use skald_drive::street::{Flow, Kind, Net, TrafficDesc};
use std::sync::Arc;

#[derive(Debug)]
struct Sort {
    make: Arc<Make>,
    far: String,
    paint: Vec<(String, Vec<String>)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum How {
    #[default]
    Away,
    Far,
    Near,
}
#[derive(Clone, Debug, Default)]
struct Seen {
    how: How,
    thing: u32,
    slide: Option<(Vec3, Quat)>,
    loose: f32,
    hit: bool,
    still: f32,
}
#[derive(Clone)]
pub struct Streets {
    pub desc: Arc<TrafficDesc>,
    sorts: Arc<[Sort]>,
    pub flow: Flow,
    seen: Vec<Seen>,
    lamps: Vec<lamps::Lamp>,
    dark: bool,
    begun: bool,
    pub runs: bool,
}

impl World {
    pub(super) fn open_streets(&mut self) -> Result<()> {
        let Some(d) = self.scene.traffic.clone() else { return Ok(()) };
        let s = Streets::open(self, d).with_context(|| format!("scenes/{}.toml, [traffic]", self.scene_name))?;
        if let Some(g) = &mut self.garage {
            g.streets = Some(Box::new(s));
        }
        Ok(())
    }
    pub(super) fn tend_traffic(&mut self) {
        if self.dt > 1e-5 {
            self.on_streets(|s, w| s.step(w));
        }
    }
    pub fn on_streets<T>(&mut self, f: impl FnOnce(&mut Streets, &mut World) -> T) -> Option<T> {
        let mut s = self.garage.as_mut()?.streets.take()?;
        let out = f(&mut s, self);
        if let Some(g) = &mut self.garage {
            g.streets = Some(s);
        }
        Some(out)
    }
}
impl Streets {
    fn open(w: &mut World, d: TrafficDesc) -> Result<Self> {
        let net = Arc::new(Net::build(&lay::lays(w, &d)?, &d)?);
        let mut sorts = vec![];
        for c in &d.car {
            let make = w.scene.fleet.get(&c.car).with_context(|| format!("the car '{}' is not loaded", c.car))?.clone();
            let paint: Vec<_> = c.paint.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            for (part, all) in &paint {
                for m in all {
                    let paint = [(part.clone(), m.clone())].into();
                    let d = EntityDesc { model: make.desc.model.clone(), paint, ..Default::default() };
                    w.check_paint(&d).with_context(|| format!("[[traffic.car]] '{}'", c.car))?;
                }
            }
            sorts.push(Sort { make, far: c.far.clone(), paint });
        }
        let kind = |s: &Sort| {
            let c = &s.make.desc;
            Kind { long: c.size[0] * 0.5, half: c.size[1] * 0.5, pull: if c.mass > 3500.0 { 1.2 } else { 2.2 } }
        };
        let kinds: Vec<Kind> = sorts.iter().map(kind).collect();
        let shares: Vec<f32> = d.car.iter().map(|c| c.share).collect();
        let count = d.count.map_or((d.density * net.length / 1000.0).round() as usize, |n| n as usize);
        let flow = Flow::new(net, kinds, &shares, count, d.seed);
        let lamps = lamps::plant(w, &flow.net, &d)?;
        let seen = vec![Seen::default(); flow.agents.len()];
        let (dark, begun, runs) = (false, false, true);
        Ok(Self { desc: Arc::new(d), sorts: sorts.into(), flow, seen, lamps, dark, begun, runs })
    }
    fn step(&mut self, w: &mut World) {
        if !self.runs {
            return;
        }
        if w.others.follows() {
            self.flow.now += f64::from(w.dt);
            return self.light(w);
        }
        if !self.begun {
            let old: Vec<u32> = w.entities.iter().filter(|e| e.tags.iter().any(|t| t == TAG)).map(|e| e.id).collect();
            old.into_iter().for_each(|id| w.remove(id));
        }
        let eyes = self.watchers(w);
        let things = self.things(w, &eyes);
        self.settle(w, &eyes, &things);
        self.flow.step(w.dt, &things);
        self.release(w, &things);
        self.show(w, &eyes);
        self.light(w);
        self.honk(w);
        self.begun = true;
    }
    fn honk(&mut self, w: &mut World) {
        for n in std::mem::take(&mut self.flow.notes) {
            let Some(s) = self.seen.get(n.0).filter(|s| s.how == How::Near) else { continue };
            let Some(pos) = w.get(s.thing).map(|e| e.pos + Vec3::Y * 0.6) else { continue };
            let (kind, name, value) = ("honk", String::new(), 0.0);
            w.events.push(Event::Note { kind, who: s.thing, by: 0, pos, name, value });
            if !self.desc.horn.is_empty() {
                let how = Ring { pos: Some(pos), range: Some(140.0), ..Ring::default() };
                w.audio.push(AudioCmd::Play { name: self.desc.horn.clone(), how });
            }
        }
    }
    pub fn near(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.seen.iter().enumerate().filter(|(_, s)| s.how == How::Near).map(|(i, s)| (i, s.thing))
    }
    pub fn give(&mut self, w: &mut World, id: u32) -> bool {
        let Some((i, _)) = self.near().find(|n| n.1 == id) else { return false };
        self.seen[i] = Seen::default();
        if let Some(e) = w.get_mut(id) {
            e.tags.retain(|t| t != TAG);
        }
        if let Some(v) = w.car_mut(id) {
            v.led = false;
        }
        let eyes = self.watchers(w);
        self.elsewhere(i, &eyes);
        true
    }
    fn elsewhere(&mut self, i: usize, eyes: &[Vec3]) {
        self.seen[i] = Seen::default();
        self.flow.agents[i].loose = !self.flow.recycle(i, eyes, self.desc.far);
    }
}
const TAG: &str = "traffic";
