//! Teilchen auf der Karte: Plätze, Lebenslauf, Ordnen, Licht und Zeichnen. Das Spiel schickt nur, was neu entsteht,
//! siehe `view/effects.rs`. Lebt keines, kostet das alles nichts. Auf einem geteilten Bildschirm sehen alle Kameras
//! dieselben: Bewegt wird für die erste, geordnet, beleuchtet und gezeichnet für jede.
pub mod haze;
mod pool;
mod sheet;

use super::{Ctx, flow::Flow, pipes::veil, water::Water};
use crate::{EffectBatch, EffectKind, EffectsView, Level, res::GpuMesh};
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
    /// Siehe [`Pool::world`]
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
    /// Vorderste Fläche von Glas << 2, dazu ob gezeichnet wird, was dahinter (1) oder davor (2) liegt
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
pub struct Effects {
    pipes: Pipes,
    /// Entsteht mit den ersten Teilchen
    pool: Option<Pool>,
    sheet: Sheet,
    /// Welche Hälfte der Liste gerade gilt
    at: u32,
    /// Welt und Uhr des letzten Bildes, danach lebt keines mehr
    world: u64,
    now: f64,
    until: f64,
    /// Letzter Stoß, der schon fliegt: Wird ein Bild noch einmal gezeichnet, entsteht er nicht noch einmal
    nr: u64,
    homes: Homes,
    moved: Vec3,
    /// Feuer und Rauch, die nicht aus Teilchen bestehen
    pub flow: Flow,
}

/// Netze, dazu Güte des strömenden Rauchs und ob gerade gespielt wird statt fotografiert
type How<'a> = (&'a [GpuMesh], Level, bool);

/// Die Arten auf der Karte. Wer einen Shader des Spiels hat, zeigt dort auf dessen Zeile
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
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let f = "effects.slang";
        let pipes = Pipes {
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
        };
        let sheet = Sheet::new(gpu, pl)?;
        Ok(Self {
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

    /// Ein Bild weiter, für jede Kamera. Danach steht fest, was [`Self::draw`] zeichnet
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, water: &Water, how: How) -> Result<()> {
        let (meshes, smoke, live) = how;
        let e = &x.v.effects;
        let fresh = e.world != self.world || e.now < self.now;
        let dt = if fresh { 0.0 } else { (e.now - self.now) as f32 };
        let dead = fresh || self.until <= self.now;
        let more = !e.batches.is_empty() && (fresh || e.nr > self.nr);
        (self.world, self.now, self.nr) = (e.world, e.now, e.nr);
        self.until = if fresh { e.until } else { e.until.max(self.until) };
        self.flow.record(cmd, x, (smoke, live), dt, fresh)?;
        if !self.alive() {
            self.moved = Vec3::ZERO;
            return Ok(());
        }
        if self.pool.is_none() {
            self.pool = Some(Pool::new(&cmd.gpu)?);
        }
        cmd.scope("effects", |cmd| {
            self.sheet.record(cmd, x);
            let lives = dead || dt > 0.0 || more || self.moved != Vec3::ZERO;
            let (new, n) = counted(if more { &e.batches[..] } else { &[] }, &x.v.instances, meshes);
            let homes = if lives { self.homes.table(&e.homes) } else { vec![] };
            let world = self.pool().world(cmd, e, &homes, self.flow.air());
            let base = Push { n, dt, world, ..self.push(cmd, x, e, &new, water) };
            // Lebte vorher nichts mehr, beginnt auch die Verwaltung der Plätze neu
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
            sheet_a: self.sheet.a.tex,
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
    /// Bewegen, dann Neues und Kinder in die Welt setzen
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
        cmd.barrier();
        cmd.fill(args, COUNTS, BINS * 4, 0);
        cmd.fill(&self.pool().lists, MOST as u64 * 16, SHADE, 0);
        cmd.dispatch(x.pl.get(p.sort), base, [1, 1, 1]);
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.count), base, args, SHOW);
        cmd.barrier();
        cmd.dispatch(x.pl.get(p.sum), base, [1, 1, 1]);
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.place), base, args, SHOW);
        cmd.dispatch_indirect(x.pl.get(p.cast), base, args, SHOW);
        cmd.barrier();
        cmd.dispatch_indirect(x.pl.get(p.light), base, args, CHILDREN);
        cmd.barrier();
    }
    /// Läuft mitten im Zeichnen der übrigen Partikel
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
