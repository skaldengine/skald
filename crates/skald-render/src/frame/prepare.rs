use super::{
    CLOUDS_NONE, GLASS_PLAIN, LIGHT_LEAVES, Lists, MATERIALS_OWN, Passes, T_LIFT, Task, eye::Eye, figures, glass,
    instances, pipes::Soil, raster::Kinds, rays, shade, things, weather::Weather,
};
use crate::{Renderer, View, gpu_types::InstanceGpu};
use anyhow::{Context, Result};
use skald_gpu::Cmd;
use skald_work::part;

pub(super) struct Ready {
    pub now: u64,
    pub eye: Eye,
    pub cur: usize,
    pub reset: u32,
    pub skins: figures::Skins,
    pub lists: Lists,
    pub task: Task,
    pub f: u64,
    pub skin: u32,
    pub tests: u64,
    pub looks: [u32; 6],
}

impl Renderer {
    pub(super) fn prepare(&mut self, cmd: &mut Cmd, v: &View) -> Result<Ready> {
        let now = self.clock;
        if self.live {
            self.res.stream.answers(self.passes.answers(now), now);
        }
        let t = self.t.as_ref().context("there are no render targets")?;
        let reset = if v.cut { 1 } else { self.reset_next };
        self.reset_next = 0;
        let lod = self.quality.lod * self.res.stream.rough();
        let eye = Eye::new(&v.cam, t, lod, self.n, if self.reference == 2 { 64 } else { 8 });
        let fade = if self.is_shared() { 0.0 } else { self.quality.fade };
        self.levels.step(&eye, v.dt, fade, reset == 1, &self.stats);
        self.res.stream(cmd, now, self.levels.turn)?;
        let full = self.passes.rays.is_some();
        self.fields.prepare(&mut self.res, v, now, !self.live)?;
        self.res.sync(cmd);
        self.want(v)?;
        self.start_afresh();
        self.res.exact_leaves = self.off() & LIGHT_LEAVES != 0;
        self.res.own_whole = self.off() & MATERIALS_OWN != 0;
        self.far_trees(v, &eye, now)?;
        let t = self.t.as_ref().context("there are no render targets")?;
        let cur = (self.n & 1) as usize;
        self.stats = self.passes.counts(now);
        self.contrast = self.passes.post.develop.contrast(self.n);
        let cells = self.passes.compute.answers(now);
        if !cells.is_empty() {
            *self.cells.lock().unwrap_or_else(|e| e.into_inner()) = cells;
        }
        if self.n == 0 || reset == 1 {
            (self.last.vp, self.last.cam) = (eye.vp_clean, eye.pos);
        }
        let timing = skald_work::enter("table");
        let things = things(v);
        let hairy = {
            part!("hair");
            match &mut self.passes.rays {
                Some(r) => r.hair.begin(&mut self.pipelines, &self.res, things, &eye, self.quality.hair)?,
                None => Default::default(),
            }
        };
        let round = self.passes.raster.as_ref().map_or(0.0, |r| r.shadows.figures());
        let skins = figures::place(cmd, &mut self.res, things, (&eye, self.levels.turn, round), &hairy, self.n)?;
        let (rich, fine, mirrors, mut own) = {
            part!("own shaders");
            let (rich, fine) = (self.res.is_rich(things, v), self.res.is_fine(things, v));
            let mirrors = self.quality.gi && self.res.mirrors_far(things, v);
            let mut grids = self.passes.compute.plan(&self.gpu, v)?;
            let whole = [&t.hdr[cur], &*t.full.ldr].map(|i| [i.w(), i.h()]);
            self.passes.screens.plan(cmd, v, whole, self.live, &mut grids)?;
            (rich, fine, mirrors, self.own.build(&self.res, v, things, &grids, self.n))
        };
        let large = self.res.own_rich || self.res.has_decals() || v.env.contact.is_some();
        let seen = if full { own.seen(things, self.res.own_whole) } else { Default::default() };
        if let Some(r) = self.passes.rays.as_mut().filter(|_| own.shown()) {
            own.strange = !r.geometry.choose_own(&mut self.pipelines, seen, large, self.gentle)?;
        }
        let mut lists = std::mem::take(&mut self.lists);
        let has = {
            part!("rows");
            instances::table(&mut lists, cmd, &self.res, v, things, &skins, &own)?
        };
        if full {
            part!("rays");
            rays::things(&mut self.res, &eye, things, &skins, &mut lists, now);
        }
        let (inst, rays) = (&lists.table, &mut lists.rays);
        if let Some(r) = &mut self.passes.rays {
            part!("bent rays");
            r.bend.choose(&self.gpu, &self.res, &eye, rays, now)?;
        }
        if full {
            part!("copies");
            self.fields.refresh(&mut self.res, v, now, !self.live);
        }
        {
            part!("decals");
            self.passes.decals.record(cmd, &self.res, &v.decals)?;
        }
        let (fields, mut low, table, rows) = {
            part!("fields");
            let sheet = |mesh| self.portraits.index(&self.res, mesh);
            let fields = if full { self.fields.list(cmd, &self.res, v, &sheet)? } else { Default::default() };
            let near = self.quality.grass;
            let mut low =
                if full { Default::default() } else { self.fields.low(cmd, &self.res, v, &eye, (near, &sheet))? };
            let copies = (fields.at != 0 || low.fields != 0).then_some(self.stats.copies);
            if let Some(r) = self.passes.rays.as_mut().filter(|_| copies.is_some()) {
                r.geometry.sieve.allow_fields(&self.gpu)?;
            }
            let (table, rows) = self.fields.lay(&self.gpu, cmd, inst, rays, copies, now)?;
            low.rows = table + rows[0] as u64 * size_of::<InstanceGpu>() as u64;
            (fields, low, table, rows)
        };
        let seen = seen.and(fields.own);
        if let Some(r) = self.passes.rays.as_mut().filter(|_| fields.own.nrs != 0) {
            r.geometry.choose_own(&mut self.pipelines, seen, large, self.gentle)?;
        }
        if self.live && full {
            self.pipelines.begin_next();
        }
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
        if let Some(r) = self.passes.rays.as_mut().filter(|_| own.shown() || fields.own.nrs != 0) {
            r.geometry.allow_own(&self.gpu, t.res)?;
        }
        self.passes.lamps.place(cmd, &v.lights, &self.res, &self.pictures, eye.pos, self.n);
        self.passes.rubber.tend(&self.gpu, cmd, v)?;
        let Passes { common, raster, .. } = &mut *self.passes;
        let shades = match raster {
            Some(r) => {
                r.clouds.follow(&self.gpu, v, [eye.pos, self.origin], off & CLOUDS_NONE == 0)?;
                let (arrived, fresh) = (self.res.stream.arrived(), reset == 1);
                let (meshes, lamps) = (&self.res.meshes[..], common.lamps.table());
                let look = -eye.view.row(2).truncate();
                let stage = shade::Stage { meshes, arrived, things, table: inst, eye: eye.pos, look, fresh, lamps };
                if v.air.shelter && Weather::falls(v, things) {
                    r.shadows.roofs.aim(&self.gpu, v.air.gpu.rain_dir.into(), &stage, self.live)?;
                } else {
                    r.shadows.roofs.forget();
                }
                r.shadows.wood.grow(std::mem::take(&mut low.tall), low.fields, self.portraits.taken);
                r.shadows.aim(&self.gpu, cmd, &v.env, &stage, (self.live, now))?
            }
            None => 0,
        };
        let mut data = self.data(cmd, v, &eye, table, reset);
        data.shades = shades;
        let panes = match rays.clear.is_empty() {
            true => Default::default(),
            false => glass::scan(&self.res, things, inst, &eye, &self.fields.near.balls),
        };
        let stuck = !v.decals.is_empty() || has.stuck;
        let sticky = stuck && self.res.own.stickers() && self.res.sticky(v, things);
        data.own = if own.data.is_empty() { 0 } else { cmd.data(&own.data) };
        data.grids = self.passes.compute.addr();
        data.lifts = (self.tests & T_LIFT == 0 && skins.values().any(|s| s.seen && s.lift > 0.0)) as u32;
        data.thin = has.thin as u32;
        if let Some(r) = &mut self.passes.rays {
            data.clear_world = r.world.clear();
            r.far_mirror.shown = mirrors;
            data.hair = r.hair.plan(&self.gpu, cmd, &self.res, (v, things, &skins), &eye, self.live)?;
        }
        self.passes.glass.begin(&mut data, self.t.as_ref().and_then(|t| t.glass.as_ref()), panes, cur, stuck);
        let (glazed, how) =
            (self.t.as_ref().and_then(|t| t.glass.as_ref()), [self.live || self.gentle, data.off() & GLASS_PLAIN == 0]);
        self.passes.glass.choose(&self.gpu, &mut self.pipelines, glazed, how)?;

        let far = self.portraits.far(cmd, self.fields.near.sight());
        if self.passes.raster.is_some() {
            self.portraits.lay(cmd, &self.res, &data);
        }
        if let Some(r) = &self.passes.rays {
            self.portraits.record(cmd, &self.pipelines, &r.geometry.far, &self.res, &data)?;
        }
        let t = self.t.as_ref().context("there are no render targets")?;
        let skin = self.passes.rays.as_ref().map_or(u32::MAX, |r| r.skin.tex(t, has.flesh));
        let (tests, f) = (data.off(), cmd.data(&[data]));
        let p = &mut *self.passes;
        p.weather.fine = self.quality.weather;
        if let Some(g) = p.rays.as_mut().map(|r| &mut r.geometry) {
            (g.rich, g.fine) = (rich, fine);
            g.marked = stuck || v.env.contact.is_some();
            g.mine = own.shown() || fields.own.nrs != 0;
            g.own_large = self.res.own_rich || g.marked || seen.rich;
            g.sticky = sticky;
            let room = self.counting.then(|| [self.res.meshes.len(), self.res.materials.len()]);
            g.tally.aim(&self.gpu, &mut self.pipelines, room)?;
            let own = v.land.is_some() && (own.land || sticky);
            g.soil = Soil { own, stuck: !v.decals.is_empty() || v.plan.is_some() };
        }
        if let Some(r) = &mut p.raster {
            r.kinds = Kinds { far: far.at != 0, ..Kinds::of(v, rich) };
        }
        let depth = self.res.meshes.iter().map(|m| m.depth).max().unwrap_or(1);
        let task = Task { things: things.len() as u32, rows, depth, fields, low, far };
        Ok(Ready { now, eye, cur, reset, skins, lists, task, f, skin, tests, looks: own.looks })
    }
}
