//! Ein Bild von Anfang bis Ende: welche Schritte in welcher Reihenfolge laufen. Jeder Schritt hat seine eigene Datei.
mod bend;
mod cards;
mod composite;
mod compute;
mod contact;
mod data;
mod decals;
mod denoise;
mod develop;
#[cfg(feature = "editor")]
mod editor;
mod effects;
mod eye;
mod figures;
mod fit;
pub(crate) mod flat;
mod fog;
mod framegen;
mod geometry;
mod glass;
mod hair;
mod indirect;
mod instances;
mod kept;
mod later;
mod levels;
mod lighting;
mod mips;
mod motes;
mod particles;
mod passes;
mod pipes;
mod plan;
mod post;
mod pyramid;
mod rays;
mod reference;
mod rubber;
mod screens;
mod sieve;
mod skin;
mod sky;
mod snap;
mod targets;
mod tracks;
mod trial;
mod ui;
mod upscale;
mod volumes;
mod water;
mod weather;
mod world;

pub(crate) use effects::Effects;
pub use eye::Last;
pub use fit::Wish;
pub use indirect::RoomGpu;
pub(crate) use instances::{Lists, see};
pub(crate) use levels::{Levels, Turn};
pub use passes::Passes;
pub(crate) use rays::{Found, Look, One, Rays, See, mark};
pub use sieve::Counts;
pub use snap::SNAP;
pub use targets::{Inner, Targets, Want};
pub use trial::*;
pub use upscale::{Libraries, Method};

use crate::{MAX_INST, Renderer, View, land::LandGpu};
use anyhow::{Context, Result};
use eye::Eye;
use geometry::Task;
use instances::Scene;
use skald_gpu::{Cmd, Pipelines};
use skald_work::part;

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
    /// Erste Zeile der Shader des Spiels an Teilchen, Bändern, in Rechenschritten und über dem Bild
    looks: [u32; 5],
}

