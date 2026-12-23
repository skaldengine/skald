//! Nachbearbeitung in voller Auflösung: Überstrahlen, Schärfe und das fertige Bild. Belichtung, Farben und Unschärfe
//! stehen in `develop`.
use super::{
    Ctx,
    develop::{Develop, Plate},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, Image, Pipe, Pipelines};
use std::collections::HashMap;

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
    /// Adresse der Werte aus `develop`
    dev: u64,
}

pub struct Post {
    down: Pipe,
    up: Pipe,
    last: Pipe,
    pub develop: Develop,
}
impl Post {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let file = "post.slang";
        Ok(Self {
            down: pl.compute(file, "down"),
            up: pl.compute(file, "up"),
            last: pl.compute(file, "final"),
            develop: Develop::new(gpu, pl)?,
        })
    }

    /// `luts`: geladene Farbtabellen
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, sharpen: f32, luts: &HashMap<String, (u32, u64)>) {
        let (t, [ow, oh]) = (&x.t.full, x.t.out);
        let mut plate = self.develop.begin(cmd, x, luts);
        let src = self.develop.focus(cmd, x, &plate, &t.taa[x.cur], &t.dof);
        let glow = self.bloom(cmd, x, src, &mut plate);
        let dev = self.develop.finish(cmd, &plate);
        cmd.sampled(&[glow, src]).storage(&[&t.ldr]);
        let size = [ow as f32, oh as f32];
        let q = PostPush { aux: glow.tex, amount: sharpen, size, dev, ..self.push(x, src, Some(&t.ldr)) };
        cmd.dispatch_px(x.pl.get(self.last), &q, ow, oh);
    }

    /// Helles in sechs Stufen verkleinern, daran die Belichtung messen und weich wieder vergrößern
    fn bloom<'a>(&self, cmd: &mut Cmd, x: &Ctx<'a>, src: &'a Image, plate: &mut Plate) -> &'a Image {
        let t = &x.t.full;
        let mut from = src;
        for (i, b) in t.bloom.iter().enumerate() {
            cmd.sampled(&[from]).storage(&[b]);
            let q = PostPush { mode: (i == 0) as u32, ..self.push(x, from, Some(b)) };
            cmd.dispatch_px(x.pl.get(self.down), &q, b.w(), b.h());
            from = b;
        }
        cmd.sampled(&[from]);
        self.develop.expose(cmd, x, plate, t);
        self.develop.glare(cmd, x, plate, t);
        let spread = x.v.env.glare.spread.clamp(0.0, 0.95);
        for i in (0..t.bloom.len() - 1).rev() {
            let b = &t.bloom_up[i];
            cmd.sampled(&[from, &t.bloom[i]]).storage(&[b]);
            let q = PostPush { aux: t.bloom[i].tex, amount: spread, ..self.push(x, from, Some(b)) };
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
            expo: self.develop.expo.addr,
            dev: 0,
        }
    }
}
