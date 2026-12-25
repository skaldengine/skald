//! Räume: wer hineingeht, und was darin auf lose Dinge wirkt.
use super::{Stir, Yard, join::end_in};
use crate::{
    phys::End,
    scene::VolumeDesc,
    tally,
    world::{CHAR, Entity, Event, LOOSE, World},
};
use anyhow::Result;
use glam::{Quat, Vec3};
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct Volume {
    pub id: u32,
    pub desc: VolumeDesc,
    pub inside: BTreeSet<u32>,
    /// Ding, mit dem er umzieht und geht, und wo es war, als er zuletzt mitzog
    pub on: Option<(u32, Vec3, Quat)>,
}

struct Mover {
    place: usize,
    feet: Vec3,
    tall: f32,
}

impl Yard {
    /// Zur Luft `base`, die überall weht, kommt an dieser Stelle die der Räume
    pub(in crate::world) fn air(&self, base: Vec3, p: Vec3) -> Vec3 {
        self.volumes.iter().filter(|v| v.desc.on).fold(base, |w, v| w + v.desc.air(p))
    }
}
impl World {
    pub fn volume(&mut self, desc: VolumeDesc) -> Result<u32> {
        desc.check()?;
        let id = self.new_id();
        self.yard.volumes.push(Volume { id, desc, inside: BTreeSet::new(), on: None });
        Ok(id)
    }
    /// Wind an einer Stelle: der der Szene oder ihres Wetters und der aller Räume
    pub fn wind_at(&self, p: Vec3) -> Vec3 {
        self.yard.air(self.wind(), p)
    }
    /// Räume eines Prefabs dorthin, wo es jetzt steht
    pub(super) fn carry_volumes(&mut self) {
        let Self { yard, entities, .. } = self;
        for v in &mut yard.volumes {
            if let Some((id, p, q)) = &mut v.on
                && let Some(now) = end_in(entities, End { id: *id, bone: None })
                && now != (*p, *q)
            {
                v.desc.carry((*p, *q), now);
                (*p, *q) = now;
            }
        }
    }
    /// Kräfte der Räume auf lose Körper
    pub(super) fn draw_volumes(&mut self) {
        let (dt, g0) = (self.dt, self.phys.rules.gravity);
        let list: Vec<&VolumeDesc> = self.yard.volumes.iter().map(|v| &v.desc).filter(|d| d.on && d.acts()).collect();
        if list.is_empty() || dt <= 0.0 {
            return;
        }
        self.phys.sway(|p, vel, area_per_kg| {
            let mut dv = Vec3::ZERO;
            for d in &list {
                let k = d.share(p);
                if k <= 0.0 {
                    continue;
                }
                dv += d.gravity.map_or(Vec3::ZERO, |g| (g - g0) * k * dt);
                dv += (d.pos - p).normalize_or_zero() * d.pull * k * dt;
                dv -= vel * (1.0 - (-d.drag * k * dt).exp());
                let air = d.air(p);
                if air != Vec3::ZERO {
                    // Staudruck: halbe Luftdichte mal Fläche mal Quadrat der Geschwindigkeit
                    let rel = air - vel;
                    dv += rel * (0.6 * area_per_kg() * rel.length() * dt).min(0.5);
                }
            }
            dv
        });
    }
    fn movers(&self) -> Vec<Mover> {
        let moves = |e: &Entity| e.char.is_some() || e.body.as_ref().is_some_and(|b| b.on && b.mass > 0.0);
        let one = |place: usize| {
            let e = &self.entities[place];
            let tall = e.char.as_ref().map_or(0.0, |c| c.desc.height * e.scale.y);
            moves(e).then_some(Mover { place, feet: e.pos, tall })
        };
        self.entities.places(CHAR | LOOSE).filter_map(one).collect()
    }
    /// Wer ist wo? Meldet jeden, der einen Raum betritt oder verlässt.
    pub(super) fn watch_volumes(&mut self) {
        let mut news = vec![];
        let movers = if self.yard.volumes.iter().any(|v| v.desc.on) { self.movers() } else { vec![] };
        for v in &mut self.yard.volumes {
            let d = &v.desc;
            let mut now = BTreeSet::new();
            let size = d.size.iter().map(|s| s * s).sum::<f32>().sqrt() * 1.001 + 0.01;
            let near = |m: &&Mover| m.feet.distance_squared(d.pos) <= (size + m.tall.abs() * 0.5).powi(2);
            for m in movers.iter().filter(|_| d.on).filter(near) {
                tally::add("asked whether inside", 1);
                let e = &self.entities[m.place];
                if !(d.only.is_empty() || d.only.iter().any(|t| e.tags.contains(t))) {
                    continue;
                }
                // Eine Figur ist drin, wenn es ihre Füße oder ihre Mitte sind
                if [0.5, 0.06].iter().any(|h| d.depth(m.feet + Vec3::Y * m.tall * *h) > 0.0) {
                    now.insert(e.id);
                }
            }
            let name = v.desc.name.clone();
            news.extend(now.difference(&v.inside).map(|w| (name.clone(), *w, true)));
            news.extend(v.inside.difference(&now).map(|w| (name.clone(), *w, false)));
            v.inside = now;
        }
        self.events.extend(news.into_iter().map(|(name, who, here)| Event::Stir(Stir::Volume { name, who, here })));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn a_volume_asks_only_who_is_near() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let crate_at = |k: usize| {
            format!("pos = [{}, 0, 0]\nmass = 5\ncollider = {{ shape = \"box\", size = [0.2, 0.2, 0.2] }}", k * 10)
        };
        let ids: Vec<u32> = (0..60).map(|k| w.spawn(&toml::from_str(&crate_at(k)).unwrap()).unwrap()).collect();
        for k in 0..60 {
            let d = format!("size = [1, 1, 1]\nrot = [0, 45, 0]\npos = [{}, 0.5, 0]", k * 10);
            w.volume(toml::from_str(&d).unwrap()).unwrap();
        }
        assert_eq!(tally::count("asked whether inside", || w.watch_volumes()), 60);
        let inside: Vec<u32> = w.yard.volumes.iter().flat_map(|v| v.inside.iter().copied()).collect();
        assert_eq!(inside, ids);
        w.entities[7].pos = Vec3::new(20.0, 0.3, 0.0);
        w.watch_volumes();
        assert!(w.yard.volumes[7].inside.is_empty() && w.yard.volumes[2].inside.len() == 2);
    }
    #[test]
    fn the_weather_and_a_fan_blow_together() {
        let mut s = SceneDesc::default();
        s.weather = Some(toml::from_str("state = \"storm\"").unwrap());
        let mut w = World::new(&Assets::bare(), "bare", s, 1).unwrap();
        let storm = w.wind_at(Vec3::ZERO);
        assert!(storm.length() > 8.0 && storm == w.wind(), "{storm}");
        w.volume(toml::from_str("size = [1, 1, 1]\nwind = [0, 5, 0]").unwrap()).unwrap();
        assert!(w.wind_at(Vec3::ZERO).y > 4.9 && w.wind_at(Vec3::X * 9.0) == storm);
    }
}