impl Renderer {
    pub(crate) fn record(&mut self, cmd: &mut Cmd, v: &View) -> Result<()> {
        // Was kommt und geht, zählt nach dieser Uhr: `n` darf zurückspringen, siehe `steady`
        let now = self.clock;
        if self.live {
            self.res.stream.answers(self.passes.geometry.sieve.answers(now), now);
        }
        let t = self.t.as_ref().context("there are no render targets")?;
        // 1 = alles neu, 2 = nur die Verläufe in Renderauflösung (dynamische Auflösung)
        let reset = if v.cut { 1 } else { self.reset_next };
        self.reset_next = 0;
        let lod = self.quality.lod * self.res.stream.rough();
        let eye = Eye::new(&v.cam, t, lod, self.n, if self.reference == 2 { 64 } else { 8 });
        // Mehrere Kameras teilen sich die Seiten: Dort wechseln Stufen auf einmal
        let fade = if self.is_split() { 0.0 } else { self.quality.fade };
        self.levels.step(&eye, v.dt, fade, reset == 1, &self.stats);
        self.res.stream(cmd, now, self.levels.turn)?;
        self.fields.prepare(&mut self.res, v, now, !self.live)?;
        self.res.sync(cmd);
        if v.land.is_some() {
            let (stuck, own) = (self.res.has_decals(), self.res.own.grounds() || self.res.own.stickers());
            self.passes.geometry.want_land(&mut self.pipelines, stuck, own)?;
        }
        let (solid, sticky) = (self.res.own.any(), self.res.own.stickers());
        self.passes.want_own(&mut self.pipelines, v, solid, sticky)?;
        let t = self.t.as_ref().context("there are no render targets")?;
        let (cur, old) = ((self.n & 1) as usize, 1 - (self.n & 1) as usize);
        self.stats = self.passes.geometry.sieve.counts(now);
        self.contrast = self.passes.post.develop.contrast(self.n);
        if self.n == 0 || reset == 1 {
            (self.last.vp, self.last.cam) = (eye.vp_clean, eye.pos);
        }
        let timing = skald_work::enter("table");
        let things = &v.instances[..v.instances.len().min(MAX_INST as usize)];
        let hairy = self.passes.hair.begin(&mut self.pipelines, &self.res, things, &eye, self.quality.hair)?;
        let skins = figures::place(cmd, &mut self.res, things, (&eye, self.levels.turn), &hairy, self.n)?;
        let rich = self.res.is_rich(things, v);
        let grids = self.passes.compute.plan(&self.gpu, v)?;
        let own = self.own.build(&self.res, v, things, &grids, self.n);
        let mut lists = std::mem::take(&mut self.lists);
        let has = {
            part!("rows");
            let land = v.land.as_ref().map_or(0, |l| cmd.data(&[LandGpu::new(l, &self.res)]));
            instances::table(&mut lists.table, cmd, &self.res, &v.cam, things, &skins, (land, &own))
        };
        {
            part!("rays");
            rays::things(&mut self.res, &eye, things, &skins, &mut lists, now);
        }
        let (inst, rays) = (&lists.table, &mut lists.rays);
        self.passes.world.make_room(&self.gpu, &self.res, &skins)?;
        self.passes.bend.choose(&self.gpu, &self.res, &eye, rays, now)?;
        {
            part!("copies");
            self.fields.near.refresh(&mut self.res, v, now, !self.live);
        }
        self.passes.decals.record(cmd, &self.res, &v.decals)?;
        let (fields, table, rows) = {
            part!("fields");
            let fields = self.fields.list(cmd, &self.res, v)?;
            if fields.at == 0 {
                (fields, cmd.data(inst), [inst.len() as u32, 0])
            } else {
                self.passes.geometry.sieve.allow_fields(&self.gpu)?;
                let (table, rows) = self.fields.lay(&self.gpu, cmd, inst, rays, self.stats.copies, now)?;
                (fields, table, rows)
            }
        };
        drop(timing);
        let shift = self.passes.tracks.follow(eye.pos, self.trail_fresh);
        let cached = self.quality.gi && self.quality.cache;
        self.passes.indirect.prepare(&self.gpu, cached, (v, eye.pos - self.origin), self.n)?;
        self.passes.water.follow(cmd, v, cur)?;
        self.passes.plan.follow(&self.gpu, cmd, &self.res, v.plan.as_ref())?;
        let still = reset == 0 && eye.vp_clean == self.last.vp;
        self.passes.reference.prepare(&self.gpu, t.res, self.quality.reference, still)?;
        let lamps = &mut self.passes.lighting.lamps;
        lamps.place(cmd, &v.lights, &self.res, &self.pictures, eye.pos, self.n);
        self.passes.rubber.tend(&self.gpu, cmd, v)?;
        let mut data = self.data(cmd, v, &eye, table, reset);
        let seen = match rays.clear.is_empty() {
            true => Default::default(),
            false => glass::scan(&self.res, things, inst, &skins, &eye, &self.fields.near.balls),
        };
        let stuck = !v.decals.is_empty() || has.stuck;
        let sticky = stuck && self.res.own.stickers() && self.res.sticky(v, things);
        data.clear_world = self.passes.world.clear();
        data.own = if own.data.is_empty() { 0 } else { cmd.data(&own.data) };
        data.grids = self.passes.compute.addr();
        data.lifts = (self.tests & T_LIFT == 0 && skins.values().any(|s| s.seen && s.lift > 0.0)) as u32;
        data.thin = has.thin as u32;
        data.hair = self.passes.hair.plan(&self.gpu, cmd, &self.res, (v, things, &skins), &eye, self.live)?;
        self.passes.glass.begin(&mut data, self.t.as_ref().and_then(|t| t.glass.as_ref()), seen, cur, stuck);

        let (t, crowd) = (self.t.as_ref().unwrap(), self.quality.particles);
        let skin = self.passes.skin.tex(t, has.flesh);
        let (f, expo) = (cmd.data(&[data]), self.passes.post.develop.expo.addr);
        let (pl, last) = (&self.pipelines, &self.last);
        let x = Ctx { v, t, pl, f, cur, old, eye: &eye, last, reset, expo, crowd, skin, looks: own.looks };
        let p = &mut *self.passes;
        let fx = self.effects.as_mut().context("there are no particles without the 3D side")?;
        p.weather.fine = self.quality.weather;
        p.geometry.rich = rich;
        p.geometry.mine = own.shown() || fields.own;
        p.geometry.sticky = sticky;
        p.geometry.soil = if own.land || sticky { 2 } else { !v.decals.is_empty() as usize };
        p.compute.record(cmd, &x);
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
        let mut world = |cmd: &mut Cmd| {
            cmd.scope("world (rt)", |cmd| {
                p.bend.record(cmd, &x, now);
                p.world.record(cmd, &self.res, &skins, rays, self.n);
            });
        };
        // Was über und unter den Dingen liegt, messen Strahlen: Will der Boden das wissen, kommt die Welt zuerst
        let roofs = p.weather.needs_roof(v, things);
        let first = roofs || v.env.contact.is_some();
        if first {
            let scene = Scene { things, table: inst };
            world(cmd);
            if roofs {
                p.weather.shelter(cmd, &x, &self.res, &scene);
            }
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
        p.hair.record(cmd, &self.gpu, &x)?;
        let was = p.cards.behind(&x);
        p.lighting.record(cmd, &x, &self.quality, p.geometry.visible(), &p.glass, was);
        if !p.reference.record(cmd, &x) {
            p.denoise.record(cmd, &x, self.quality.denoise, was);
        }
        p.hair.shade(cmd, &x);
        p.skin.record(cmd, &x);
        p.glass.tint(cmd, &x);
        // Braucht das Lichtgitter und die Tiefe dieses Bildes: Er lässt aus, was hinter dem Gezeichneten liegt
        p.fog.record(cmd, &x, &p.sky);
        p.weather.view(cmd, &x);
        p.composite.record(cmd, &x, &p.fog, &p.sky);
        // Vor Glas, Wasser und Teilchen: Sie alle fragen die Tiefe, was vor ihnen steht
        p.cards.record(cmd, &x, &p.fog, now)?;
        p.glass.prepare(cmd, &x, &p.fog);
        fx.record(cmd, &x, &p.water, &self.res.meshes)?;
        p.volumes.record(cmd, &x, &self.res.volumes)?;
        p.weather.stars(cmd, &x);
        p.water.record(cmd, &x, &p.fog, &p.glass);
        // Vor dem Glas, was dahinter fliegt und flimmert: Dann liegt es auch im Bild, durch das man sieht
        p.particles.behind(cmd, &x, (&p.water, &p.fog, &p.glass, &p.weather), (&p.volumes, &*fx));
        p.haze.record(cmd, &x, &*fx, &p.glass, true)?;
        p.glass.record(cmd, &x, &p.fog, p.water.is_wet());
        p.particles.record(cmd, &x, (&p.water, &p.fog, &p.glass, &p.weather), (&p.volumes, &*fx));
        p.motes.record(cmd, &x, &p.fog);
        p.haze.record(cmd, &x, &*fx, &p.glass, false)?;
        p.screens.record(cmd, &x, false)?;
        p.upscale.record(cmd, &x, Method::of(&self.upscaling.name));
        let rest = cmd.scope("post", |cmd| {
            let taste = &post::Taste { q: &self.quality, l: &self.look, hdr: self.hdr, n: self.n };
            let rest = p.post.record(cmd, &x, taste, &self.luts);
            p.screens.record(cmd, &x, true)?;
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
        self.lists = lists;
        self.last = Last { vp: eye.vp_clean, inv: eye.vp.inverse(), cam: eye.pos };
        Ok(())
    }
}
