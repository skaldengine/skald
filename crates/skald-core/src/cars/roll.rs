//! Alle Autos fahren ihr Stück: Was unter den Rädern liegt, gilt für jedes in diesem Bild gleich.
use super::{
    Garage, Track, Vehicle,
    damp::Drier,
    floor::Floor,
    soil::{self, Beds, Names},
};
use crate::{phys::spin_between, tally, world::World};
use glam::{Quat, Vec3};
use skald_drive::{Air, Pedals, Surfaces};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// So nah dürfen Autos an festen Dingen sein, bevor Räder danach tasten
const REACH: f32 = 1.2;

/// Boden und Luft eines Bildes
pub(super) struct Way {
    wind: Vec3,
    surfaces: Arc<Surfaces>,
    track: Option<Arc<Track>>,
    soil: u8,
    snow: [f32; 2],
    white: u8,
    beds: RefCell<Beds>,
    asked: RefCell<BTreeSet<u32>>,
    damp: Option<Box<Drier>>,
}
impl Way {
    pub fn new(g: &mut Garage, w: &World) -> Self {
        let surfaces = g.surfaces.clone();
        let soil = surfaces.find(soil::for_cars(&w.scene.sound.ground)).unwrap_or(0);
        Self {
            wind: w.wind(),
            track: g.track.clone().filter(|t| !t.road.desc.on_land()),
            soil,
            snow: soil::snow(w),
            white: surfaces.find("snow").unwrap_or(soil),
            beds: RefCell::new(std::mem::take(&mut g.beds)),
            asked: RefCell::default(),
            damp: g.damp.take(),
            surfaces,
        }
    }
    /// Ein Auto fährt `dt` Sekunden, ohne auf Wände zu achten
    pub fn step(&self, v: &mut Vehicle, known: &BTreeMap<u32, u8>, w: &World, dt: f32) {
        v.feel();
        let c = &mut v.car;
        // Ohne Ort lässt sich auch kein Boden suchen
        let ill = c.mend();
        let wanted = c.pedals;
        if v.held {
            c.pedals = Pedals { hand: 1.0, clutch: 1.0, brake: 0.0, ..wanted };
        }
        let reach = Vec3::splat(v.make.desc.size[0] * 0.5 + REACH + c.s.vel.length() * dt);
        let mid = c.s.pos.as_vec3();
        let floor = Floor {
            road: self.track.as_ref().map(|t| &t.road),
            last: Cell::new(f32::NAN),
            phys: &w.phys,
            height: w.height.as_deref(),
            known,
            land: w.scape.as_ref().map(|s| &*s.country),
            beds: &self.beds,
            names: Names { all: &self.surfaces, heard: &w.book.surfaces, soil: self.soil },
            snow: self.snow,
            white: self.white,
            asked: &self.asked,
            solid: w.phys.solid_in(mid - reach, mid + reach),
            wet: w.weather.wet.clamp(0.0, 1.0),
            puddles: w.weather.puddles,
            damp: self.damp.as_ref().map(|d| &d.map),
        };
        c.step(dt, &floor, &self.surfaces, &Air { wind: self.wind, draft: v.draft });
        c.pedals = wanted;
        c.out.mended |= ill;
        v.soil(&self.surfaces, dt);
    }
    /// Was dabei gelernt wurde, gilt auch später
    pub fn done(self, g: &mut Garage, w: &World) {
        g.beds = self.beds.into_inner();
        g.damp = self.damp;
        for who in self.asked.into_inner() {
            let kind = w.get(who).and_then(|e| soil::of_thing(w, &self.surfaces, e)).unwrap_or(0);
            g.known.insert(who, kind);
        }
    }
}
impl Garage {
    pub(super) fn roll(&mut self, w: &mut World) {
        let dt = w.dt;
        self.ghosts(w);
        let way = Way::new(self, w);
        for (id, v) in &mut self.cars {
            if v.led {
                let (pos, rot) = (v.car.origin(), v.car.s.rot);
                w.phys.car_send(*id, pos, rot, Vec3::ZERO, Vec3::ZERO);
                v.sent = (pos, rot, Vec3::ZERO, Vec3::ZERO);
                continue;
            }
            let mid = v.make.desc.middle();
            if v.steps_ahead(dt) {
                // Sein Weg steht schon fest. Andere stoßen auf das Stück, das es zuletzt fuhr
                let s = &v.car.s;
                let (vel, spin) = (s.vel, s.spin);
                let turned = (Quat::from_scaled_axis(-spin * dt) * s.rot).normalize();
                let origin = (s.pos - (vel * dt + turned * mid).as_dvec3()).as_vec3();
                w.phys.car_send(*id, origin, turned, vel, spin);
                v.sent = (v.car.origin(), v.car.s.rot, vel, spin);
                continue;
            }
            if v.rests(*id, w) {
                v.wait(dt);
                let (pos, rot) = (v.car.origin(), v.car.s.rot);
                w.phys.car_send(*id, pos, rot, Vec3::ZERO, Vec3::ZERO);
                v.sent = (pos, rot, Vec3::ZERO, Vec3::ZERO);
                continue;
            }
            let (from, turned) = (v.car.s.pos, v.car.s.rot);
            tally::add("a car drives on", 1);
            way.step(v, &self.known, w, dt);
            // Umgesetzt, nicht gefahren
            let (from, turned) = if v.car.out.mended { (v.car.s.pos, v.car.s.rot) } else { (from, turned) };
            // Mittleres Tempo über die kleinen Schritte: Damit landet der Körper der Engine genau hier
            let vel = ((v.car.s.pos - from) / dt as f64).as_vec3();
            let spin = spin_between(turned, v.car.s.rot, dt);
            let origin = (from - (turned * mid).as_dvec3()).as_vec3();
            w.phys.car_send(*id, origin, turned, vel, spin);
            v.sent = (v.car.origin(), v.car.s.rot, vel, spin);
        }
        // Gewicht auf losen Teilen und Belag neuer Dinge
        for (_, v) in self.cars.iter().filter(|(_, v)| v.car.out.wheels.iter().any(|o| o.who > 0)) {
            for o in v.car.out.wheels.iter().filter(|o| o.touching && o.who > 0) {
                w.phys.load(o.who, o.at, -o.force * dt);
            }
        }
        way.done(self, w);
    }
}
