use super::Ctx;
use crate::{
    Brush, FlatView, LayerGpu, PoolGpu, Run, SpriteGpu,
    frame::flat::{
        NONE,
        paint::{OnePush, PaintPush, SparkPush},
    },
};
use anyhow::Result;
use bytemuck::NoUninit;
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Slot, Step, Target};
use skald_wgpu::{Bound, Card, Frame, Image, Shaders, Steps, Stroke};

const PAINT: &str = "flat_paint.slang";
const POOL: &str = "flat_pool.slang";
const SPARK: &str = "flat_spark.slang";
const SHEETS: u32 = 3;
const SPRITE: u64 = size_of::<SpriteGpu>() as u64;

pub type Words = [u32; 10];
fn words<T: NoUninit>(values: T) -> Words {
    let mut all = Words::default();
    bytemuck::bytes_of_mut(&mut all)[..size_of::<T>()].copy_from_slice(bytemuck::bytes_of(&values));
    all
}

#[derive(Clone, Copy)]
#[repr(usize)]
enum Kind {
    Back,
    Plain,
    Multiply,
    Pool,
    Air,
    Sparks,
}
#[derive(Clone, Copy)]
#[repr(usize)]
enum Lights {
    Plain,
    Pool,
    Sparks,
}

fn over(name: &'static str, file: &'static str, entries: [&'static str; 2]) -> Draw {
    Draw::new(name, file, entries).blend(Blend::Premul)
}
fn seen(p: &mut Plan) -> [Slot; 5] {
    let mask = p.image("mask", Format::R8);
    let [front, side, up, behind] = ["front", "side", "up", "behind"].map(|n| p.image(n, Format::Rgba16F));
    [mask, front, side, up, behind]
}
pub(super) fn scene(format: Format) -> Result<Pass> {
    let mut p = Plan::new::<Words>("flat scene");
    let (seen, image) = (seen(&mut p), p.image("scene", format));
    if format == Format::Rg11b10F {
        p.draws_also_on(format);
    }
    let draws = [
        over("flat back", PAINT, ["back_vs", "back_fs"]),
        over("flat sprites", PAINT, ["vs", "fs"]).sheets(SHEETS),
        over("flat multiply", PAINT, ["vs", "multiply_fs"]).blend(Blend::Multiply).sheets(SHEETS),
        over("flat pool", POOL, ["vs", "fs"]),
        over("flat air", "flat_air.slang", ["vs", "fs"]),
        over("flat sparks", SPARK, ["vs", "fs"]),
    ];
    let clear = Some([0.0, 0.0, 0.0, 1.0]);
    p.step(Step::raster(&[Target { image, clear }], None, &draws).reads(&seen));
    p.done()
}
pub(super) fn emit() -> Result<Pass> {
    let mut p = Plan::new::<Words>("flat emit");
    let (seen, image) = (seen(&mut p), p.image("light", Format::Rgba16F));
    let draws = [
        over("flat emit", PAINT, ["vs", "emit_fs"]).sheets(SHEETS),
        over("flat pool light", POOL, ["vs", "emit_fs"]),
        over("flat sparks light", SPARK, ["vs", "emit_fs"]),
    ];
    p.step(Step::raster(&[Target { image, clear: Some([0.0; 4]) }], None, &draws).reads(&seen));
    p.done()
}

pub fn needs_behind(w: &FlatView) -> bool {
    w.runs.iter().any(looks_behind)
}
fn looks_behind(r: &Run) -> bool {
    matches!(r.brush, Brush::Pool(_))
}

pub struct Lists {
    sprites: u64,
    layers: u64,
    values: u64,
    pools: Vec<u64>,
    airs: Vec<u64>,
    kinds: u64,
    bursts: u64,
    pages: Vec<[Image; 3]>,
}
impl Lists {
    pub fn new(f: &mut Frame, w: &FlatView, pages: Vec<([Image; 3], [bool; 2])>) -> Self {
        let link = |s: &SpriteGpu| {
            let [normal, glow] = pages.get(s.color as usize).map_or([false; 2], |p| p.1);
            let number = |is: bool| if is { 0 } else { NONE };
            SpriteGpu { color: 0, normal: number(normal), glow: number(glow), ..*s }
        };
        let sprites: Vec<_> = w.sprites.iter().map(link).collect();
        let mut pool = |p: &crate::PoolView| {
            let at = f.data(&p.heights);
            let heights = [at as u32, (at >> 32) as u32];
            f.data(&[PoolGpu { heights, count: p.heights.len() as u32, behind: 0, ..p.gpu }])
        };
        let pools = w.pools.iter().map(&mut pool).collect();
        Self {
            pools,
            sprites: f.data(&sprites),
            layers: f.data(&w.layers),
            values: if w.values.is_empty() { f.data(&[[0f32; 4]]) } else { f.data(&w.values) },
            airs: w.airs.iter().map(|a| f.data(&[*a])).collect(),
            kinds: f.data(&w.sparks.kinds),
            bursts: f.data(&w.sparks.bursts),
            pages: pages.into_iter().map(|p| p.0).collect(),
        }
    }
}

pub struct Paint {
    scene: Steps,
    emit: Steps,
}
impl Paint {
    pub fn new(card: &Card, shaders: &Shaders) -> Result<Self> {
        let scene = Steps::new(card, shaders, scene(card.scene)?)?;
        Ok(Self { scene, emit: Steps::new(card, shaders, emit()?)? })
    }
    pub fn emit(&self, f: &mut Frame, x: &Ctx, l: &Lists) {
        let (card, mut strokes) = (f.card, vec![]);
        for r in &x.w.runs {
            match r.brush {
                Brush::Pool(i) if x.w.pools[i as usize].gpu.glow > 0.0 => {
                    strokes.push(one(Lights::Pool as usize, x, l.pools[i as usize]));
                }
                Brush::Pool(_) | Brush::Air(_) => {}
                Brush::Sparks => strokes.extend(sparks(Lights::Sparks as usize, x, l)),
                _ => sprites(Lights::Plain as usize, (card, x), l, r, &mut strokes),
            }
        }
        self.emit.paint(f, 0, &bound(x, &card.blank, &x.t.raw).all(), true, &strokes);
    }
    pub fn record(&self, f: &mut Frame, x: &Ctx, l: &Lists) {
        let runs = &x.w.runs;
        let mut from = 0;
        while from == 0 || from < runs.len() {
            let more = runs.iter().skip(from + 1).position(looks_behind);
            let to = more.map_or(runs.len(), |n| from + 1 + n);
            let part = &runs[from.min(to)..to];
            let first = from == 0;
            if part.first().is_some_and(looks_behind)
                && let Some(behind) = &x.t.behind
            {
                if first {
                    self.pass(f, x, l, &[], true);
                }
                f.copy(&x.t.scene, behind, [0; 2]);
                self.pass(f, x, l, part, false);
            } else {
                self.pass(f, x, l, part, first);
            }
            from = to.max(1);
        }
    }
    fn pass(&self, f: &mut Frame, x: &Ctx, l: &Lists, runs: &[Run], first: bool) {
        let (card, mut strokes) = (f.card, vec![]);
        if first {
            let go = Go::Draw { corners: 3, copies: 1 };
            strokes.push(Stroke { draw: Kind::Back as usize, go, values: words(push(x, l, 0)), sheets: vec![] });
        }
        for r in runs {
            match r.brush {
                Brush::Pool(i) => strokes.push(one(Kind::Pool as usize, x, l.pools[i as usize])),
                Brush::Air(i) => strokes.push(one(Kind::Air as usize, x, l.airs[i as usize])),
                Brush::Sparks => strokes.extend(sparks(Kind::Sparks as usize, x, l)),
                Brush::Multiply => sprites(Kind::Multiply as usize, (card, x), l, r, &mut strokes),
                Brush::Plain | Brush::Effect(_) => {
                    sprites(Kind::Plain as usize, (card, x), l, r, &mut strokes);
                }
            }
        }
        self.scene.paint(f, 0, &bound(x, &card.blank, &x.t.scene).all(), first, &strokes);
    }
}

struct Images<'a>([&'a Image; 6]);
impl<'a> Images<'a> {
    fn all(&'a self) -> Bound<'a> {
        Bound { buffers: &[], images: &self.0 }
    }
}
fn bound<'a>(x: &Ctx<'a>, blank: &'a Image, on: &'a Image) -> Images<'a> {
    let [front, side, up] = &x.t.light;
    Images([&x.t.mask, front, side, up, x.t.behind.as_ref().unwrap_or(blank), on])
}

