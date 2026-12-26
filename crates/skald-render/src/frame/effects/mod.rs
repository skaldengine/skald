pub mod haze;
mod pool;
mod sheet;

use super::{Ctx, flow::Flow, pipes::veil, water::Water};
use crate::{EffectBatch, EffectKind, EffectsView, LOOK_SMOKE, Level, res::GpuMesh};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use pool::{BANDS, BINS, CHILDREN, COUNTS, DRAW, Homes, MOST, Pool, SHADE, SHOW, STEP, counted};
use sheet::Sheet;
use skald_gpu::{Cmd, Gpu, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    parts: u64,
    lists: u64,
    count: u64,
    kinds: u64,
    batches: u64,
    world: u64,
    events: u64,
    depth: u32,
    sheet_a: u32,
    sheet_b: u32,
    flow: u32,
    n: u32,
    cap: u32,
    dt: f32,
    at: u32,
    wind: [f32; 3],
    pane: u32,
    shift: [f32; 3],
    batches_n: u32,
}

struct Pipes {
    reset: Pipe,
    begin: Pipe,
    step: Pipe,
    spawn: Pipe,
    more: Pipe,
    children: Pipe,
    sort: Pipe,
    count: Pipe,
    sum: Pipe,
    place: Pipe,
    cast: Pipe,
    light: Pipe,
    draw: Pipe,
    bands: Pipe,
}
impl Pipes {
    fn new(pl: &mut Pipelines, light: bool) -> Self {
        let f = file(light);
        Self {
            reset: pl.compute(f, "fx_reset"),
            begin: pl.compute(f, "fx_begin"),
            step: pl.compute(f, "fx_step"),
            spawn: pl.compute(f, "fx_spawn"),
            more: pl.compute(f, "fx_more"),
            children: pl.compute(f, "fx_children"),
            sort: pl.compute(f, "fx_sort"),
            count: pl.compute(f, "fx_count"),
            sum: pl.compute(f, "fx_sum"),
            place: pl.compute(f, "fx_place"),
            cast: pl.compute(f, "fx_cast"),
            light: pl.compute(f, "fx_light"),
            draw: pl.add(veil("effects", f, ["fx_vs", "fx_fs"])),
            bands: pl.add(veil("effect trails", f, ["fx_trail_vs", "fx_trail_fs"])),
        }
    }
    fn all(&self) -> [Pipe; 14] {
        let Self { reset, begin, step, spawn, more, children, sort, count, sum, place, cast, light, draw, bands } =
            self;
        [reset, begin, step, spawn, more, children, sort, count, sum, place, cast, light, draw, bands].map(|p| *p)
    }
}
pub fn file(light: bool) -> &'static str {
    if light { "light_effects.slang" } else { "effects.slang" }
}
pub fn enlist(pl: &mut Pipelines, light: bool) {
    Pipes::new(pl, light);
    sheet::pipes(pl, light);
}
pub struct Effects {
    light: bool,
    pipes: Pipes,
    pool: Option<Pool>,
    sheet: Sheet,
    at: u32,
    world: u64,
    now: f64,
    until: f64,
    nr: u64,
    homes: Homes,
    moved: Vec3,
    pub flow: Flow,
}

type How<'a> = (&'a [GpuMesh], Level, bool);

fn kinds(cmd: &Cmd, x: &Ctx, e: &EffectsView) -> u64 {
    if e.kinds.is_empty() {
        return cmd.data(&[EffectKind::zeroed()]);
    }
    if e.looks.is_empty() {
        return cmd.data(&e.kinds);
    }
    let mut all = e.kinds.clone();
    all.iter_mut().filter(|k| k.own > 0).for_each(|k| k.own += x.looks[0] - 1);
    cmd.data(&all)
}

