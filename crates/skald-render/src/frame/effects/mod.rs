//! Teilchen auf der Karte: Plätze, Lebenslauf, Ordnen, Licht und Zeichnen. Das Spiel schickt nur, was neu entsteht,
//! siehe `view/effects.rs`. Lebt keines, kostet das alles nichts. Auf einem geteilten Bildschirm sehen alle Kameras
//! dieselben: Bewegt wird für die erste, geordnet, beleuchtet und gezeichnet für jede.
pub mod haze;
mod sheet;

use super::{Ctx, pipes::veil, water::Water};
use crate::{EffectBatch, EffectKind, EffectsView};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use sheet::Sheet;
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, Pipelines};

/// So viele Teilchen können zugleich leben
pub const MOST: u32 = 1 << 18;
const EVENTS: u64 = 4096;
const BINS: u64 = 1024;
/// Stellen in `FxCount`, siehe shaders/effect_types.slang
const STEP: u64 = 16;
const CHILDREN: u64 = 32;
const DRAW: u64 = 48;
const SHOW: u64 = 64;
const COUNTS: u64 = 80;
/// Gitter für die Schatten im Rauch, siehe shaders/effect_shade.slang
const SHADE: u64 = 3 * 64 * 64 * 64 * 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    parts: u64,
    lists: u64,
    count: u64,
    kinds: u64,
    batches: u64,
    models: u64,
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

struct Pool {
    parts: Buffer,
    lists: Buffer,
    count: Buffer,
    events: Buffer,
}
impl Pool {
    fn new(gpu: &Gpu) -> Result<Self> {
        let n = MOST as u64;
        Ok(Self {
            parts: gpu.gpu_buffer("effects", n * 80)?,
            lists: gpu.gpu_buffer("effect lists", n * 4 * 4 + SHADE)?,
            count: gpu.gpu_buffer("effect counts", COUNTS + BINS * 4)?,
            events: gpu.gpu_buffer("effect events", EVENTS * 32)?,
        })
    }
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
    moved: Vec3,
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
        };
        let sheet = Sheet::new(gpu, pl)?;
        Ok(Self { pipes, pool: None, sheet, at: 0, world: 0, now: 0.0, until: 0.0, nr: 0, moved: Vec3::ZERO })
    }
    fn pool(&self) -> &Pool {
        self.pool.as_ref().expect("particles are alive, so there is room for them")
    }
    pub fn shift(&mut self, by: Vec3) {
        self.moved += by;
    }
    pub fn any(&self) -> bool {
        self.until > self.now
    }

    /// Ein Bild weiter, für jede Kamera. Danach steht fest, was [`Self::draw`] zeichnet
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, water: &Water) -> Result<()> {
        let e = &x.v.effects;
        let fresh = e.world != self.world || e.now < self.now;
        let dt = if fresh { 0.0 } else { (e.now - self.now) as f32 };
        let dead = fresh || self.until <= self.now;
        let more = !e.batches.is_empty() && (fresh || e.nr > self.nr);
        (self.world, self.now, self.nr) = (e.world, e.now, e.nr);
        self.until = if fresh { e.until } else { e.until.max(self.until) };
        if !self.any() {
            self.moved = Vec3::ZERO;
            return Ok(());
        }
        if self.pool.is_none() {
            self.pool = Some(Pool::new(&cmd.gpu)?);
        }
        cmd.scope("effects", |cmd| {
            self.sheet.record(cmd, x);
            let base = self.push(cmd, x, e, if more { &e.batches[..] } else { &[] }, dt, water);
            // Lebte vorher nichts mehr, beginnt auch die Verwaltung der Plätze neu
            if dead {
                cmd.barrier();
                cmd.dispatch(x.pl.get(self.pipes.reset), &base, [MOST.div_ceil(64), 1, 1]);
                self.at = 0;
            }
            let base = Push { at: self.at, ..base };
            let base = if dead || dt > 0.0 || more || self.moved != Vec3::ZERO {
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
    fn push(&self, cmd: &Cmd, x: &Ctx, e: &EffectsView, new: &[EffectBatch], dt: f32, water: &Water) -> Push {
        let mut n = 0;
        let mut batches = new.to_vec();
        for b in &mut batches {
            b.first = n;
            n += b.count;
        }
        let kept = |v: &[EffectBatch]| if v.is_empty() { vec![EffectBatch::zeroed()] } else { v.to_vec() };
        let p = self.pool();
        Push {
            f: x.f,
            parts: p.parts.addr,
            lists: p.lists.addr,
            count: p.count.addr,
            kinds: if e.kinds.is_empty() { cmd.data(&[EffectKind::zeroed()]) } else { cmd.data(&e.kinds) },
            batches: cmd.data(&kept(&batches)),
            models: cmd.data(&kept(&e.models)),
            events: p.events.addr,
            depth: x.t.depth[x.cur].tex,
            sheet_a: self.sheet.a.tex,
            sheet_b: self.sheet.b.tex,
            flow: water.flow(),
            n,
            cap: MOST,
            dt,
            at: self.at,
            wind: e.wind.into(),
            pane: 0,
            shift: self.moved.into(),
            batches_n: batches.len() as u32,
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
    pub fn draw(&self, c: &Cmd, x: &Ctx, [near, side]: [u32; 2]) {
        if let Some(push) = self.look(c, x) {
            let push = Push { pane: near << 2 | side, ..push };
            c.bind(x.pl.get(self.pipes.draw), &push);
            c.draw_indirect(&self.pool().count, DRAW);
        }
    }
    fn look(&self, c: &Cmd, x: &Ctx) -> Option<Push> {
        let e = &x.v.effects;
        let p = self.pool.as_ref().filter(|_| self.any() && !e.kinds.is_empty())?;
        Some(Push {
            f: x.f,
            parts: p.parts.addr,
            lists: p.lists.addr,
            count: p.count.addr,
            kinds: c.data(&e.kinds),
            depth: x.t.depth[x.cur].tex,
            sheet_a: self.sheet.a.tex,
            sheet_b: self.sheet.b.tex,
            cap: MOST,
            ..Zeroable::zeroed()
        })
    }
}
