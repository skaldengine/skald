//! Ein Bild von Anfang bis Ende: welche Schritte in welcher Reihenfolge laufen. Jeder Schritt hat seine eigene Datei.
mod composite;
mod data;
mod denoise;
mod eye;
mod figures;
mod fog;
mod geometry;
mod instances;
mod later;
mod lighting;
mod mips;
mod particles;
mod pipes;
mod post;
mod pyramid;
mod rays;
mod sieve;
mod skin;
mod sky;
mod snap;
mod targets;
mod tracks;
mod ui;
mod upscale;
mod water;
mod weather;
mod world;

pub use eye::Last;
pub use rays::Finder;
pub use sieve::Counts;
pub use snap::SNAP;
pub use targets::{Inner, Targets, inner};

use crate::{Look, MAX_INST, Quality, Renderer, View};
use anyhow::{Context, Result};
use eye::Eye;
use geometry::Task;
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Pipelines};
use std::sync::Arc;

/// Alle Schritte mit dem, was sie von Bild zu Bild behalten. Die Reihenfolge hier ist die der Pipelines.
pub struct Passes {
    pub(crate) geometry: geometry::Geometry,
    figures: figures::Figures,
    lighting: lighting::Lighting,
    denoise: denoise::Denoise,
    pub skin: skin::Skin,
    sky: sky::Sky,
    fog: fog::Fog,
    composite: composite::Composite,
    particles: particles::Particles,
    tracks: tracks::Tracks,
    upscale: upscale::Upscale,
    post: post::Post,
    pub water: water::Water,
    pub weather: weather::Weather,
    ui: ui::Ui,
    pub snap: snap::Snap,
    world: world::World,
}
impl Passes {
    /// Platz für das, was Stufe und Geschmack verlangen. `live`: Er darf ein paar Bilder später kommen
    pub fn fit(&mut self, gpu: &Arc<Gpu>, r: &Wish, n: u64, live: bool) -> Result<()> {
        self.fog.fit(gpu, r.quality.fog, n, live)?;
        self.post.fit(gpu, r.out, &r.look, live)
    }
    /// Meldet alle Pipelines an. Übersetzt werden sie danach gemeinsam mit [`Pipelines::refresh`].
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            geometry: geometry::Geometry::new(gpu, pl)?,
            figures: figures::Figures::new(pl),
            lighting: lighting::Lighting::new(pl),
            denoise: denoise::Denoise::new(pl),
            skin: skin::Skin::new(pl),
            sky: sky::Sky::new(gpu, pl)?,
            fog: fog::Fog::new(gpu, pl)?,
            composite: composite::Composite::new(pl),
            particles: particles::Particles::new(pl),
            tracks: tracks::Tracks::new(gpu, pl)?,
            upscale: upscale::Upscale::new(pl),
            post: post::Post::new(gpu, pl)?,
            water: water::Water::new(pl),
            weather: weather::Weather::new(pl),
            ui: ui::Ui::new(pl),
            snap: Default::default(),
            world: world::World::new(gpu)?,
        })
    }
    /// Spuren im Schnee ziehen mit um, siehe [`Renderer::shift`]
    pub fn shift(&mut self, by: Vec3) {
        self.tracks.center += Vec2::new(by.x, by.z);
        self.water.shift(Vec2::new(by.x, by.z));
        self.weather.shift(Vec2::new(by.x, by.z));
    }
}

/// Wofür [`Passes::fit`] Platz schaffen soll
pub struct Wish {
    pub quality: Quality,
    pub look: Look,
    pub out: [u32; 2],
}

/// Was jeder Schritt sehen darf
pub struct Ctx<'a> {
    v: &'a View,
    t: &'a Targets,
    pl: &'a Pipelines,
    /// Adresse der Rahmendaten, siehe `data.rs`
    f: u64,
    /// Welche Hälfte der Bilderpaare zu diesem und welche zum letzten Bild gehört
    cur: usize,
    old: usize,
    /// Anteil von allem, was in Massen fliegt
    crowd: f32,
    /// Bild mit dem Licht in der Haut, siehe `skin.rs`
    skin: u32,
}

