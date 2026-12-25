//! Ein Bild von Anfang bis Ende: welche Schritte in welcher Reihenfolge laufen. Jeder Schritt hat seine eigene Datei.
mod bend;
mod beside;
mod cards;
mod composite;
mod compute;
mod contact;
mod ctx;
mod data;
mod decals;
mod denoise;
mod develop;
#[cfg(feature = "editor")]
mod editor;
mod effects;
mod eye;
mod figures;
mod fires;
mod fit;
pub(crate) mod flat;
mod flow;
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
mod mirror;
mod motes;
mod particles;
mod passes;
mod pipes;
mod plan;
mod portraits;
mod post;
mod pyramid;
mod rare;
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
pub(crate) mod ui;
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
pub(crate) use mirror::Mirror;
pub use passes::Passes;
pub(crate) use portraits::Portraits;
pub use rare::Rare;
pub(crate) use rays::{Found, Look, One, Rays, See, mark};
pub use sieve::Counts;
pub use snap::SNAP;
pub use targets::{Inner, RayImages, Targets, Want};
pub use trial::*;
pub use upscale::{Libraries, Method};

use crate::{MAX_INST, Renderer, ScreenAt, View};
use anyhow::{Context, Result};
use ctx::Ctx;
use eye::Eye;
use geometry::Task;
use instances::Scene;
use skald_gpu::Cmd;
use skald_work::part;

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
        self.want(v)?;
        self.start_afresh();
        self.far_trees(v, &eye, now)?;
        let t = self.t.as_ref().context("there are no render targets")?;
        let (cur, old) = ((self.n & 1) as usize, 1 - (self.n & 1) as usize);
        self.stats = self.passes.geometry.sieve.counts(now);
        self.contrast = self.passes.post.develop.contrast(self.n);
        let cells = self.passes.compute.answers(now);
        if !cells.is_empty() {
            *self.cells.lock().unwrap_or_else(|e| e.into_inner()) = cells;
        }
        if self.n == 0 || reset == 1 {
            (self.last.vp, self.last.cam) = (eye.vp_clean, eye.pos);
        }
        let timing = skald_work::enter("table");
        let things = &v.instances[..v.instances.len().min(MAX_INST as usize)];
        let hairy = match &mut self.passes.rays {
            Some(r) => r.hair.begin(&mut self.pipelines, &self.res, things, &eye, self.quality.hair)?,
            None => Default::default(),
        };
        let skins = figures::place(cmd, &mut self.res, things, (&eye, self.levels.turn), &hairy, self.n)?;
        let rich = self.res.is_rich(things, v);
        let mut grids = self.passes.compute.plan(&self.gpu, v)?;
        // Auch ohne Schritt: Eigene Bilder, die niemand mehr schreibt, werden dabei frei
        let whole = [&t.hdr[cur], &t.full.ldr].map(|i| [i.w(), i.h()]);
        self.passes.screens.plan(cmd, v, whole, self.live, &mut grids)?;
        let own = self.own.build(&self.res, v, things, &grids, self.n);
        let mut lists = std::mem::take(&mut self.lists);
        let has = {
            part!("rows");
            instances::table(&mut lists, cmd, &self.res, v, things, &skins, &own)?
        };
        {
            part!("rays");
            rays::things(&mut self.res, &eye, things, &skins, &mut lists, now);
        }
        let (inst, rays) = (&lists.table, &mut lists.rays);
        if let Some(r) = &mut self.passes.rays {
            r.bend.choose(&self.gpu, &self.res, &eye, rays, now)?;
        }
        {
            part!("copies");
            self.fields.near.refresh(&mut self.res, v, now, !self.live);
        }
        self.passes.decals.record(cmd, &self.res, &v.decals)?;
        let (fields, table, rows) = {
            part!("fields");
            let sheet = |mesh| self.portraits.index(&self.res, mesh);
            let fields = self.fields.list(cmd, &self.res, v, &sheet)?;
            let copies = (fields.at != 0).then_some(self.stats.copies);
            copies.map(|_| self.passes.geometry.sieve.allow_fields(&self.gpu)).transpose()?;
            let (table, rows) = self.fields.lay(&self.gpu, cmd, inst, rays, copies, now)?;
            (fields, table, rows)
        };
        if let Some(r) = &mut self.passes.rays {
            r.world.make_room(&self.gpu, &self.res, &skins, rays)?;
        }
        drop(timing);
        let (off, cached) = (self.off(), self.quality.gi && self.quality.cache);
        self.passes.tracks.map.follow(v, eye.pos, (self.trail_fresh, self.last.passed(v)), off);
        if let Some(r) = &mut self.passes.rays {
            r.indirect.prepare(&self.gpu, cached, (v, eye.pos - self.origin), self.n)?;
        }
        self.passes.water.follow(cmd, v, cur)?;
        self.passes.plan.follow(&self.gpu, cmd, &self.res, v.plan.as_ref())?;
        let still = reset == 0 && eye.vp_clean == self.last.vp;
        if let Some(r) = &mut self.passes.rays {
            r.reference.prepare(&self.gpu, t.res, self.quality.reference, still)?;
        }
        if own.shown() || fields.own {
            self.passes.geometry.sieve.allow_own(&self.gpu, t.res)?;
        }
        self.passes.lamps.place(cmd, &v.lights, &self.res, &self.pictures, eye.pos, self.n);
        self.passes.rubber.tend(&self.gpu, cmd, v)?;
        let mut data = self.data(cmd, v, &eye, table, reset);
        let seen = match rays.clear.is_empty() {
            true => Default::default(),
            false => glass::scan(&self.res, things, inst, &skins, &eye, &self.fields.near.balls),
        };
        let stuck = !v.decals.is_empty() || has.stuck;
        let sticky = stuck && self.res.own.stickers() && self.res.sticky(v, things);
        data.own = if own.data.is_empty() { 0 } else { cmd.data(&own.data) };
        data.grids = self.passes.compute.addr();
        data.lifts = (self.tests & T_LIFT == 0 && skins.values().any(|s| s.seen && s.lift > 0.0)) as u32;
        data.thin = has.thin as u32;
        if let Some(r) = &mut self.passes.rays {
            data.clear_world = r.world.clear();
            data.hair = r.hair.plan(&self.gpu, cmd, &self.res, (v, things, &skins), &eye, self.live)?;
        }
        self.passes.glass.begin(&mut data, self.t.as_ref().and_then(|t| t.glass.as_ref()), seen, cur, stuck);

        let far = self.portraits.far(cmd, self.fields.near.sight());
        self.portraits.record(cmd, &self.pipelines, &self.passes.geometry.far, &self.res, &data)?;
        let (t, crowd) = (self.t.as_ref().unwrap(), self.quality.particles);
        let skin = self.passes.rays.as_ref().map_or(u32::MAX, |r| r.skin.tex(t, has.flesh));
        let (tests, f, expo) = (data.off(), cmd.data(&[data]), self.passes.post.develop.expo.addr);
        let (pl, last, looks) = (&self.pipelines, &self.last, own.looks);
        let x = Ctx { v, t, pl, f, cur, old, eye: &eye, last, reset, expo, crowd, skin, tests, looks };
        let Passes { common: p, rays: own_rays } = &mut *self.passes;
        let r = own_rays.as_mut().context("there are no steps for rays")?;
        let g = t.rays.as_ref().context("there are no images for rays")?;
        let fx = self.effects.as_mut().context("there are no particles without the 3D side")?;
        p.weather.fine = self.quality.weather;
        p.geometry.rich = rich;
        p.geometry.marked = stuck || v.env.contact.is_some();
        p.geometry.mine = own.shown() || fields.own;
        p.geometry.own_large = self.res.own_rich || p.geometry.marked;
        p.geometry.sticky = sticky;
        p.geometry.soil = if own.land || sticky { 2 } else { (!v.decals.is_empty() || v.plan.is_some()) as usize };
        p.compute.record(cmd, &x, now, self.measuring)?;
        cmd.scope("tracks+sky", |cmd| {
            p.tracks.record(cmd, &x);
            p.weather.before(cmd, &x);
            p.sky.record(cmd, &x);
            cmd.sampled(&[&p.sky.img, &p.tracks.img]);
            p.weather.ambient(cmd, &x);
        });
        self.trail_fresh = false;
        cmd.scope("characters", |cmd| p.figures.record(cmd, &x, &self.res, &skins));
        p.water.tend(cmd, &x);
        let mut world = |cmd: &mut Cmd| {
            cmd.scope("world (rt)", |cmd| {
                r.bend.record(cmd, &x, now);
                r.world.record(cmd, &self.res, &skins, rays, self.n, !self.live);
            });
        };
        // Was über und unter den Dingen liegt, messen Strahlen: Will der Boden das wissen, kommt die Welt zuerst
        let roofs = p.weather.needs_roof(v, things);
        let first = roofs || v.env.contact.is_some();
        if first {
            world(cmd);
            if roofs {
                p.weather.shelter(cmd, &x, &self.res, &Scene { things, table: inst });
            }
            cmd.scope("contact", |cmd| r.contact.record(cmd, &x));
        }
        // Neben der Geometrie: Sie braucht sonst weder die Welt für die Strahlen noch das gemerkte Licht
        cmd.aside(|cmd| {
            if !first {
                world(cmd);
            }
            p.lamps.record(cmd, x.pl, self.n);
            r.indirect.record(cmd, &x, self.n);
        })?;
        figures::settle(&mut self.res, &skins, v.part.is_some_and(|p| p.more));

        let depth = self.res.meshes.iter().map(|m| m.depth).max().unwrap_or(1);
        let task = Task { things: things.len() as u32, rows, depth, fields, far };
        p.geometry.record(cmd, &x, &task, now);
        cmd.join()?;
        r.hair.record(cmd, &self.gpu, &x, g)?;
        let was = p.cards.behind(&x);
        let (visible, lamps) = (p.geometry.clusters().addr, p.lamps.now.count);
        r.lighting.record(cmd, &x, lighting::How { q: &self.quality, g, visible, lamps, glass: &p.glass, was });
        if !r.reference.record(cmd, &x, g) {
            r.denoise.record(cmd, &x, g, self.quality.denoise, was);
        }
        r.hair.shade(cmd, &x, g);
        r.skin.record(cmd, &x, g);
        p.glass.tint(cmd, &x, g);
        // Braucht das Lichtgitter und die Tiefe dieses Bildes: Er lässt aus, was hinter dem Gezeichneten liegt
        p.fog.record(cmd, &x, &p.sky);
        p.weather.view(cmd, &x);
        r.composite.record(cmd, &x, g, &p.fog, &p.sky);
        // Vor Glas, Wasser und Teilchen: Sie alle fragen die Tiefe, was vor ihnen steht
        p.cards.record(cmd, &x, &p.fog, now)?;
        p.screens.record(cmd, &x, ScreenAt::Solid, p.geometry.clusters().addr)?;
        p.glass.prepare(cmd, &x, &p.fog);
        fx.record(cmd, &x, &p.water, (&self.res.meshes, self.quality.smoke, self.live))?;
        p.volumes.record(cmd, &x, &self.res.volumes)?;
        p.weather.stars(cmd, &x);
        p.water.record(cmd, &x, &p.fog, &p.glass);
        // Vor dem Glas, was dahinter fliegt und flimmert: Dann liegt es auch im Bild, durch das man sieht
        let smoke = (&p.volumes, &*fx, &p.compute);
        p.particles.behind(cmd, &x, (&p.water, &p.fog, &p.glass, &p.weather), smoke);
        p.haze.record(cmd, &x, &*fx, &p.glass, true)?;
        p.glass.record(cmd, &x, &p.fog, p.water.is_wet());
        p.particles.record(cmd, &x, (&p.water, &p.fog, &p.glass, &p.weather), smoke);
        p.motes.record(cmd, &x, &p.fog);
        p.haze.record(cmd, &x, &*fx, &p.glass, false)?;
        p.screens.record(cmd, &x, ScreenAt::Before, p.geometry.clusters().addr)?;
        p.upscale.record(cmd, &x, Method::of(&self.upscaling.name));
        let rest = cmd.scope("post", |cmd| {
            let taste = &post::Taste { q: &self.quality, l: &self.look, hdr: self.hdr, n: self.n };
            let rest = p.post.record(cmd, &x, taste, &self.luts);
            p.screens.record(cmd, &x, ScreenAt::After, p.geometry.clusters().addr)?;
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
        p.editor.record(cmd, &x, things, p.geometry.clusters().addr, eye.vp_clean, self.n);
        self.lists = lists;
        self.last = Last { vp: eye.vp_clean, inv: eye.vp.inverse(), cam: eye.pos, time: v.time };
        Ok(())
    }
}
