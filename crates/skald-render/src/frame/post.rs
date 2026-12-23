//! Nachbearbeitung in voller Auflösung: Schärfentiefe, Überstrahlen, Belichtungsmessung und Tonkurve.
use super::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu, Image, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostPush {
    f: u64,
    src: u32,
    dst: u32,
    aux: u32,
    depth: u32,
    size: [f32; 2],
    src_size: [f32; 2],
    amount: f32,
    mode: u32,
    expo: u64,
}

pub struct Post {
    down: Pipe,
    up: Pipe,
    meter: Pipe,
    dof: Pipe,
    last: Pipe,
    /// Kontrollansichten für die Bewegung
    movement: Pipe,
    /// Belichtung, die sich träge anpasst
    pub expo: Buffer,
}
impl Post {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let file = "post.slang";
        let expo = gpu.buffer_with("expo", &[0f32; 4])?;
        Ok(Self {
            down: pl.compute(file, "down"),
            up: pl.compute(file, "up"),
            meter: pl.compute(file, "meter"),
            dof: pl.compute(file, "dof"),
            last: pl.compute(file, "final"),
            movement: pl.compute("post_debug.slang", "movement"),
            expo,
        })
    }

    pub fn record(&self, cmd: &Cmd, x: &Ctx, sharpen: f32) {
        let (t, [ow, oh]) = (&x.t.full, x.t.out);
        let mut src = &t.taa[x.cur];
        if x.v.cam.aperture > 0.0 {
            cmd.sampled(&[src]).storage(&[&t.dof]);
            cmd.dispatch_px(x.pl.get(self.dof), &self.push(x, src, Some(&t.dof)), ow, oh);
            src = &t.dof;
        }
        let glow = self.bloom(cmd, x, src);
        cmd.sampled(&[glow, src]).storage(&[&t.ldr]);
        let size = [ow as f32, oh as f32];
        let q = PostPush { aux: glow.tex, amount: sharpen, size, ..self.push(x, src, Some(&t.ldr)) };
        if x.v.debug >= 8 {
            cmd.sampled(&[&x.t.motion, &t.taa[x.old]]);
            let q = PostPush { aux: t.taa[x.old].tex, depth: x.t.motion.tex, ..q };
            return cmd.dispatch_px(x.pl.get(self.movement), &q, ow, oh);
        }
        cmd.dispatch_px(x.pl.get(self.last), &q, ow, oh);
    }

    /// Helles in sechs Stufen verkleinern, daran die Belichtung messen und weich wieder vergrößern
    fn bloom<'a>(&self, cmd: &Cmd, x: &Ctx<'a>, src: &'a Image) -> &'a Image {
        let t = &x.t.full;
        let mut from = src;
        for (i, b) in t.bloom.iter().enumerate() {
            cmd.sampled(&[from]).storage(&[b]);
            let q = PostPush { mode: (i == 0) as u32, ..self.push(x, from, Some(b)) };
            cmd.dispatch_px(x.pl.get(self.down), &q, b.w(), b.h());
            from = b;
        }
        cmd.sampled(&[from]);
        cmd.dispatch(x.pl.get(self.meter), &self.push(x, &t.bloom[4], None), [1, 1, 1]);
        cmd.barrier();
        for i in (0..t.bloom.len() - 1).rev() {
            let b = &t.bloom_up[i];
            cmd.sampled(&[from, &t.bloom[i]]).storage(&[b]);
            let q = PostPush { aux: t.bloom[i].tex, amount: 0.62, ..self.push(x, from, Some(b)) };
            cmd.dispatch_px(x.pl.get(self.up), &q, b.w(), b.h());
            from = b;
        }
        from
    }

    fn push(&self, x: &Ctx, src: &Image, dst: Option<&Image>) -> PostPush {
        let d = dst.unwrap_or(src);
        PostPush {
            f: x.f,
            src: src.tex,
            dst: dst.map_or(0, |d| d.rw[0]),
            aux: 0,
            depth: x.t.depth[x.cur].tex,
            size: [d.w() as f32, d.h() as f32],
            src_size: [src.w() as f32, src.h() as f32],
            amount: 0.0,
            mode: 0,
            expo: self.expo.addr,
        }
    }
}
