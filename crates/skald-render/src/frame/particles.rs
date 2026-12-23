//! Schneeflocken, Gischt, leuchtende Bänder und Teilchen über dem fertigen Bild.
use super::{
    Ctx, effects::Effects, fog::Fog, glass::Glass, pipes::veil, volumes::Volumes, water::Water, weather::Weather,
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
    /// Vorderste Fläche von Glas und Schleiern, und ob gezeichnet wird, was dahinter (1) oder davor (2) liegt
    near: u32,
    side: u32,
    /// Licht je Zelle des Nebels: So steht auch Rauch im Schatten
    fog: u32,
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
    /// Was hinter Glas fliegt, bevor das Glas sein Bild dahinter nimmt. Ohne Glas im Bild geschieht nichts
    pub fn behind(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, glass: &Glass, effects: &Effects) {
        let any = x.v.env.snowfall > 0.0 || !x.v.ribbons.is_empty() || effects.any();
        if let Some(im) = glass.seen(x).filter(|_| any) {
            let side = [im.near.tex, 1];
            self.draw(cmd, x, fog, side, |_| {}, |c| effects.draw(c, x, side));
        }
    }
    pub fn record(
        &self,
        cmd: &mut Cmd,
        x: &Ctx,
        (water, fog, glass, weather): (&Water, &Fog, &Glass, &Weather),
        smoke: (&Volumes, &Effects),
    ) {
        let side = glass.seen(x).map_or([0, 0], |im| [im.near.tex, 2]);
        let spray = |c: &Cmd| {
            water.draw_spray(c, x);
            weather.draw_fall(c, x);
        };
        self.draw(cmd, x, fog, side, spray, |c| {
            smoke.0.draw(c, x);
            smoke.1.draw(c, x, side);
        });
    }
    fn draw(
        &self,
        cmd: &mut Cmd,
        x: &Ctx,
        fog: &Fog,
        [near, side]: [u32; 2],
        spray: impl FnOnce(&Cmd),
        smoke: impl FnOnce(&Cmd),
    ) {
        let (v, pl) = (x.v, x.pl);
        cmd.scope("particles", |cmd| {
            let bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            let depth = x.t.depth[x.cur].tex;
            let bp = PartPush { f: x.f, p: cmd.data(&bands), depth, near, side, fog: fog.light(x.cur).tex };
            cmd.sampled(&[fog.light(x.cur)]);
            let onto = [&x.t.hdr[x.cur], &x.t.mask].map(|img| Attach { img, clear: None });
            cmd.render(&onto, None, |c| {
                if v.env.snowfall > 0.0 && v.air.gpu.on & AIR_WEATHER == 0 {
                    c.bind(pl.get(self.flakes), &bp);
                    c.draw((FLAKES as f32 * x.crowd) as u32 * 6, 1);
                }
                spray(c);
                if !v.ribbons.is_empty() {
                    c.bind(pl.get(self.ribbons), &bp);
                    c.draw(v.ribbons.len() as u32, 1);
                }
                smoke(c);
            });
        });
    }
}
