//! Schneeflocken, Gischt, leuchtende Bänder und Teilchen über dem fertigen Bild.
use super::{
    Ctx, compute::Compute, effects::Effects, fog::Fog, glass::Glass, pipes::veil, volumes::Volumes, water::Water,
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
    /// Siehe `Glass::side`
    pane: u32,
    /// Licht je Zelle des Nebels: So steht auch Rauch im Schatten
    fog: u32,
    pad: u32,
}

/// Was die Teilchen von anderen Durchgängen brauchen
type Air<'a> = (&'a Water, &'a Fog, &'a Glass, &'a Weather);
/// Rauch, Teilchen und was Rechenschritte des Spiels bewegen
type Smoke<'a> = (&'a Volumes, &'a Effects, &'a Compute);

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
    pub fn behind(&self, cmd: &mut Cmd, x: &Ctx, air: Air, smoke: Smoke) {
        let falls = x.v.env.snowfall > 0.0 || x.v.air.gpu.on & AIR_WEATHER != 0 || air.0.is_wet();
        let any = falls || !x.v.ribbons.is_empty() || smoke.0.any() || smoke.1.any() || smoke.2.has_specks(x);
        let pane = air.2.side(x, true);
        if any && pane != 0 {
            self.sorted(cmd, x, air, smoke, pane);
        }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, air: Air, smoke: Smoke) {
        self.sorted(cmd, x, air, smoke, air.2.side(x, false));
    }
    fn sorted(&self, cmd: &mut Cmd, x: &Ctx, air: Air, smoke: Smoke, pane: u32) {
        let (water, fog, _, weather) = air;
        smoke.1.flow.view(cmd, x, pane);
        let spray = |c: &Cmd| {
            water.draw_spray(c, x, pane);
            weather.draw_fall(c, x, pane);
        };
        self.draw(cmd, x, fog, pane, spray, |c| {
            smoke.0.draw(c, x, pane);
            smoke.1.draw(c, x, pane);
            smoke.2.draw(c, x, pane);
        });
    }
    fn draw(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, pane: u32, spray: impl FnOnce(&Cmd), smoke: impl FnOnce(&Cmd)) {
        let (v, pl) = (x.v, x.pl);
        cmd.scope("particles", |cmd| {
            let mut bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            if !v.bands.is_empty() {
                bands.iter_mut().filter(|b| b.own > 0).for_each(|b| b.own += x.looks[1] - 1);
            }
            let depth = x.t.depth[x.cur].tex;
            let bp = PartPush { f: x.f, p: cmd.data(&bands), depth, pane, fog: fog.light(x.cur).tex, pad: 0 };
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
