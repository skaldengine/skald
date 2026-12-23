//! Ein Bild von Anfang bis Ende: welche Schritte in welcher Reihenfolge laufen. Jeder Schritt hat seine eigene Datei.
mod composite;
mod contact;
mod data;
mod denoise;
mod develop;
#[cfg(feature = "editor")]
mod editor;
mod effects;
mod eye;
mod figures;
pub(crate) mod flat;
mod fog;
mod framegen;
mod geometry;
mod indirect;
mod instances;
mod later;
mod lighting;
mod mips;
mod motes;
mod particles;
mod pipes;
mod plan;
mod post;
mod pyramid;
mod rays;
mod reference;
mod rubber;
mod sieve;
mod skin;
mod sky;
mod snap;
mod targets;
mod tracks;
mod ui;
mod upscale;
mod volumes;
mod water;
mod weather;
mod world;

pub use eye::Last;
pub use indirect::RoomGpu;
pub use rays::Finder;
pub use sieve::{CLUSTERS, Counts};
pub use snap::SNAP;
pub use targets::{Inner, Targets, Want};
pub use upscale::{Libraries, Method};

use crate::{Look, MAX_INST, Quality, Renderer, View, land::LandGpu};
use anyhow::{Context, Result};
use eye::Eye;
use geometry::Task;
use glam::{Vec2, Vec3};
use instances::Scene;
use skald_gpu::{Cmd, Gpu, Pipelines};
use std::sync::Arc;

/// Alle Schritte mit dem, was sie von Bild zu Bild behalten. Die Reihenfolge hier ist die der Pipelines.
pub struct Passes {
    pub(crate) geometry: geometry::Geometry,
    figures: figures::Figures,
    pub(crate) indirect: indirect::Indirect,
    pub(crate) lighting: lighting::Lighting,
    denoise: denoise::Denoise,
    reference: reference::Reference,
    pub skin: skin::Skin,
    sky: sky::Sky,
    fog: fog::Fog,
    composite: composite::Composite,
    pub effects: effects::Effects,
    volumes: volumes::Volumes,
    pub contact: contact::Contact,
    particles: particles::Particles,
    motes: motes::Motes,
    tracks: tracks::Tracks,
    plan: plan::Plans,
    pub upscale: upscale::Upscale,
    post: post::Post,
    pub water: water::Water,
    pub framegen: framegen::FrameGen,
    pub weather: weather::Weather,
    rubber: rubber::RubberMap,
    ui: ui::Ui,
    #[cfg(feature = "editor")]
    pub editor: editor::Editor,
    pub snap: snap::Snap,
    world: world::World,
}
impl Passes {
    /// Platz für das, was Stufe und Geschmack verlangen. `live`: Er darf ein paar Bilder später kommen
    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, r: &Wish, n: u64, live: bool) -> Result<()> {
        self.fog.fit(gpu, r.quality.fog, n, live)?;
        self.post.fit(gpu, v, r, live)
    }
    /// Meldet alle Pipelines an. Übersetzt werden sie danach gemeinsam mit [`Pipelines::refresh`].
    pub fn new(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            geometry: geometry::Geometry::new(gpu, pl)?,
            figures: figures::Figures::new(pl),
            indirect: indirect::Indirect::new(pl),
            lighting: lighting::Lighting::new(gpu, pl)?,
            denoise: denoise::Denoise::new(pl),
            reference: reference::Reference::new(pl),
            skin: skin::Skin::new(pl),
            sky: sky::Sky::new(gpu, pl)?,
            fog: fog::Fog::new(gpu, pl)?,
            composite: composite::Composite::new(pl),
            effects: effects::Effects::new(gpu, pl)?,
            volumes: volumes::Volumes::new(pl),
            contact: contact::Contact::new(pl),
            particles: particles::Particles::new(pl),
            motes: motes::Motes::new(pl),
            tracks: tracks::Tracks::new(gpu, pl)?,
            plan: Default::default(),
            upscale: upscale::Upscale::new(pl, gpu),
            post: post::Post::new(gpu, pl)?,
            water: water::Water::new(pl),
            framegen: framegen::FrameGen::new(pl),
            weather: weather::Weather::new(pl),
            rubber: Default::default(),
            ui: ui::Ui::new(pl),
            #[cfg(feature = "editor")]
            editor: editor::Editor::new(gpu, pl)?,
            snap: Default::default(),
            world: world::World::new(gpu)?,
        })
    }
    /// Für `probe.rs`
    pub fn visible(&self) -> &skald_gpu::Buffer {
        self.geometry.clusters()
    }
    /// Spuren im Schnee ziehen mit um, siehe [`Renderer::shift`]
    pub fn shift(&mut self, by: Vec3) {
        self.tracks.center += Vec2::new(by.x, by.z);
        self.water.shift(Vec2::new(by.x, by.z));
        self.weather.shift(Vec2::new(by.x, by.z));
        self.effects.shift(by);
        self.contact.shift();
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
    eye: &'a Eye,
    last: &'a Last,
    /// 1: Dieses Bild schließt an keines an, 2: nur die Verläufe in Renderauflösung beginnen neu
    reset: u32,
    /// Adresse der gemessenen Belichtung
    expo: u64,
    /// Anteil von allem, was in Massen fliegt
    crowd: f32,
    /// Bild mit dem Licht in der Haut, siehe `skin.rs`
    skin: u32,
}

