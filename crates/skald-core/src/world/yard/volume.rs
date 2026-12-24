//! Räume: wer hineingeht, und was darin auf lose Dinge wirkt.
use super::{Stir, join::end_in};
use crate::{
    phys::End,
    scene::VolumeDesc,
    world::{CHAR, Event, LOOSE, World},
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

impl World {
    pub fn volume(&mut self, desc: VolumeDesc) -> Result<u32> {
        desc.check()?;
        let id = self.new_id();
        self.yard.volumes.push(Volume { id, desc, inside: BTreeSet::new(), on: None });
        Ok(id)
    }
    /// Wind an einer Stelle: der der Szene und der aller Räume
    pub fn wind_at(&self, p: Vec3) -> Vec3 {
        let base = Vec3::new(1.6, 0.0, 0.7) * self.scene.env.wind;
        self.yard.volumes.iter().filter(|v| v.desc.on).fold(base, |w, v| w + v.desc.air(p))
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
    /// Wer ist wo? Meldet jeden, der einen Raum betritt oder verlässt.
    pub(super) fn watch_volumes(&mut self) {
        let mut news = vec![];
        for v in &mut self.yard.volumes {
            let d = &v.desc;
            let mut now = BTreeSet::new();
            for e in self.entities.of(CHAR | LOOSE).filter(|_| d.on) {
                let moves = e.char.is_some() || e.body.as_ref().is_some_and(|b| b.on && b.mass > 0.0);
                if !moves || !(d.only.is_empty() || d.only.iter().any(|t| e.tags.contains(t))) {
                    continue;
                }
                let tall = e.char.as_ref().map_or(0.0, |c| c.desc.height * e.scale.y);
                // Eine Figur ist drin, wenn es ihre Füße oder ihre Mitte sind
                if [0.5, 0.06].iter().any(|h| d.depth(e.pos + Vec3::Y * tall * *h) > 0.0) {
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
