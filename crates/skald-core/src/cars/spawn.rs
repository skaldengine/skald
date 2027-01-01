use super::{Garage, Vehicle, belts::Belts, cabin::Cabin, model_of, noise::Noise, parts::Part};
use crate::{assets::Assets, scene::EntityDesc, world::World};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use skald_drive::{
    Car,
    car::Help,
    track::{Lap, walls::walls},
};
use skald_scene::cars::Make;
use std::{collections::BTreeSet, sync::Arc};

impl World {
    pub(crate) fn open_garage(&mut self, a: &Assets) -> Result<()> {
        if crate::FLAT {
            return Ok(());
        }
        if self.scene.track.is_none() && self.scene.fleet.is_empty() && self.scene.traffic.is_none() {
            return Ok(());
        }
        let surfaces = Arc::new(a.surfaces_of_cars()?);
        let track = match &self.scene.track {
            Some(n) => Some(a.track(n)?),
            None => None,
        };
        let mut g = Garage {
            surfaces,
            track: track.clone(),
            road: 0,
            cars: Default::default(),
            parked: Default::default(),
            help: self.scene.assist.unwrap_or_default().help(),
            marks: Default::default(),
            damp: None,
            known: Default::default(),
            beds: Default::default(),
            tape: None,
            streets: None,
            seed: self.rng.0,
        };
        if let Some(d) = track.as_ref().map(|t| &t.road.desc).filter(|d| d.on_land()) {
            let here = self.scene.land.as_deref();
            ensure!(
                here == Some(d.land.as_str()),
                "the track follows a road in the land '{}', but the scene says land = {here:?}",
                d.land
            );
        }
        if let Some(t) = track.filter(|t| !t.road.desc.on_land()) {
            let model = model_of(&t.name);
            let id = self.add("track", &model);
            g.road = id;
            let e = self.get_mut(id).context("the road")?;
            (e.pos, e.rot) = (Vec3::ZERO, Quat::IDENTITY);
            e.prev = e.xform();
            if !self.phys.has_mesh(&model) {
                self.phys.meshes.entry(model.clone()).or_default().tri = Some(a.solid_track(&t, &model)?);
            }
            self.phys.road(id, &model)?;
            let h = self.height.clone();
            for w in walls(&t.road, &|x, z| h.as_ref().map_or(0.0, |h| h.at(x, z))) {
                self.phys.road_walls(id, &w.blocks());
            }
        }
        self.garage = Some(Box::new(g));
        self.open_streets()
    }
    pub(crate) fn motorize(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        ensure!(!crate::FLAT, "cars are 3D, and this program plays 2D scenes only");
        let name = d.car.as_deref().unwrap_or_default();
        let make = self
            .scene
            .fleet
            .get(name)
            .with_context(|| format!("car '{name}' is not loaded. Add it to preload of the scene or of game.toml"))?
            .clone();
        self.check_livery(&make, d)?;
        let i = self.index(id).context("the entity is gone")?;
        let ground = d.ground.then(|| self.on_road(d.pos.x, d.pos.z)).flatten();
        let e = &mut self.entities[i];
        if let Some(y) = ground {
            e.pos.y = d.pos.y + y;
        }
        if e.model.is_empty() {
            e.model = make.desc.model.clone();
        }
        e.roams = true;
        if e.glow == 0.0 {
            e.glow = 1.0;
        }
        let mut paint = make.desc.paint.clone();
        paint.extend(d.paint.clone());
        if !paint.is_empty() {
            e.paint = Some(Arc::new(paint.clone()));
        }
        e.prev = e.xform();
        let (pos, rot) = (e.pos, e.rot);
        self.phys.car(id, &make.desc, pos, rot)?;
        let mut extra = |model: &str| -> Result<u32> {
            if model.is_empty() {
                return Ok(0);
            }
            let known = self.materials_of(model).to_vec();
            let paint = paint.iter().filter(|p| known.contains(p.0)).map(|p| (p.0.clone(), p.1.clone())).collect();
            self.spawn(&EntityDesc { model: model.into(), pos, paint, snow: d.snow, rt: d.rt, ..Default::default() })
        };
        let ends = [&make.desc.front, &make.desc.rear];
        let mut wheels = [0; 4];
        let mut calipers = [0; 4];
        for i in (0..4).filter(|i| make.desc.lean.is_none() || i % 2 == 0) {
            let left = i % 2 == 0;
            wheels[i] = extra(ends[i / 2].shown(true, left))?;
            calipers[i] = extra(ends[i / 2].shown(false, left))?;
        }
        let cabin = Cabin::new(&make.desc, &mut extra)?;
        let belts = Belts::new(&make.desc, &mut extra)?;
        let mut parts = vec![];
        for p in &make.desc.part {
            parts.push(Part::new(p, extra(&p.model)?));
        }
        let tyres = [&make.desc.front, &make.desc.rear].map(|a| a.tyre.clone());
        let mut car = Car::new(make.desc.clone(), &make.tyres, pos, rot);
        cabin.guard(self);
        let Some(g) = &mut self.garage else { return Ok(()) };
        car.help = Help::level(g.help);
        let line = g.track.as_ref().map(|t| t.line(make.desc.lane()));
        let v = Vehicle {
            stock: make.clone(),
            tunes: vec![],
            make,
            car,
            lap: Lap::default(),
            place: g.track.as_ref().and_then(|t| t.road.place(pos)),
            line,
            driver: None,
            guide: None,
            wheels,
            calipers,
            parts,
            cabin,
            belts,
            tyres,
            damage: 0.0,
            scars: Default::default(),
            wounds: Default::default(),
            frail: 0.0,
            hands: Default::default(),
            held: false,
            led: false,
            ahead: None,
            draft: 0.0,
            ghost: 0.0,
            lies: false,
            through: false,
            sent: (pos, rot, Vec3::ZERO, Vec3::ZERO),
            rest: Default::default(),
            since_crash: 1.0,
            aground: 0.0,
            bang: 0.0,
            noise: Noise::default(),
            ruts: [glam::Vec2::NAN; 4],
        };
        g.cars.insert(id, v);
        if let Some(mut g) = self.garage.take() {
            g.show(self);
            let fitted = g.cars.get(&id).map_or(Ok(()), |v| v.cabin.fit(self, &v.make.desc, &v.car));
            self.garage = Some(g);
            fitted.with_context(|| format!("cars/{name}.toml, [[wiper]]"))?;
        }
        for t in self.car(id).map_or_else(Vec::new, |v| v.things().collect()) {
            self.get_mut(t).into_iter().for_each(|e| e.prev = e.xform());
        }
        Ok(())
    }
    fn check_livery(&self, make: &Make, d: &EntityDesc) -> Result<()> {
        let models = make.models().chain([&d.model]);
        let all: BTreeSet<&String> = models.flat_map(|m| self.materials_of(m)).collect();
        let own = d.paint.iter().filter(|p| !all.is_empty() && make.desc.paint.get(p.0) != Some(p.1));
        for (from, to) in own {
            ensure!(all.contains(from), "paint: car '{}' has no material '{from}'. Available: {all:?}", make.name);
            ensure!(self.materials.contains(to), "paint: material '{to}' is missing in materials.toml");
        }
        Ok(())
    }
    pub(crate) fn scrap(&mut self, id: u32) {
        let Some(v) = self.garage.as_mut().and_then(|g| g.forget(id)) else { return };
        for t in v.things() {
            self.remove(t);
        }
        v.noise.silence(id, &mut self.audio);
    }
}
impl Garage {
    fn forget(&mut self, id: u32) -> Option<Vehicle> {
        self.marks.forget(id);
        self.cars.remove(&id).or_else(|| self.parked.remove(&id))
    }
    pub(crate) fn repainted(&mut self, thing: u32) {
        self.known.remove(&thing);
    }
    pub fn dice(&mut self) -> u64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.seed >> 16
    }
}