fn push(x: &Ctx, l: &Lists, first: u32) -> PaintPush {
    let sprites = l.sprites + first as u64 * SPRITE;
    PaintPush { f: x.f, sprites, layers: l.layers, values: l.values, behind: 0, pad: 0 }
}
fn sprites<'a>(draw: usize, (card, x): (&'a Card, &Ctx), l: &'a Lists, r: &Run, strokes: &mut Vec<Stroke<'a, Words>>) {
    let mut first = r.first;
    let all = &x.w.sprites[first as usize..(first + r.count) as usize];
    for part in all.chunk_by(|a, b| a.color == b.color) {
        let sheets = match l.pages.get(part[0].color as usize) {
            Some(page) => page.iter().collect(),
            None => vec![&card.blank; SHEETS as usize],
        };
        let go = Go::Draw { corners: part.len() as u32 * 6, copies: 1 };
        strokes.push(Stroke { draw, go, values: words(push(x, l, first)), sheets });
        first += part.len() as u32;
    }
}
fn one<'a>(draw: usize, x: &Ctx, what: u64) -> Stroke<'a, Words> {
    let go = Go::Draw { corners: 6, copies: 1 };
    Stroke { draw, go, values: words(OnePush { f: x.f, what }), sheets: vec![] }
}
fn sparks<'a>(draw: usize, x: &Ctx, l: &Lists) -> Option<Stroke<'a, Words>> {
    let s = &x.w.sparks;
    let layer = l.layers + s.layer as u64 * size_of::<LayerGpu>() as u64;
    let count = s.bursts.len() as u32;
    let values = SparkPush { f: x.f, kinds: l.kinds, bursts: l.bursts, layer, count, pad: 0 };
    let go = Go::Draw { corners: s.count * 6, copies: 1 };
    (count > 0).then(|| Stroke { draw, go, values: words(values), sheets: vec![] })
}
