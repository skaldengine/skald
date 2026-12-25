use super::With;
use crate::frame::{Common, Ctx, RayPasses, figures, instances::Scene, lighting::How, things};
use anyhow::{Context, Result};
use skald_gpu::Cmd;

impl RayPasses {
    pub(super) fn draw(&mut self, cmd: &mut Cmd, x: &Ctx, p: &mut Common, w: &mut With) -> Result<()> {
        let g = x.t.rays.as_ref().context("there are no images for rays")?;
        // Was über und unter den Dingen liegt, messen Strahlen: Will der Boden das wissen, kommt die Welt zuerst
        let roofs = p.weather.needs_roof(x.v, things(x.v));
        let first = roofs || x.v.env.contact.is_some();
        if first {
            self.build(cmd, x, w);
            if roofs {
                p.weather.shelter(cmd, x, w.res, &Scene { things: things(x.v), table: &w.lists.table });
            }
            cmd.scope("contact", |cmd| self.contact.record(cmd, x));
        }
        // Neben der Geometrie: Sie braucht sonst weder die Welt für die Strahlen noch das gemerkte Licht
        cmd.aside(|cmd| {
            if !first {
                self.build(cmd, x, w);
            }
            p.lamps.record(cmd, x.pl, w.n);
            self.indirect.record(cmd, x, w.n);
        })?;
        figures::settle(w.res, w.skins, x.v.part.is_some_and(|p| p.more));
        self.geometry.record(cmd, x, w.task, w.now);
        cmd.join()?;
        self.hair.record(cmd, w.gpu, x, g)?;
        let was = p.cards.behind(x);
        let (visible, lamps) = (self.geometry.clusters().addr, p.lamps.now.count);
        self.lighting.record(cmd, x, How { q: w.quality, g, visible, lamps, glass: &p.glass, was });
        if !self.reference.record(cmd, x, g) {
            self.denoise.record(cmd, x, g, w.quality.denoise, was);
        }
        self.hair.shade(cmd, x, g);
        self.skin.record(cmd, x, g);
        p.glass.tint(cmd, x, g);
        // Braucht das Lichtgitter und die Tiefe dieses Bildes: Er lässt aus, was hinter dem Gezeichneten liegt
        p.fog.record(cmd, x, &p.sky);
        p.weather.view(cmd, x);
        self.composite.record(cmd, x, g, &p.fog, &p.sky);
        Ok(())
    }
    fn build(&mut self, cmd: &mut Cmd, x: &Ctx, w: &With) {
        cmd.scope("world (rt)", |cmd| {
            self.bend.record(cmd, x, w.now);
            self.world.record(cmd, w.res, w.skins, &w.lists.rays, w.n, !w.live);
        });
    }
}
