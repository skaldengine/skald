use super::{Ctx, Set};
use crate::{
    FlatLook, FlatView, Look,
    frame::{
        picture::Picture,
        post::{PostPush, look::LookGpu},
    },
};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct FinishPush {
    pub(super) f: u64,
    pub(super) look: u64,
    pub(super) src: u32,
    pub(super) dst: u32,
    pub(super) aux: u32,
    pub(super) mode: u32,
    pub(super) size: [f32; 2],
    pub(super) src_size: [f32; 2],
    pub(super) scale: f32,
    pub(super) rest: [f32; 2],
    pub(super) fade: f32,
    pub(super) backdrop: f32,
    pub(super) amount: f32,
}
pub(super) const BLUR: f32 = 0.85;

pub(super) fn tuned(mut l: FlatLook, own: &Look) -> FlatLook {
    l.exposure *= own.brightness.clamp(0.1, 4.0);
    l.bloom *= own.bloom.max(0.0);
    l.grain *= own.grain.max(0.0);
    l.vignette *= own.vignette.max(0.0);
    l.fringe *= own.aberration.max(0.0);
    l
}
pub(super) fn rest(w: &FlatView) -> [f32; 2] {
    let k = w.fit.texels * w.fit.scale;
    [(w.rest[0] * k).round() / w.fit.scale, -(w.rest[1] * k).round() / w.fit.scale]
}

pub struct Finish {
    down: Pipe,
    up: Pipe,
    last: Pipe,
    display: Pipe,
}
impl Finish {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "flat_post.slang";
        Self {
            down: pl.compute(file, "down"),
            up: pl.compute(file, "up"),
            last: pl.compute(file, "finish"),
            display: pl.compute("post_display.slang", "display"),
        }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx) {
        let (t, w) = (x.t, x.w);
        let look = cmd.data(&[tuned(w.look, x.s.look)]);
        let push = |src: &Image, dst: &Image| FinishPush {
            f: x.f,
            look,
            src: src.tex,
            dst: dst.rw[0],
            size: [dst.w() as f32, dst.h() as f32],
            src_size: [src.w() as f32, src.h() as f32],
            ..Zeroable::zeroed()
        };
        let mut from = &t.scene;
        for (i, b) in t.bloom.iter().enumerate() {
            cmd.sampled(&[from]).storage(&[b]);
            let q = FinishPush { mode: (i == 0) as u32, ..push(from, b) };
            cmd.dispatch_px(x.pl.get(self.down), &q, b.w(), b.h());
            from = b;
        }
        for i in (0..t.bloom_up.len()).rev() {
            let b = &t.bloom_up[i];
            cmd.sampled(&[from, &t.bloom[i]]).storage(&[b]);
            let q = FinishPush { aux: t.bloom[i].tex, amount: BLUR, ..push(from, b) };
            cmd.dispatch_px(x.pl.get(self.up), &q, b.w(), b.h());
            from = b;
        }
        let to = t.ldr.compute();
        cmd.sampled(&[from, &t.scene]).storage(&[to]);
        let rest = rest(w);
        let q = FinishPush {
            aux: from.tex,
            scale: w.fit.scale,
            rest,
            fade: x.v.fade,
            backdrop: x.v.backdrop,
            ..push(&t.scene, to)
        };
        cmd.dispatch_px(x.pl.get(self.last), &q, to.w(), to.h());
        t.ldr.done(cmd);
    }
    pub fn display(&self, cmd: &mut Cmd, pl: &Pipelines, s: &Set, ldr: &Picture) {
        let own = LookGpu::new(s.look, 0.0, s.hdr);
        if !own.last_step() {
            return;
        }
        let look = cmd.data(&[own]);
        let to = ldr.fetch(cmd);
        cmd.storage(&[to]);
        cmd.barrier();
        let [w, h] = [to.w(), to.h()];
        cmd.dispatch_px(pl.get(self.display), &PostPush::display([w, h], to.rw[0], look), w, h);
        ldr.done(cmd);
    }
}
