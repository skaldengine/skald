use super::Ctx;
use crate::{
    Look,
    frame::{
        flat::finish::{BLUR, FinishPush, rest, tuned},
        post::{PostPush, look::LookGpu},
    },
};
use anyhow::Result;
use bytemuck::Zeroable;
use skald_draw::{Format, Go, Pass, Plan, Slot, Step};
use skald_wgpu::{Bound, Card, Frame, Image, Shaders, Steps};

const FILE: &str = "flat_post.slang";
const FRONT: usize = 1;
const SRC: usize = 4;
const AUX: usize = 5;
const DST: usize = 6;
const PICTURE: usize = 7;

fn images(p: &mut Plan) -> [Slot; 8] {
    ["mask", "front", "side", "up", "source", "more", "dst", "picture"].map(|n| {
        let format = match n {
            "mask" => Format::R8,
            "picture" => Format::Rgba8,
            _ => Format::Rgba16F,
        };
        p.image(n, format)
    })
}
fn one(entry: &'static str, reads: &[usize], writes: usize) -> Result<Pass> {
    let mut p = Plan::new::<FinishPush>(entry);
    let all = images(&mut p);
    let reads: Vec<_> = reads.iter().map(|i| all[*i]).collect();
    p.step(Step::compute(FILE, entry, [8, 8, 1]).reads(&reads).writes(&[all[writes]]));
    p.done()
}
pub(super) fn passes() -> Result<[Pass; 3]> {
    Ok([one("down", &[SRC], DST)?, one("up", &[SRC, AUX], DST)?, one("finish", &[FRONT, SRC, AUX], PICTURE)?])
}
pub(super) fn display() -> Result<Pass> {
    let mut p = Plan::new::<PostPush>("display");
    let (from, to) = (p.image("picture", Format::Rgba8), p.image("shown", Format::Rgba8));
    p.step(Step::compute("post_display.slang", "display", [8, 8, 1]).reads(&[from]).writes(&[to]));
    p.done()
}

pub struct Finish {
    steps: [Steps; 3],
    display: Steps,
}
impl Finish {
    pub fn new(card: &Card, shaders: &Shaders) -> Result<Self> {
        let [down, up, last] = passes()?.map(|p| Steps::new(card, shaders, p));
        Ok(Self { steps: [down?, up?, last?], display: Steps::new(card, shaders, display()?)? })
    }
    pub fn record(&self, f: &mut Frame, x: &Ctx) {
        let (t, w, blank) = (x.t, x.w, &f.card.blank);
        let look = f.data(&[tuned(w.look, x.look)]);
        let push = |src: &Image, dst: &Image| FinishPush {
            f: x.f,
            look,
            size: dst.size.map(|s| s as f32),
            src_size: src.size.map(|s| s as f32),
            ..Zeroable::zeroed()
        };
        let [front, side, up] = &t.light;
        let mut go = |n: usize, [src, aux, dst, picture]: [&Image; 4], q: FinishPush, over: [u32; 2]| {
            let images = &[&t.mask, front, side, up, src, aux, dst, picture];
            self.steps[n].record(f, &Bound { buffers: &[], images }, &[(Go::Over([over[0], over[1], 1]), q)]);
        };
        let mut from = &t.scene;
        for (i, b) in t.bloom.iter().enumerate() {
            go(0, [from, blank, b, blank], FinishPush { mode: (i == 0) as u32, ..push(from, b) }, b.size);
            from = b;
        }
        for (b, more) in t.bloom_up.iter().zip(&t.bloom).rev() {
            go(1, [from, more, b, blank], FinishPush { amount: BLUR, ..push(from, b) }, b.size);
            from = b;
        }
        let q = FinishPush {
            scale: w.fit.scale,
            rest: rest(w),
            fade: x.v.fade,
            backdrop: x.v.backdrop,
            ..push(&t.scene, &t.ldr)
        };
        go(2, [&t.scene, from, blank, &t.ldr], q, t.ldr.size);
    }
    pub fn shows_apart(&self, look: &Look) -> bool {
        LookGpu::new(look, 0.0, None).last_step()
    }
    pub fn display(&self, f: &mut Frame, look: &Look, from: &Image, to: &Image) {
        let look = f.data(&[LookGpu::new(look, 0.0, None)]);
        let [w, h] = to.size;
        let job = [(Go::Over([w, h, 1]), PostPush::display(to.size, 0, look))];
        self.display.record(f, &Bound { buffers: &[], images: &[from, to] }, &job);
    }
}
