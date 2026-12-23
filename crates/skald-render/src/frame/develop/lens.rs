//! Tiefenschärfe in halber Auflösung, hinten und vorn getrennt. Siehe shaders/dof_gather.slang
use super::{FILE, Push, size};
use crate::{
    View,
    frame::{Ctx, later::Later, pipes::F16},
};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};
use std::sync::Arc;

/// Kante einer Kachel in halber Auflösung, wie `TILE` in shaders/dof_types.slang
const TILE: u32 = 8;
const LEVELS: u32 = 4;

pub struct Lens {
    half: Pipe,
    coarse: Pipe,
    tiles: Pipe,
    spread: Pipe,
    gather: Pipe,
    smooth: Pipe,
    merge: Pipe,
    room: Option<Room>,
    coming: Later<Room>,
    on: bool,
}
/// Halbes Bild mit Unschärfekreis und Stufen, Kacheln, je zwei Bilder für hinten und vorn
struct Room {
    out: [u32; 2],
    half: Image,
    tiles: [Image; 2],
    back: [Image; 2],
    front: [Image; 2],
}
/// Ist in diesem Bild etwas unscharf?
pub fn wanted(v: &View) -> bool {
    let c = &v.cam;
    c.lens.blur(c.aperture, c.fov, c.focus)[0] > 0.0002
}
impl Lens {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut p = |n| pl.compute(FILE, n);
        Self {
            half: p("dof_half"),
            coarse: p("dof_coarse"),
            tiles: p("dof_tiles"),
            spread: p("dof_spread"),
            gather: p("dof_gather"),
            smooth: p("dof_smooth"),
            merge: p("dof_merge"),
            room: None,
            coming: Later::default(),
            on: false,
        }
    }
    /// Der Platz entsteht mit dem ersten unscharfen Bild und bleibt dann. Bis er da ist, bleibt alles scharf
    pub fn fit(&mut self, gpu: &Arc<Gpu>, out: [u32; 2], on: bool, live: bool) -> Result<()> {
        self.on = on;
        if let Some(r) = self.room.take_if(|r| r.out != out) {
            r.free(gpu);
        }
        if on && self.room.is_none() {
            let g = gpu.clone();
            self.coming.want(move || Room::new(&g, out));
        }
        if let Some(r) = self.coming.take(live)? {
            if r.out == out && self.room.is_none() { self.room = Some(r) } else { r.free(gpu) }
        }
        Ok(())
    }
    /// `to`: Platz in voller Auflösung
    pub fn record<'a>(&self, cmd: &mut Cmd, x: &Ctx, base: &Push, src: &'a Image, to: &'a Image) -> &'a Image {
        let Some(r) = self.room.as_ref().filter(|_| self.on) else { return src };
        cmd.scope("lens", |cmd| self.steps(cmd, x, base, r, src, to));
        to
    }
    fn steps(&self, cmd: &Cmd, x: &Ctx, base: &Push, r: &Room, src: &Image, to: &Image) {
        let run = |p: Pipe, q: Push, d: &Image| {
            cmd.dispatch_px(x.pl.get(p), &Push { size: size(d), ..q }, d.w(), d.h());
        };
        let h = &r.half;
        cmd.sampled(&[src]).storage(&[h]);
        run(self.half, Push { src: src.tex, dst: h.rw[0], src_size: size(src), ..*base }, h);
        for m in 1..LEVELS {
            cmd.barrier();
            let [w, hh] = super::mip(h, m);
            let q = Push { src: h.rw[m as usize - 1], dst: h.rw[m as usize], size: [w as f32, hh as f32], ..*base };
            let src_size = super::mip(h, m - 1).map(|v| v as f32);
            cmd.dispatch_px(x.pl.get(self.coarse), &Push { src_size, ..q }, w, hh);
        }
        cmd.barrier();
        let [a, b] = &r.tiles;
        cmd.storage(&[a, b]);
        run(self.tiles, Push { src: h.rw[0], dst: a.rw[0], src_size: size(h), ..*base }, a);
        cmd.barrier();
        // So viele Kacheln weit reicht der größte Kreis
        let c = &x.v.cam;
        let most = c.lens.blur(c.aperture, c.fov, c.focus)[1] * h.h() as f32;
        let mode = (most / TILE as f32).ceil().clamp(1.0, 6.0) as u32;
        run(self.spread, Push { src: a.rw[0], dst: b.rw[0], mode, ..*base }, b);
        cmd.sampled(&[h, b]).storage(&[&r.back[0], &r.front[0]]);
        let q = Push { src: h.tex, aux: b.tex, dst: r.back[0].rw[0], dst2: r.front[0].rw[0], ..*base };
        run(self.gather, Push { src_size: size(b), ..q }, h);
        cmd.sampled(&[&r.back[0], &r.front[0]]).storage(&[&r.back[1], &r.front[1]]);
        let q = Push { src: r.back[0].tex, aux: r.front[0].tex, dst: r.back[1].rw[0], ..*base };
        run(self.smooth, Push { dst2: r.front[1].rw[0], ..q }, h);
        cmd.sampled(&[&r.back[1], &r.front[1], src]).storage(&[to]);
        run(self.merge, Push { src: src.tex, aux: r.back[1].tex, extra: r.front[1].tex, dst: to.rw[0], ..*base }, to);
    }
}
impl Room {
    fn new(g: &Gpu, out: [u32; 2]) -> Result<Self> {
        let (w, h) = ((out[0] / 2).max(8), (out[1] / 2).max(8));
        let mk = |n, m| g.image(&ImageDesc::d2(n, F16, w, h).mips(m).storage());
        let tile = |n| {
            let f = vk::Format::R16G16_SFLOAT;
            g.image(&ImageDesc::d2(n, f, w.div_ceil(TILE), h.div_ceil(TILE)).storage())
        };
        Ok(Self {
            out,
            half: mk("lens half", LEVELS)?,
            tiles: [tile("lens tiles")?, tile("lens tiles")?],
            back: [mk("lens back", 1)?, mk("lens back", 1)?],
            front: [mk("lens front", 1)?, mk("lens front", 1)?],
        })
    }
    fn free(self, g: &Gpu) {
        let all = [self.half].into_iter().chain(self.tiles).chain(self.back).chain(self.front);
        all.for_each(|i| g.destroy_image(i));
    }
}
