//! Schneeflocken, Gischt, leuchtende Bänder und Teilchen über dem fertigen Bild.
use super::{Ctx, effects::Effects, pipes::veil, volumes::Volumes, water::Water, weather::Weather};
use crate::{AIR_WEATHER, RibbonVert};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Pipe, Pipelines};

const FLAKES: u32 = 14000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PartPush {
    f: u64,
    p: u64,
    depth: u32,
    count: u32,
}

pub struct Particles {
    flakes: Pipe,
    ribbons: Pipe,
}
impl Particles {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "particles.slang";
        Self {
            flakes: pl.add(veil("flakes", file, ["flakes_vs", "fs"])),
            ribbons: pl.add(veil("ribbons", file, ["ribbons_vs", "ribbons_fs"])),
        }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, water: &Water, weather: &Weather, smoke: (&Volumes, &Effects)) {
        let (v, pl) = (x.v, x.pl);
        cmd.scope("particles", |cmd| {
            let bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            let depth = x.t.depth[x.cur].tex;
            let bp = PartPush { f: x.f, p: cmd.data(&bands), depth, count: 0 };
            let onto = [&x.t.hdr[x.cur], &x.t.mask].map(|img| Attach { img, clear: None });
            cmd.render(&onto, None, |c| {
                if v.env.snowfall > 0.0 && v.air.gpu.on & AIR_WEATHER == 0 {
                    c.bind(pl.get(self.flakes), &bp);
                    c.draw((FLAKES as f32 * x.crowd) as u32 * 6, 1);
                }
                water.draw_spray(c, x);
                weather.draw_fall(c, x);
                if !v.ribbons.is_empty() {
                    c.bind(pl.get(self.ribbons), &bp);
                    c.draw(v.ribbons.len() as u32, 1);
                }
                smoke.0.draw(c, x);
                smoke.1.draw(c, x);
            });
        });
    }
}
