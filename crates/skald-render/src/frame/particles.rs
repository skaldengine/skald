//! Schneeflocken, Gischt, leuchtende Bänder und Partikel über dem fertigen Bild.
use super::{
    Ctx,
    fog::Fog,
    glass::Glass,
    pipes::{F16, overlay},
    water::Water,
    weather::Weather,
};
use crate::{AIR_WEATHER, Particle, RibbonVert};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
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
    parts: Pipe,
    ribbons: Pipe,
}
impl Particles {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "particles.slang";
        Self {
            flakes: pl.add(overlay("flakes", file, ["flakes_vs", "fs"], F16)),
            parts: pl.add(overlay("particles", file, ["particles_vs", "fs"], F16)),
            ribbons: pl.add(overlay("ribbons", file, ["ribbons_vs", "ribbons_fs"], F16)),
        }
    }
    /// Was hinter Glas fliegt, bevor das Glas sein Bild dahinter nimmt. Ohne Glas im Bild geschieht nichts
    pub fn behind(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, glass: &Glass) {
        let any = x.v.env.snowfall > 0.0 || !x.v.ribbons.is_empty() || !x.v.particles.is_empty();
        if let Some(im) = glass.seen(x).filter(|_| any) {
            self.draw(cmd, x, fog, [im.near.tex, 1], |_| {});
        }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, water: &Water, fog: &Fog, glass: &Glass, weather: &Weather) {
        let side = glass.seen(x).map_or([0, 0], |im| [im.near.tex, 2]);
        self.draw(cmd, x, fog, side, |c| {
            water.draw_spray(c, x);
            weather.draw_fall(c, x);
        });
    }
    fn draw(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, [near, side]: [u32; 2], spray: impl FnOnce(&Cmd)) {
        let (v, pl) = (x.v, x.pl);
        cmd.scope("particles", |cmd| {
            let mut parts: Vec<Particle> =
                if v.particles.is_empty() { vec![Particle::zeroed()] } else { v.particles.clone() };
            // Fernes zuerst, damit sich Schwaden richtig überdecken
            let far = |p: &Particle| Vec3::from(p.pos).distance_squared(v.cam.pos);
            parts.sort_by_cached_key(|p| std::cmp::Reverse(far(p).to_bits()));
            let bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            let depth = x.t.depth[x.cur].tex;
            let bp = PartPush { f: x.f, p: cmd.data(&bands), depth, near, side, fog: fog.light(x).tex };
            let pp = PartPush { p: cmd.data(&parts), ..bp };
            cmd.sampled(&[fog.light(x)]);
            cmd.render(&[Attach { img: &x.t.hdr[x.cur], clear: None }], None, |c| {
                if v.env.snowfall > 0.0 && v.air.gpu.on & AIR_WEATHER == 0 {
                    c.bind(pl.get(self.flakes), &pp);
                    c.draw((FLAKES as f32 * x.crowd) as u32 * 6, 1);
                }
                spray(c);
                if !v.ribbons.is_empty() {
                    c.bind(pl.get(self.ribbons), &bp);
                    c.draw(v.ribbons.len() as u32, 1);
                }
                if !v.particles.is_empty() {
                    c.bind(pl.get(self.parts), &pp);
                    c.draw(v.particles.len() as u32 * 6, 1);
                }
            });
        });
    }
}
