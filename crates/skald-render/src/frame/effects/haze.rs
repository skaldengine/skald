//! Heiße Luft und Druckwellen verschieben das fertige Bild, siehe shaders/effect_haze.slang. Läuft nur, solange es
//! solche Teilchen gibt. Jede Kamera hat ihre eigenen Bilder dafür.
use super::{DRAW, Effects, Push};
use crate::{
    LOOK_HAZE,
    frame::{
        Ctx,
        glass::Glass,
        pipes::{F16, overlay},
    },
};
use anyhow::Result;
use skald_gpu::{Attach, Cmd, Image, ImageDesc, Pipe, Pipelines};

pub struct Haze {
    draw: Pipe,
    bend: Pipe,
    /// Farbe davor in Renderauflösung, Verschiebung in halber
    img: Option<[Image; 2]>,
}
impl Haze {
    pub fn new(pl: &mut Pipelines) -> Self {
        let f = "effects.slang";
        let draw = pl.add(overlay("haze", f, ["haze_vs", "haze_fs"], F16));
        Self { draw, bend: pl.compute(f, "haze_bend"), img: None }
    }
    fn images(&mut self, cmd: &Cmd, [w, h]: [u32; 2]) -> Result<&[Image; 2]> {
        if self.img.as_ref().is_none_or(|i| [i[0].w(), i[0].h()] != [w, h]) {
            let new = [
                cmd.gpu.image(&ImageDesc::d2("before haze", F16, w, h).storage())?,
                cmd.gpu.image(&ImageDesc::d2("haze", F16, w.div_ceil(2), h.div_ceil(2)).color())?,
            ];
            self.img.replace(new).into_iter().flatten().for_each(|i| cmd.gpu.destroy_image(i));
        }
        Ok(self.img.as_ref().unwrap())
    }
    /// `behind`: nur was hinter Glas flimmert. Das gehört vor das Glas, sonst wackelte auch, was die Scheibe spiegelt
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, all: &Effects, glass: &Glass, behind: bool) -> Result<()> {
        let pane = glass.side(x, behind);
        if behind && pane == 0 || !x.v.effects.kinds.iter().any(|k| k.look >= LOOK_HAZE) {
            return Ok(());
        }
        let Some(push) = all.look(cmd, x) else { return Ok(()) };
        let push = Push { pane, ..push };
        let count = &all.pool().count;
        let (draw, bend) = (x.pl.get(self.draw), x.pl.get(self.bend));
        let [before, way] = self.images(cmd, x.t.res)?;
        cmd.scope("haze", |cmd| {
            cmd.render(&[Attach { img: way, clear: Some([0.0; 4]) }], None, |c| {
                c.bind(draw, &push);
                c.draw_indirect(count, DRAW);
            });
            let hdr = &x.t.hdr[x.cur];
            cmd.blit(hdr, before);
            cmd.sampled(&[before, way]).storage(&[hdr]);
            let p = Push { sheet_a: before.tex, sheet_b: way.tex, flow: hdr.rw[0], ..push };
            cmd.dispatch_px(bend, &p, x.t.res[0], x.t.res[1]);
        });
        Ok(())
    }
}
