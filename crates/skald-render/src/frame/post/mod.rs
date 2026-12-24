//! Nachbearbeitung in voller Auflösung: Bewegungsunschärfe, Überstrahlen, Schärfe und das fertige Bild. Belichtung,
//! Farben und Tiefenschärfe stehen in `develop`. Nach der Oberfläche folgt auf Wunsch noch die Anpassung an Augen und
//! Bildschirm.
pub mod look;
mod motion;

use super::{
    Ctx,
    develop::{Develop, Plate},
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
    /// Adresse der Werte aus `develop`
    dev: u64,
    look: u64,
    /// Bewegungsunschärfe: Kacheln. Zuletzt: weiches Bild für den Hintergrund von Menüs
    near: u32,
    tiles: [f32; 2],
    tile: f32,
}

impl PostPush {
    /// Nur für `display`: das fertige Bild und die Adresse von [`LookGpu`]
    pub fn display(ldr: &Image, look: u64) -> Self {
        let size = [ldr.w() as f32, ldr.h() as f32];
        Self { look, dst: ldr.rw[0], size, ..Zeroable::zeroed() }
    }
}
/// Was Rechner und Spieler verlangen
pub struct Taste<'a> {
    pub q: &'a Quality,
    pub l: &'a Look,
    pub hdr: Option<HdrSpace>,
    /// Nummer des Bildes
    pub n: u64,
}

pub struct Post {
    down: Pipe,
    up: Pipe,
    last: Pipe,
    display: Pipe,
    motion: Motion,
    /// Kontrollansichten für die Bewegung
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

    /// Platz für das, was gerade eingeschaltet ist
    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, w: &super::Wish, live: bool) -> Result<()> {
        self.motion.fit(gpu, w.out, w.look.motion_blur > 0.0, live)?;
        self.develop.fit(gpu, v, w.out, w.look.depth_of_field && w.quality.effects > Level::Off, live)
    }
    /// `luts`: geladene Farbtabellen. Rückgabe: Adresse von [`LookGpu`] für [`Self::display`], falls es danach noch
    /// etwas zu tun gibt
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
        let glow = self.bloom(cmd, x, src, &mut plate, w.n);
        let dev = self.develop.finish(cmd, &plate);
        cmd.sampled(&[glow, src]).storage(&[&t.ldr]);
        let size = [ow as f32, oh as f32];
        let (amount, near) = (w.q.sharpen * w.l.sharpness, late.bloom_up[2].tex);
        let q = PostPush { aux: glow.tex, amount, size, look, near, dev, ..self.push(x, src, Some(&t.ldr)) };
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
    fn bloom<'a>(&self, cmd: &mut Cmd, x: &Ctx<'a>, src: &'a Image, plate: &mut Plate, n: u64) -> &'a Image {
        let t = &x.t.late;
        let mut from = src;
        for (i, b) in t.bloom.iter().enumerate() {
            cmd.sampled(&[from]).storage(&[b]);
            let q = PostPush { mode: (i == 0) as u32, ..self.push(x, from, Some(b)) };
            cmd.dispatch_px(x.pl.get(self.down), &q, b.w(), b.h());
            from = b;
        }
        cmd.sampled(&[from]);
        self.develop.expose(cmd, x, plate, t, n);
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
            ..Zeroable::zeroed()
        }
    }
}
