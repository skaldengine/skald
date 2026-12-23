//! Nachbearbeitung in voller Auflösung: Schärfentiefe, Bewegungsunschärfe, Überstrahlen, Belichtungsmessung und
//! Tonkurve. Nach der Oberfläche folgt auf Wunsch noch die Anpassung an Augen und Bildschirm.
mod look;
mod motion;

use super::Ctx;
use crate::{Level, Look, Quality};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use look::LookGpu;
use motion::Motion;
use skald_gpu::{Buffer, Cmd, Gpu, HdrSpace, Image, Pipe, Pipelines};
use std::sync::Arc;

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
    look: u64,
    /// Bewegungsunschärfe: Kacheln. Zuletzt: weiches Bild für den Hintergrund von Menüs
    near: u32,
    tiles: [f32; 2],
    tile: f32,
}

pub struct Post {
    down: Pipe,
    up: Pipe,
    meter: Pipe,
    dof: Pipe,
    last: Pipe,
    display: Pipe,
    motion: Motion,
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
            display: pl.compute(file, "display"),
            motion: Motion::new(pl),
            movement: pl.compute("post_debug.slang", "movement"),
            expo,
        })
    }

    /// Platz für das, was gerade eingeschaltet ist
    pub fn fit(&mut self, gpu: &Arc<Gpu>, out: [u32; 2], l: &Look, live: bool) -> Result<()> {
        self.motion.fit(gpu, out, l.motion_blur > 0.0, live)
    }
    /// Rückgabe: Adresse von [`LookGpu`] für [`Self::display`], falls es danach noch etwas zu tun gibt
    pub fn record(&self, cmd: &Cmd, x: &Ctx, q: &Quality, l: &Look, hdr: Option<HdrSpace>) -> Option<u64> {
        let (t, [ow, oh]) = (&x.t.full, x.t.out);
        let own = LookGpu::new(l, x.v.backdrop, hdr);
        let look = cmd.data(&[own]);
        let mut src = &t.taa[x.cur];
        if x.v.cam.aperture > 0.0 && l.depth_of_field && q.effects > Level::Off {
            cmd.sampled(&[src]).storage(&[&t.dof]);
            let mode = q.effects.of([16, 16, 28, 44, 90]);
            cmd.dispatch_px(x.pl.get(self.dof), &PostPush { mode, ..self.push(x, src, Some(&t.dof)) }, ow, oh);
            src = &t.dof;
        }
        if l.motion_blur > 0.0 {
            let base = PostPush { amount: l.motion_blur.min(1.0), ..self.push(x, src, None) };
            src = self.motion.record(cmd, x, src, &base, q.effects);
        }
        let glow = self.bloom(cmd, x, src);
        cmd.sampled(&[glow, src]).storage(&[&t.ldr]);
        let size = [ow as f32, oh as f32];
        let (amount, near) = (q.sharpen * l.sharpness, t.bloom_up[2].tex);
        let q = PostPush { aux: glow.tex, amount, size, look, near, ..self.push(x, src, Some(&t.ldr)) };
        if x.v.debug >= 9 {
            cmd.sampled(&[&x.t.motion, &t.taa[x.old]]);
            let q = PostPush { aux: t.taa[x.old].tex, depth: x.t.motion.tex, ..q };
            cmd.dispatch_px(x.pl.get(self.movement), &q, ow, oh);
            return None;
        }
        cmd.dispatch_px(x.pl.get(self.last), &q, ow, oh);
        own.last_step().then_some(look)
    }
    /// Farben für Sehschwächen, Gamma und HDR, auch über der Oberfläche
    pub fn display(&self, cmd: &Cmd, x: &Ctx, look: u64, ldr: &Image) {
        cmd.storage(&[ldr]);
        cmd.barrier();
        cmd.dispatch_px(x.pl.get(self.display), &PostPush { look, ..self.push(x, ldr, Some(ldr)) }, ldr.w(), ldr.h());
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
            ..Zeroable::zeroed()
        }
    }
}