impl Effects {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines, light: bool) -> Result<Self> {
        let pipes = Pipes::new(pl, light);
        let sheet = Sheet::new(gpu, pl, light)?;
        Ok(Self {
            light,
            pipes,
            pool: None,
            sheet,
            at: 0,
            world: 0,
            now: 0.0,
            until: 0.0,
            nr: 0,
            homes: Homes::default(),
            moved: Vec3::ZERO,
            flow: Flow::new(pl),
        })
    }
    pub fn pipes(&self) -> impl Iterator<Item = Pipe> + use<> {
        self.pipes.all().into_iter().chain(self.sheet.pipes)
    }
    fn pool(&self) -> &Pool {
        self.pool.as_ref().expect("particles are alive, so there is room for them")
    }
    pub fn shift(&mut self, by: Vec3) {
        self.moved += by;
        self.homes.shift(by);
        self.flow.shift(by);
    }
    pub fn any(&self) -> bool {
        self.alive() || self.flow.any()
    }
    fn alive(&self) -> bool {
        self.until > self.now
    }

    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, water: &Water, how: How) -> Result<()> {
        let (meshes, smoke, live) = how;
        let e = &x.v.effects;
        let fresh = e.world != self.world || e.now < self.now;
        let dt = if fresh { 0.0 } else { (e.now - self.now) as f32 };
        let dead = fresh || self.until <= self.now;
        let more = !e.batches.is_empty() && (fresh || e.nr > self.nr);
        (self.world, self.now, self.nr) = (e.world, e.now, e.nr);
        self.until = if fresh { e.until } else { e.until.max(self.until) };
        if !self.light {
            self.flow.record(cmd, x, (smoke, live), dt, fresh)?;
        }
        if !self.alive() {
            self.moved = Vec3::ZERO;
            return Ok(());
        }
        if self.pool.is_none() {
            self.pool = Some(Pool::new(&cmd.gpu)?);
        }
        cmd.scope("effects", |cmd| {
            self.sheet.record(cmd, x);
            if self.light {
                cmd.sampled(&[&x.t.depth[x.cur], &x.t.full.taa[x.old]]);
            }
            let lives = dead || dt > 0.0 || more || self.moved != Vec3::ZERO;
            let (new, n) = counted(if more { &e.batches[..] } else { &[] }, &x.v.instances, meshes, self.light);
            let homes = if lives { self.homes.table(&e.homes) } else { vec![] };
            let world = self.pool().world(cmd, e, &homes, self.flow.air());
            let base = Push { n, dt, world, ..self.push(cmd, x, e, &new, water) };
            if dead {
                cmd.barrier();
                cmd.dispatch(x.pl.get(self.pipes.reset), &base, [MOST.div_ceil(64), 1, 1]);
                self.at = 0;
            }
            let base = Push { at: self.at, ..base };
            let base = if lives {
                self.live(cmd, x, base, e);
                self.at = 1 - self.at;
                Push { at: self.at, ..base }
            } else {
                base
            };
            self.order(cmd, x, &base);
        });
        self.moved = Vec3::ZERO;
        Ok(())
    }
    fn push(&self, cmd: &Cmd, x: &Ctx, e: &EffectsView, new: &[EffectBatch], water: &Water) -> Push {
        let p = self.pool();
        Push {
            f: x.f,
            parts: p.parts.addr,
            lists: p.lists.addr,
            count: p.count.addr,
            kinds: kinds(cmd, x, e),
            batches: if new.is_empty() { cmd.data(&[EffectBatch::zeroed()]) } else { cmd.data(new) },
            events: p.events.addr,
            depth: x.t.depth[x.cur].tex,
            sheet_a: match (self.light, x.reset) {
                (false, _) => self.sheet.a.tex,
                (true, 1) => u32::MAX,
                (true, _) => x.t.full.taa[x.old].tex,
            },
            sheet_b: self.sheet.b.tex,
            flow: water.flow(),
            cap: MOST,
            at: self.at,
            wind: e.wind.into(),
            shift: self.moved.into(),
            batches_n: new.len() as u32,
            ..Zeroable::zeroed()
        }
    }
    fn live(&self, cmd: &Cmd, x: &Ctx, base: Push, e: &EffectsView) {
        let (p, args) = (&self.pipes, &self.pool().count);
        let one = |pipe: Pipe, g: u32| {
            cmd.barrier();
            cmd.dispatch(x.pl.get(pipe), &base, [g, 1, 1]);
        };
        let many = |pipe: Pipe, at: u64| {
            cmd.barrier();
            cmd.dispatch_indirect(x.pl.get(pipe), &base, args, at);
        };
        one(p.begin, 1);
        many(p.step, STEP);
        if base.n > 0 {
            one(p.spawn, base.n.div_ceil(64));
        }
        if !e.models.is_empty() {
            one(p.more, 1);
            many(p.children, CHILDREN);
        }
    }
    fn order(&self, cmd: &Cmd, x: &Ctx, base: &Push) {
        let (p, args) = (&self.pipes, &self.pool().count);
        let dense = !self.light || x.v.effects.kinds.iter().any(|k| k.look == LOOK_SMOKE && k.lit > 0.0);
        cmd.barrier();
        cmd.fill(args, COUNTS, BINS * 4, 0);
        if dense {
            cmd.fill(&self.pool().lists, MOST as u64 * 16, SHADE, 0);
        }
        cmd.dispatch(x.pl.get(p.sort), base, [1, 1, 1]);
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.count), base, args, SHOW);
        cmd.barrier();
        cmd.dispatch(x.pl.get(p.sum), base, [1, 1, 1]);
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.place), base, args, SHOW);
        if dense {
            cmd.dispatch_indirect(x.pl.get(p.cast), base, args, SHOW);
        }
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.light), base, args, CHILDREN);
        cmd.barrier();
    }
    pub fn draw(&self, c: &Cmd, x: &Ctx, pane: u32) {
        self.flow.draw(c, x, pane);
        if let Some(push) = self.look(c, x) {
            let (push, args) = (Push { pane, ..push }, &self.pool().count);
            if x.v.effects.kinds.iter().any(|k| k.trail > 0.0) {
                c.bind(x.pl.get(self.pipes.bands), &push);
                c.draw_indirect(args, BANDS);
            }
            c.bind(x.pl.get(self.pipes.draw), &push);
            c.draw_indirect(args, DRAW);
        }
    }
    fn look(&self, c: &Cmd, x: &Ctx) -> Option<Push> {
        let e = &x.v.effects;
        let p = self.pool.as_ref().filter(|_| self.alive() && !e.kinds.is_empty())?;
        Some(Push {
            f: x.f,
            parts: p.parts.addr,
            lists: p.lists.addr,
            count: p.count.addr,
            kinds: kinds(c, x, e),
            world: p.seen(c),
            depth: x.t.depth[x.cur].tex,
            sheet_a: self.sheet.a.tex,
            sheet_b: self.sheet.b.tex,
            cap: MOST,
            ..Zeroable::zeroed()
        })
    }
}
