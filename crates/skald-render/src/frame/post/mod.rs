pub mod look;
mod motion;

use super::{
    Ctx,
    develop::{Develop, Plate},
    picture::Picture,
};
use crate::{Level, Look, Quality, View};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use look::LookGpu;
use motion::Motion;
use skald_gpu::{Cmd, Gpu, HdrSpace, Image, Pipe, Pipelines};
use std::{collections::HashMap, sync::Arc};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PostPush {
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
    dev: u64,
    look: u64,
    near: u32,
    tiles: [f32; 2],
    tile: f32,
    fine: u32,
    spread: f32,
}

impl PostPush {
    pub fn display(size: [u32; 2], dst: u32, look: u64) -> Self {
        Self { look, dst, size: size.map(|s| s as f32), ..Zeroable::zeroed() }
    }
}
pub struct Taste<'a> {
    pub q: &'a Quality,
    pub l: &'a Look,
    pub hdr: Option<HdrSpace>,
    pub n: u64,
}

pub struct Post {
    down: Pipe,
    up: Pipe,
    last: Pipe,
    display: Pipe,
    motion: Motion,
    movement: Pipe,
    pub develop: Develop,
}
impl Post {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let file = "post.slang";
        Ok(Self {
            down: pl.compute(file, "down"),
            up: pl.compute(file, "up"),
            last: pl.compute(file, "final"),
            display: pl.compute(file, "display"),
            motion: Motion::new(pl),
            movement: pl.compute("post_debug.slang", "movement"),
            develop: Develop::new(gpu, pl)?,
        })
    }

    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, w: &super::Wish, live: bool) -> Result<()> {
        self.motion.fit(gpu, w.out, w.look.motion_blur > 0.0, live)?;
        self.develop.fit(gpu, v, w.out, w.look.depth_of_field && w.quality.effects > Level::Off, live)
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, w: &Taste, luts: &HashMap<String, (u32, u64)>) -> Option<u64> {
        let (t, late, [ow, oh]) = (&x.t.full, &x.t.late, x.t.out);
        cmd.anew(&late.all());
        let own = LookGpu::new(w.l, x.v.backdrop, w.hdr);
        let look = cmd.data(&[own]);
        let mut plate = self.develop.begin(cmd, x, luts);
        let mut src = self.develop.focus(cmd, x, &plate, &t.taa[x.cur], &late.dof);
        if w.l.motion_blur > 0.0 {
            let base = PostPush { amount: w.l.motion_blur.min(1.0), ..self.push(x, src, None) };
            src = self.motion.record(cmd, x, src, &base, w.q.effects);
        }
        let light = w.q.effects <= Level::Low;
        let glow = self.bloom(cmd, x, src, &mut plate, w.n, light);
        let dev = self.develop.finish(cmd, &plate);
        let to = t.ldr.compute();
        cmd.sampled(&[glow, src]).storage(&[to]);
        let size = [ow as f32, oh as f32];
        let (amount, near) = (w.q.sharpen * w.l.sharpness, late.bloom_up[2].tex);
        let (mode, fine, spread) = (light as u32, late.bloom[0].tex, spread(x));
        let q = PostPush { aux: glow.tex, amount, size, look, near, dev, ..self.push(x, src, Some(to)) };
        let q = PostPush { mode, fine, spread, ..q };
        if x.v.debug >= 9 {
            cmd.sampled(&[&x.t.motion, &t.taa[x.old]]);
            let q = PostPush { aux: t.taa[x.old].tex, depth: x.t.motion.tex, ..q };
            cmd.dispatch_px(x.pl.get(self.movement), &q, ow, oh);
            t.ldr.done(cmd);
            return None;
        }
        cmd.dispatch_px(x.pl.get(self.last), &q, ow, oh);
        t.ldr.done(cmd);
        own.last_step().then_some(look)
    }
    pub fn display(&self, cmd: &Cmd, x: &Ctx, look: u64, ldr: &Picture) {
        let to = ldr.fetch(cmd);
        cmd.storage(&[to]);
        cmd.barrier();
        cmd.dispatch_px(x.pl.get(self.display), &PostPush { look, ..self.push(x, to, Some(to)) }, to.w(), to.h());
        ldr.done(cmd);
    }

    fn bloom<'a>(
        &self,
        cmd: &mut Cmd,
        x: &Ctx<'a>,
        src: &'a Image,
        plate: &mut Plate,
        n: u64,
        light: bool,
    ) -> &'a Image {
        let t = &x.t.late;
        let mut from = src;
        for (i, b) in t.bloom.iter().enumerate() {
            cmd.sampled(&[from]).storage(&[b]);
            let q = PostPush { mode: if i > 0 { 0 } else { 1 + light as u32 }, ..self.push(x, from, Some(b)) };
            cmd.dispatch_px(x.pl.get(self.down), &q, b.w(), b.h());
            from = b;
        }
        cmd.sampled(&[from]);
        self.develop.expose(cmd, x, plate, t, n);
        self.develop.glare(cmd, x, plate, t);
        for i in (light as usize..t.bloom.len() - 1).rev() {
            let b = &t.bloom_up[i];
            cmd.sampled(&[from, &t.bloom[i]]).storage(&[b]);
            let q = PostPush { aux: t.bloom[i].tex, amount: spread(x), ..self.push(x, from, Some(b)) };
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
            ..Zeroable::zeroed()
        }
    }
}
fn spread(x: &Ctx) -> f32 {
    x.v.env.glare.spread.clamp(0.0, 0.95)
}
