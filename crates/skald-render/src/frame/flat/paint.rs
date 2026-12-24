//! Alle Bilder von hinten nach vorn. Eine Liste, ein Zug, solange sich die Art zu mischen nicht ändert.
use super::{Ctx, NONE, targets::SCENE};
use crate::{
    Brush, LayerGpu, PoolGpu, Run, SpriteGpu,
    frame::pipes::{F16, overlay},
    own::{Shelf, is_effect},
};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Blend, Cmd, Kind, Pipe, Pipelines};
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PaintPush {
    f: u64,
    sprites: u64,
    layers: u64,
    values: u64,
    behind: u32,
    pad: u32,
}
/// Wasser und Luft brauchen nur ihre eigene Beschreibung
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OnePush {
    f: u64,
    what: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SparkPush {
    f: u64,
    kinds: u64,
    bursts: u64,
    layer: u64,
    count: u32,
    pad: u32,
}
/// Listen dieses Bildes auf der Karte
#[derive(Clone, Copy)]
pub struct Lists {
    sprites: u64,
    layers: u64,
    values: u64,
}
pub struct Paint {
    back: Pipe,
    plain: Pipe,
    multiply: Pipe,
    emit: Pipe,
    pool: Pipe,
    pool_emit: Pipe,
    air: Pipe,
    sparks: Pipe,
    sparks_emit: Pipe,
    /// Shader aus dem Ordner des Spiels, und ob sie sehen, was hinter ihnen liegt
    own: HashMap<String, (Pipe, bool)>,
}
impl Paint {
    pub fn new(pl: &mut Pipelines) -> Self {
        let (file, pool, spark) = ("flat_paint.slang", "flat_pool.slang", "flat_spark.slang");
        let mut multiply = overlay("flat multiply", file, ["vs", "multiply_fs"], SCENE);
        if let Kind::Graphics { blend, .. } = &mut multiply.kind {
            *blend = Blend::Multiply;
        }
        Self {
            back: pl.add(overlay("flat back", file, ["back_vs", "back_fs"], SCENE)),
            plain: pl.add(overlay("flat sprites", file, ["vs", "fs"], SCENE)),
            multiply: pl.add(multiply),
            emit: pl.add(overlay("flat emit", file, ["vs", "emit_fs"], F16)),
            pool: pl.add(overlay("flat pool", pool, ["vs", "fs"], SCENE)),
            pool_emit: pl.add(overlay("flat pool light", pool, ["vs", "emit_fs"], F16)),
            air: pl.add(overlay("flat air", "flat_air.slang", ["vs", "fs"], SCENE)),
            sparks: pl.add(overlay("flat sparks", spark, ["vs", "fs"], SCENE)),
            sparks_emit: pl.add(overlay("flat sparks light", spark, ["vs", "emit_fs"], F16)),
            own: HashMap::new(),
        }
    }
    /// Eigene Shader des Spiels anmelden, die `pl` schon kennt. Übersetzt wird jeder nur einmal
    pub fn effects(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.enlist(pl)? { pl.refresh().map(drop).context("effect of a sprite") } else { Ok(()) }
    }
    /// Nur anmelden. Rückgabe: Es sind neue dabei, die noch zu übersetzen sind
    pub fn enlist(&mut self, pl: &mut Pipelines) -> Result<bool> {
        let mut new = false;
        let names: Vec<String> = pl.own().files.keys().filter_map(|f| Some(f.strip_suffix(".slang")?.into())).collect();
        for n in names {
            let file = Shelf::file(&n);
            let text = pl.text(&file)?;
            if let Some(o) = self.own.get_mut(&n) {
                // Beim Schreiben am Shader kann das dazukommen
                o.1 = text.contains("behind(");
                continue;
            }
            if !is_effect(&text) {
                // Gehört zu einem anderen, der ihn einbindet
                continue;
            }
            let behind = text.contains("behind(");
            // Es sind wenige, und sie gelten, solange das Programm läuft
            let file: &'static str = Box::leak(file.into_boxed_str());
            self.own.insert(n, (pl.add(overlay("flat effect", file, ["vs", "fs"], SCENE)), behind));
            new = true;
        }
        Ok(new)
    }
    /// Liste aller Bilder mit ihren Nummern auf der Karte
    pub(super) fn lists(&self, cmd: &Cmd, x: &Ctx, ids: &[[u32; 3]]) -> Lists {
        let link = |s: &SpriteGpu| {
            let [color, normal, glow] = ids.get(s.color as usize).copied().unwrap_or([0, NONE, NONE]);
            SpriteGpu { color, normal, glow, ..*s }
        };
        let list: Vec<SpriteGpu> = x.w.sprites.iter().map(link).collect();
        let sprites = if list.is_empty() { 0 } else { cmd.data(&list) };
        let values = if x.w.values.is_empty() { cmd.data(&[[0f32; 4]]) } else { cmd.data(&x.w.values) };
        Lists { sprites, layers: cmd.data(&x.w.layers), values }
    }
    fn push(&self, x: &Ctx, l: &Lists, first: u32) -> PaintPush {
        let sprites = l.sprites + first as u64 * size_of::<SpriteGpu>() as u64;
        let behind = x.t.behind.as_ref().map_or(0, |b| b.tex);
        PaintPush { f: x.f, sprites, layers: l.layers, values: l.values, behind, pad: 0 }
    }
    /// Nur was leuchtet oder Licht weitergibt
    pub(super) fn emit(&self, c: &Cmd, x: &Ctx, l: &Lists) {
        for r in &x.w.runs {
            match r.brush {
                Brush::Pool(i) => {
                    if x.w.pools[i as usize].gpu.glow > 0.0 {
                        self.pool(c, x, i, self.pool_emit);
                    }
                }
                Brush::Air(_) => {}
                Brush::Sparks => self.sparks(c, x, l, self.sparks_emit),
                Brush::Plain | Brush::Multiply | Brush::Effect(_) => {
                    c.bind(x.pl.get(self.emit), &self.push(x, l, r.first));
                    c.draw(r.count * 6, 1);
                }
            }
        }
    }
    /// Alle Teilchen in einem Zug
    fn sparks(&self, c: &Cmd, x: &Ctx, l: &Lists, pipe: Pipe) {
        let s = &x.w.sparks;
        if s.bursts.is_empty() {
            return;
        }
        let layer = l.layers + s.layer as u64 * size_of::<LayerGpu>() as u64;
        let (kinds, bursts, count) = (c.data(&s.kinds), c.data(&s.bursts), s.bursts.len() as u32);
        c.bind(x.pl.get(pipe), &SparkPush { f: x.f, kinds, bursts, layer, count, pad: 0 });
        c.draw(s.count * 6, 1);
    }
    fn pool(&self, c: &Cmd, x: &Ctx, i: u32, pipe: Pipe) {
        let p = &x.w.pools[i as usize];
        let at = c.data(&p.heights);
        let heights = [at as u32, (at >> 32) as u32];
        let behind = x.t.behind.as_ref().map_or(0, |b| b.tex);
        let g = PoolGpu { heights, count: p.heights.len() as u32, behind, ..p.gpu };
        c.bind(x.pl.get(pipe), &OnePush { f: x.f, what: c.data(&[g]) });
        c.draw(6, 1);
    }
    fn own(&self, x: &Ctx, i: u32) -> Option<(Pipe, bool)> {
        self.own.get(x.w.effects.get(i as usize)?).copied()
    }
    /// Braucht er das Bild, das bis hier entstanden ist?
    fn looks_behind(&self, x: &Ctx, b: Brush) -> bool {
        match b {
            Brush::Pool(_) => true,
            Brush::Effect(i) => self.own(x, i).is_some_and(|o| o.1),
            _ => false,
        }
    }
    pub(super) fn needs_behind(&self, x: &Ctx) -> bool {
        x.w.runs.iter().any(|r| self.looks_behind(x, r.brush))
    }
    pub(super) fn record(&self, cmd: &mut Cmd, x: &Ctx, l: &Lists) {
        let runs = &x.w.runs;
        let mut from = 0;
        while from == 0 || from < runs.len() {
            let more = runs.iter().skip(from + 1).position(|r| self.looks_behind(x, r.brush));
            let to = more.map_or(runs.len(), |n| from + 1 + n);
            let part = &runs[from.min(to)..to];
            let first = from == 0;
            if part.first().is_some_and(|r| self.looks_behind(x, r.brush))
                && let Some(b) = &x.t.behind
            {
                if first {
                    self.pass(cmd, x, l, &[], true);
                }
                cmd.blit(&x.t.scene, b);
                cmd.sampled(&[b]);
                self.pass(cmd, x, l, part, false);
            } else {
                self.pass(cmd, x, l, part, first);
            }
            from = to.max(1);
        }
        cmd.sampled(&[&x.t.scene]);
    }
    fn pass(&self, cmd: &mut Cmd, x: &Ctx, l: &Lists, runs: &[Run], first: bool) {
        let clear = first.then_some([0.0, 0.0, 0.0, 1.0]);
        cmd.render(&[Attach { img: &x.t.scene, clear }], None, |c| {
            if first {
                c.bind(x.pl.get(self.back), &self.push(x, l, 0));
                c.draw(3, 1);
            }
            for r in runs {
                let pipe = match r.brush {
                    Brush::Plain => self.plain,
                    Brush::Multiply => self.multiply,
                    Brush::Effect(i) => self.own(x, i).map_or(self.plain, |o| o.0),
                    Brush::Pool(i) => {
                        self.pool(c, x, i, self.pool);
                        continue;
                    }
                    Brush::Sparks => {
                        self.sparks(c, x, l, self.sparks);
                        continue;
                    }
                    Brush::Air(i) => {
                        let what = c.data(&[x.w.airs[i as usize]]);
                        c.bind(x.pl.get(self.air), &OnePush { f: x.f, what });
                        c.draw(6, 1);
                        continue;
                    }
                };
                c.bind(x.pl.get(pipe), &self.push(x, l, r.first));
                c.draw(r.count * 6, 1);
            }
        });
    }
}
