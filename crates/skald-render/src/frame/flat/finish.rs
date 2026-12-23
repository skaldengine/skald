//! Überstrahlen und Entwickeln. Danach hat das Bild die Größe des Bildschirms.
use super::Ctx;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FinishPush {
    f: u64,
    look: u64,
    src: u32,
    dst: u32,
    aux: u32,
    mode: u32,
    size: [f32; 2],
    src_size: [f32; 2],
    scale: f32,
    rest: [f32; 2],
    fade: f32,
    backdrop: f32,
    amount: f32,
}
pub struct Finish {
    down: Pipe,
    up: Pipe,
    last: Pipe,
}
impl Finish {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "flat_post.slang";
        Self { down: pl.compute(file, "down"), up: pl.compute(file, "up"), last: pl.compute(file, "finish") }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx) {
        let (t, w) = (x.t, x.w);
        let look = cmd.data(&[w.look]);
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
            let q = FinishPush { aux: t.bloom[i].tex, amount: 0.85, ..push(from, b) };
            cmd.dispatch_px(x.pl.get(self.up), &q, b.w(), b.h());
            from = b;
        }
        cmd.sampled(&[from, &t.scene]).storage(&[&t.ldr]);
        // Der Rest der Kamera in ganzen Bildschirmpunkten, damit die Kanten scharf bleiben
        let k = w.fit.texels * w.fit.scale;
        let rest = [(w.rest[0] * k).round() / w.fit.scale, -(w.rest[1] * k).round() / w.fit.scale];
        let q = FinishPush {
            aux: from.tex,
            scale: w.fit.scale,
            rest,
            fade: x.v.fade,
            backdrop: x.v.backdrop,
            ..push(&t.scene, &t.ldr)
        };
        cmd.dispatch_px(x.pl.get(self.last), &q, t.ldr.w(), t.ldr.h());
    }
}