impl Renderer {
    pub(crate) fn record(&mut self, cmd: &mut Cmd, v: &View) -> Result<()> {
        if self.live {
            self.res.stream.answers(self.passes.geometry.sieve.answers(self.n), self.n);
        }
        self.res.stream(cmd, self.n)?;
        self.fields.prepare(&mut self.res, v, self.n, !self.live)?;
        self.res.sync(cmd);
        let t = self.t.as_ref().context("there are no render targets")?;
        let (cur, old) = ((self.n & 1) as usize, 1 - (self.n & 1) as usize);
        self.stats = self.passes.geometry.sieve.counts(self.n);
        // 1 = alles neu, 2 = nur die Verläufe in Renderauflösung (dynamische Auflösung)
        let reset = if v.cut { 1 } else { self.reset_next };
        self.reset_next = 0;
        let eye = Eye::new(&v.cam, t, self.quality.lod * self.res.stream.rough(), self.n);
        if self.n == 0 || reset == 1 {
            (self.last.vp, self.last.cam) = (eye.vp_clean, eye.pos);
        }
        let things = &v.instances[..v.instances.len().min(MAX_INST as usize)];
        let skins = figures::place(&mut self.res, things, &eye, self.n)?;
        figures::faces(cmd, &mut self.res, &skins, self.n);
        let mut inst = instances::table(cmd, &self.res, &v.cam, things, &skins);
        let mut rays = rays::things(&mut self.res, &eye, things, &skins, &mut inst, self.n);
        self.fields.near.refresh(&self.res, v);
        rays::copies(&mut self.res, &eye, &mut self.fields.near, &mut inst, &mut rays, self.n);
        let fields = self.fields.list(cmd, &self.res, v);
        let mut rows = [inst.len() as u32, 0];
        let table = if fields.at == 0 {
            cmd.data(&inst)
        } else {
            self.passes.geometry.sieve.allow_fields(&self.gpu)?;
            let (t, room) = self.fields.table(&self.gpu, inst.len(), self.stats.copies)?;
            rows[1] = room;
            cmd.barrier();
            cmd.upload(t, 0, &inst);
            cmd.barrier();
            t.addr
        };
        let shift = self.passes.tracks.follow(eye.pos, self.trail_fresh);
        let data = self.data(cmd, v, &eye, table, reset);

        let (t, crowd) = (self.t.as_ref().unwrap(), self.quality.particles);
        let skin = self.passes.skin.tex(t, things.iter().any(|i| self.res.has_skin(i.mesh)));
        let x = Ctx { v, t, pl: &self.pipelines, f: cmd.data(&[data]), cur, old, crowd, skin };
        let p = &mut self.passes;
        p.weather.fine = self.quality.weather;
        cmd.scope("tracks+sky", |cmd| {
            p.tracks.record(cmd, &x, shift);
            p.weather.before(cmd, &x);
            p.sky.record(cmd, &x);
            cmd.sampled(&[&p.sky.img, p.tracks.now(cur)]);
            p.weather.ambient(cmd, &x);
        });
        self.trail_fresh = false;
        cmd.scope("characters+world", |cmd| {
            p.figures.record(cmd, &x, &self.res, &skins);
            p.world.record(cmd, &self.res, &skins, &rays, self.n);
        });
        figures::settle(&mut self.res, &skins);
        p.weather.shelter(cmd, &x);

        let depth = self.res.meshes.iter().map(|m| m.depth).max().unwrap_or(1);
        let task = Task { things: things.len() as u32, rows, depth, fields };
        p.geometry.record(cmd, &x, &task, self.n);
        p.lighting.record(cmd, &x, self.quality.gi, self.quality.sparse());
        p.denoise.record(cmd, &x, self.quality.denoise);
        p.skin.record(cmd, &x);
        p.fog.record(cmd, &x, &p.sky);
        p.weather.view(cmd, &x);
        p.composite.record(cmd, &x, &p.fog, &p.sky);
        p.weather.stars(cmd, &x);
        p.water.record(cmd, &x, &p.fog);
        p.particles.record(cmd, &x, &p.water, &p.weather);
        p.upscale.record(cmd, &x);
        cmd.scope("post", |cmd| {
            let rest = p.post.record(cmd, &x, &self.quality, &self.look, self.hdr);
            p.snap.record(cmd, &x.t.full.ldr, self.n)?;
            p.ui.record(cmd, &x, self.font)?;
            rest.into_iter().for_each(|look| p.post.display(cmd, &x, look));
            anyhow::Ok(())
        })?;
        self.last = Last { vp: eye.vp_clean, inv: eye.vp.inverse(), cam: eye.pos };
        Ok(())
    }
}
