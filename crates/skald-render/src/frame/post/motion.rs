//! Bewegungsunschärfe: Kacheln mit der schnellsten Bewegung, dann Proben entlang des Wegs. Der Platz dafür entsteht
//! erst, wenn sie jemand einschaltet.
use super::PostPush;
use crate::{
    Level,
    frame::{Ctx, later::Later, pipes::F16},
};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};
use std::sync::Arc;

/// Verwischtes Bild, Bewegung je Kachel und die der Nachbarschaft
struct Room {
    out: [u32; 2],
    blurred: Image,
    tiles: [Image; 2],
    /// Kante einer Kachel in Bildpunkten, zugleich der weiteste Weg
    edge: u32,
}
pub struct Motion {
    tiles: Pipe,
    spread: Pipe,
    blur: Pipe,
    room: Option<Room>,
    coming: Later<Room>,
}
impl Motion {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "post.slang";
        Self {
            tiles: pl.compute(file, "tiles"),
            spread: pl.compute(file, "spread"),
            blur: pl.compute(file, "blur"),
            room: None,
            coming: Later::default(),
        }
    }
    /// Platz anlegen oder abgeben. `live`: Er darf ein paar Bilder später kommen
    pub fn fit(&mut self, gpu: &Arc<Gpu>, out: [u32; 2], on: bool, live: bool) -> Result<()> {
        if let Some(r) = self.room.take_if(|r| !on || r.out != out) {
            r.free(gpu);
        }
        if on && self.room.is_none() {
            let g = gpu.clone();
            self.coming.want(move || Room::new(&g, out));
        }
        if let Some(r) = self.coming.take(live)? {
            if on && r.out == out && self.room.is_none() { self.room = Some(r) } else { r.free(gpu) }
        }
        Ok(())
    }
    /// Rückgabe: das verwischte Bild, oder `src`, wenn es nichts zu tun gibt
    pub fn record<'a>(&'a self, cmd: &Cmd, x: &Ctx<'a>, src: &'a Image, base: &PostPush, level: Level) -> &'a Image {
        let Some(r) = &self.room else { return src };
        let [ow, oh] = r.out;
        let [a, b] = &r.tiles;
        let size = [a.w() as f32, a.h() as f32];
        let base = PostPush { aux: x.t.motion.tex, tiles: size, tile: r.edge as f32, ..*base };
        cmd.sampled(&[&x.t.motion, &x.t.depth[x.cur]]).storage(&[a]);
        let q = PostPush { dst: a.rw[0], size, mode: r.edge, ..base };
        cmd.dispatch_px(x.pl.get(self.tiles), &q, a.w(), a.h());
        cmd.sampled(&[a]).storage(&[b]);
        cmd.dispatch_px(x.pl.get(self.spread), &PostPush { src: a.tex, dst: b.rw[0], size, ..base }, a.w(), a.h());
        cmd.sampled(&[b, src]).storage(&[&r.blurred]);
        let samples = level.of([8, 8, 12, 16, 28]);
        let size = [ow as f32, oh as f32];
        let q = PostPush { src: src.tex, dst: r.blurred.rw[0], near: b.tex, size, mode: samples, ..base };
        cmd.dispatch_px(x.pl.get(self.blur), &q, ow, oh);
        &r.blurred
    }
}
impl Room {
    fn new(g: &Gpu, out: [u32; 2]) -> Result<Self> {
        let edge = (out[1] / 45).max(8);
        let tile = |n| {
            let d = ImageDesc::d2(n, vk::Format::R16G16_SFLOAT, out[0].div_ceil(edge), out[1].div_ceil(edge));
            g.image(&d.storage())
        };
        let blurred = g.image(&ImageDesc::d2("motion blur", F16, out[0], out[1]).storage())?;
        Ok(Self { out, blurred, tiles: [tile("motion tiles")?, tile("motion spread")?], edge })
    }
    fn free(self, g: &Gpu) {
        self.tiles.into_iter().chain([self.blurred]).for_each(|i| g.destroy_image(i));
    }
}
