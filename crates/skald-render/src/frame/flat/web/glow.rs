use super::{
    Ctx,
    paint::{Lists, Paint},
};
use crate::frame::flat::glow::{GlowPush, base, used};
use anyhow::Result;
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Slot, Step, Target};
use skald_wgpu::{Bound, Card, Frame, Image, Shaders, Steps};

const FILE: &str = "flat_glow.slang";
const MASK: usize = 0;
const EMIT: usize = 4;
const FAR: usize = 5;
const DST: usize = 6;
const AROUND: [usize; 3] = [7, 8, 9];

fn images(p: &mut Plan) -> [Slot; 10] {
    let names = ["mask", "front", "side", "up", "emit", "far", "dst", "around front", "around side", "around up"];
    names.map(|n| p.image(n, if n == "mask" { Format::R8 } else { Format::Rgba16F }))
}
fn one(entry: &'static str, reads: &[usize], writes: &[usize]) -> Result<Pass> {
    let mut p = Plan::new::<GlowPush>(entry);
    let all = images(&mut p);
    let pick = |some: &[usize]| some.iter().map(|i| all[*i]).collect::<Vec<_>>();
    p.step(Step::compute(FILE, entry, [8, 8, 1]).reads(&pick(reads)).writes(&pick(writes)));
    p.done()
}
pub(super) fn passes() -> Result<[Pass; 4]> {
    Ok([
        one("pack", &[MASK, FAR], &[DST])?,
        one("shrink", &[EMIT], &[DST])?,
        one("cascade", &[EMIT, FAR], &[DST])?,
        one("collect", &[MASK, FAR], &AROUND)?,
    ])
}
pub(super) fn add() -> Result<Pass> {
    let mut p = Plan::new::<GlowPush>("flat glow");
    let all = images(&mut p);
    let targets = [1, 2, 3].map(|i| Target { image: all[i], clear: None });
    let draw = Draw::new("flat glow", FILE, ["add_vs", "add_fs"]).blend(Blend::Add);
    p.step(Step::raster(&targets, None, &[draw]).reads(&AROUND.map(|i| all[i])));
    p.done()
}

pub struct Glow {
    steps: [Steps; 4],
    add: Steps,
}
impl Glow {
    pub fn new(card: &Card, shaders: &Shaders) -> Result<Self> {
        let [pack, shrink, cascade, collect] = passes()?.map(|p| Steps::new(card, shaders, p));
        Ok(Self { steps: [pack?, shrink?, cascade?, collect?], add: Steps::new(card, shaders, add()?)? })
    }
    pub fn record(&self, f: &mut Frame, x: &Ctx, paint: &Paint, lists: &Lists) {
        paint.emit(f, x, lists);
        let (t, blank) = (x.t, &f.card.blank);
        let size = t.cells.size;
        let base = base(x.f, size, t.cells.levels, t.want.size[1] as f32 / x.w.fit.texels);
        let [front, side, up] = &t.light;
        let [a, b, c] = &t.around;
        let bound = |emit, far, dst| [&t.mask, front, side, up, emit, far, dst, a, b, c] as [&Image; 10];
        let mut go = |step: &Steps, images: [&Image; 10], q: GlowPush, over: [u32; 2]| {
            let job = [(Go::Over([over[0], over[1], 1]), q)];
            step.record(f, &Bound { buffers: &[], images: &images }, &job);
        };
        let [pack, shrink, cascade, collect] = &self.steps;
        go(pack, bound(blank, &t.raw, &t.levels[0]), base, size);
        for m in 1..t.levels.len() {
            let (from, to) = (&t.levels[m - 1], &t.levels[m]);
            let [size, dst_size] = [from, to].map(|i| i.size.map(|s| s as f32));
            go(shrink, bound(from, blank, to), GlowPush { size, dst_size, ..base }, to.size);
        }
        let mut far = &t.steps[(base.last as usize + 1) & 1];
        for n in (0..=base.last).rev() {
            let dst = &t.steps[n as usize & 1];
            let q = GlowPush { level: n, dst_size: dst.size.map(|s| s as f32), ..base };
            let used = used(size, n);
            go(cascade, bound(&t.emit, far, dst), q, [0, 1].map(|i| used[i].min(dst.size[i])));
            far = dst;
        }
        let q = GlowPush { dst_size: far.size.map(|s| s as f32), ..base };
        go(collect, bound(blank, far, blank), q, size);
        let images = &bound(blank, blank, blank);
        self.add.record(f, &Bound { buffers: &[], images }, &[(Go::Draw { corners: 3, copies: 1 }, base)]);
    }
}