impl Renderer {
    pub(crate) fn record(&mut self, cmd: &mut Cmd, v: &View) -> Result<()> {
        // Was kommt und geht, zählt nach dieser Uhr: `n` darf zurückspringen, siehe `steady`
        let now = self.clock;
        if self.live {
            self.res.stream.answers(self.passes.geometry.sieve.answers(now), now);
        }
        self.res.stream(cmd, now)?;
        self.fields.prepare(&mut self.res, v, now, !self.live)?;
        self.res.sync(cmd);
        if v.land.is_some() {
            self.passes.geometry.want_land(&mut self.pipelines)?;
        }
        let t = self.t.as_ref().context("there are no render targets")?;
        let (cur, old) = ((self.n & 1) as usize, 1 - (self.n & 1) as usize);
        self.stats = self.passes.geometry.sieve.counts(now);
        self.contrast = self.passes.post.develop.contrast(self.n);
        // 1 = alles neu, 2 = nur die Verläufe in Renderauflösung (dynamische Auflösung)
        let reset = if v.cut { 1 } else { self.reset_next };
        self.reset_next = 0;
        let lod = self.quality.lod * self.res.stream.rough();
        let eye = Eye::new(&v.cam, t, lod, self.n, if self.reference == 2 { 64 } else { 8 });
        if self.n == 0 || reset == 1 {
            (self.last.vp, self.last.cam) = (eye.vp_clean, eye.pos);
        }
        let timing = skald_work::enter("table");
        let things = &v.instances[..v.instances.len().min(MAX_INST as usize)];
        let skins = figures::place(&mut self.res, things, &eye, self.n)?;
        figures::faces(cmd, &mut self.res, &skins, self.n);
        let land = v.land.as_ref().map_or(0, |l| cmd.data(&[LandGpu::new(l, &self.res)]));
        let mut inst = instances::table(cmd, &self.res, &v.cam, things, &skins, land);
        let mut rays = rays::things(&mut self.res, &eye, things, &skins, &mut inst, now);
        self.fields.near.refresh(&self.res, v);
        rays::copies(&mut self.res, &eye, &mut self.fields.near, &mut inst, &mut rays, now);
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
        drop(timing);
        let shift = self.passes.tracks.follow(eye.pos, self.trail_fresh);
        let cached = self.quality.gi && self.quality.cache;
        self.passes.indirect.prepare(&self.gpu, cached, eye.pos - self.origin, self.n)?;
        self.passes.water.follow(cmd, v, cur);
        self.passes.plan.follow(&self.gpu, cmd, &self.res, v.plan.as_ref())?;
        let still = reset == 0 && eye.vp_clean == self.last.vp;
        self.passes.reference.prepare(&self.gpu, t.res, self.quality.reference, still)?;
        let lamps = &mut self.passes.lighting.lamps;
        lamps.place(cmd, &v.lights, &self.res, &self.pictures, eye.pos, self.n);
        self.passes.rubber.tend(&self.gpu, cmd, v)?;
        let data = self.data(cmd, v, &eye, table, reset);

        let (t, crowd) = (self.t.as_ref().unwrap(), self.quality.particles);
        let skin = self.passes.skin.tex(t, things.iter().any(|i| self.res.has_skin(i.mesh)));
        let (f, expo) = (cmd.data(&[data]), self.passes.post.develop.expo.addr);
        let x = Ctx { v, t, pl: &self.pipelines, f, cur, old, eye: &eye, last: &self.last, reset, expo, crowd, skin };
        let p = &mut *self.passes;
        p.weather.fine = self.quality.weather;
        p.geometry.rich = self.res.rich;
        cmd.scope("tracks+sky", |cmd| {
            p.tracks.record(cmd, &x, shift);
            p.weather.before(cmd, &x);
            p.sky.record(cmd, &x);
            cmd.sampled(&[&p.sky.img, p.tracks.now(cur)]);
            p.weather.ambient(cmd, &x);
        });
        self.trail_fresh = false;
        cmd.scope("characters", |cmd| p.figures.record(cmd, &x, &self.res, &skins));
        p.water.tend(cmd, &x);
        let world = |cmd: &mut Cmd| {
            cmd.scope("world (rt)", |cmd| p.world.record(cmd, &self.res, &skins, &rays, self.n));
        };
        // Was über und unter den Dingen liegt, messen Strahlen: Will der Boden das wissen, kommt die Welt zuerst
        let first = v.air.shelter || v.env.contact.is_some();
        if first {
            let scene = Scene { things, table: &inst };
            world(cmd);
            p.weather.shelter(cmd, &x, &self.res, &scene);
            cmd.scope("contact", |cmd| p.contact.record(cmd, &x));
        }
        // Neben der Geometrie: Sie braucht sonst weder die Welt für die Strahlen noch das gemerkte Licht
        cmd.aside(|cmd| {
            if !first {
                world(cmd);
            }
            p.lighting.lamps.record(cmd, x.pl, self.n);
            p.indirect.record(cmd, &x, self.n);
        })?;
        figures::settle(&mut self.res, &skins, v.part.is_some_and(|p| p.more));

        let depth = self.res.meshes.iter().map(|m| m.depth).max().unwrap_or(1);
        let task = Task { things: things.len() as u32, rows, depth, fields };
        p.geometry.record(cmd, &x, &task, now);
        cmd.join()?;
        p.lighting.record(cmd, &x, &self.quality, p.geometry.visible());
        if !p.reference.record(cmd, &x) {
            p.denoise.record(cmd, &x, self.quality.denoise);
        }
        p.skin.record(cmd, &x);
        // Braucht das Lichtgitter und die Tiefe dieses Bildes: Er lässt aus, was hinter dem Gezeichneten liegt
        p.fog.record(cmd, &x, &p.sky);
        p.weather.view(cmd, &x);
        p.composite.record(cmd, &x, &p.fog, &p.sky);
        p.weather.stars(cmd, &x);
        p.water.record(cmd, &x, &p.fog);
        p.effects.record(cmd, &x, &p.water);
        p.volumes.record(cmd, &x, &self.res.volumes)?;
        p.particles.record(cmd, &x, &p.water, &p.weather, (&p.volumes, &p.effects));
        p.motes.record(cmd, &x, &p.fog);
        p.effects.haze(cmd, &x)?;
        p.upscale.record(cmd, &x, Method::of(&self.upscaling.name));
        let rest = cmd.scope("post", |cmd| {
            let taste = &post::Taste { q: &self.quality, l: &self.look, hdr: self.hdr, n: self.n };
            let rest = p.post.record(cmd, &x, taste, &self.luts);
            p.snap.record(cmd, &x.t.full.ldr, self.n)?;
            anyhow::Ok(rest)
        })?;
        let mid = p.framegen.record(cmd, &x);
        cmd.scope("ui", |cmd| {
            p.ui.renew(cmd, x.v)?;
            for img in std::iter::once(&x.t.full.ldr).chain(mid) {
                p.ui.record(cmd, &x, self.font, img);
                rest.into_iter().for_each(|look| p.post.display(cmd, &x, look, img));
            }
            anyhow::Ok(())
        })?;
        #[cfg(feature = "editor")]
        p.editor.record(cmd, &x, things, p.geometry.visible(), eye.vp_clean, self.n);
        self.last = Last { vp: eye.vp_clean, inv: eye.vp.inverse(), cam: eye.pos };
        Ok(())
    }
}
