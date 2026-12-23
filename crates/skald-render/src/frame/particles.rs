//! Schneeflocken, Gischt, leuchtende Bänder und Teilchen über dem fertigen Bild.
use super::{
    Ctx,
    effects::Effects,
    pipes::{F16, overlay},
    water::Water,
    weather::Weather,
};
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
            flakes: pl.add(overlay("flakes", file, ["flakes_vs", "fs"], F16)),
            ribbons: pl.add(overlay("ribbons", file, ["ribbons_vs", "ribbons_fs"], F16)),
        }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, water: &Water, weather: &Weather, effects: &Effects) {
        let (v, pl) = (x.v, x.pl);
        cmd.scope("particles", |cmd| {
            let bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            let depth = x.t.depth[x.cur].tex;
            let bp = PartPush { f: x.f, p: cmd.data(&bands), depth, count: 0 };
            cmd.render(&[Attach { img: &x.t.hdr[x.cur], clear: None }], None, |c| {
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
                effects.draw(c, x);
            });
        });
    }
}
