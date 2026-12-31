use super::With;
use crate::frame::{Common, Ctx, RayPasses, figures, instances::Scene, lighting::How, things};
use anyhow::{Context, Result};
use skald_gpu::Cmd;

impl RayPasses {
    pub(super) fn draw(&mut self, cmd: &mut Cmd, x: &Ctx, p: &mut Common, w: &mut With) -> Result<()> {
        let g = x.t.rays.as_ref().context("there are no images for rays")?;
        let roofs = p.weather.needs_roof(x.v, things(x.v));
        let first = roofs || x.v.env.contact.is_some();
        if first {
            self.build(cmd, x, w);
            if roofs {
                p.weather.shelter(cmd, x, w.res, &Scene { things: things(x.v), table: &w.lists.table });
            }
            cmd.scope("contact", |cmd| self.contact.record(cmd, x));
        }
        cmd.aside(|cmd| {
            if !first {
                self.build(cmd, x, w);
            }
            p.lamps.record(cmd, x.pl, w.n);
            self.indirect.record(cmd, x, w.n);
        })?;
        figures::settle(w.res, w.skins, w.more);
        self.geometry.record(cmd, x, w.task, w.now);
        cmd.join()?;
        self.hair.record(cmd, w.gpu, x, g)?;
        let was = p.cards.behind(x);
        let (visible, lamps) = (self.geometry.clusters().addr, p.lamps.now.count);
        let fog = p.fog.last(cmd);
        self.lighting.record(cmd, x, How { q: w.quality, g, visible, lamps, glass: &p.glass, was, fog });
        if !self.reference.record(cmd, x, g) {
            self.denoise.record(cmd, x, g, w.quality.denoise, was);
        }
        let mirrored = self.far_mirror.record(cmd, x, g, visible, &p.glass);
        self.hair.shade(cmd, x, g);
        self.skin.record(cmd, x, g);
        p.glass.tint(cmd, x, g);
        p.fog.record(cmd, x, &p.sky);
        p.weather.view(cmd, x);
        self.composite.record(cmd, x, g, (&p.fog, &p.sky), mirrored);
        Ok(())
    }
    fn build(&mut self, cmd: &mut Cmd, x: &Ctx, w: &With) {
        cmd.scope("world (rt)", |cmd| {
            self.bend.record(cmd, x, w.now);
            self.world.record(cmd, w.res, w.skins, &w.lists.rays, w.n, !w.live);
        });
    }
}
