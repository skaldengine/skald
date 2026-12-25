//! Schatten der Haare: ein kleines Bild von der Sonne aus, in dem sich zählt, wie viele davor liegen.
use super::{
    Job,
    gpu::{ARGS, HairPush},
};
use crate::{
    Level,
    frame::{
        Ctx, RayImages,
        pipes::{F16, meshed},
    },
};
use anyhow::Result;
use skald_gpu::{Attach, Cmd, Gpu, Image, ImageDesc, Pipe, PipeDesc, Pipelines};

/// Kante des Bildes, vier Kacheln darin. Gegenstück: `MAP` in shaders/hair_draw.slang und hair_shade.slang
const MAP: u32 = 1024;
/// So viele Flächen werfen Schatten, die nächsten zuerst
pub const TILES: usize = 4;

/// Haare im Schattenbild je Fläche. Sie sind dafür entsprechend dicker
pub fn strands(q: Level) -> u32 {
    q.of([0, 0, 5_000, 10_000, 20_000])
}

pub struct Shade {
    draw: Pipe,
    apply: Pipe,
    map: Option<Image>,
}
impl Shade {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            draw: pl.later(meshed("hair shadow", "hair_draw.slang", ["ms_sun", "fs_sun"], F16, true)),
            apply: pl.later(PipeDesc::compute("hair_shade.slang", "hair_shade")),
            map: None,
        }
    }
    pub fn pipes(&self) -> [Pipe; 2] {
        [self.draw, self.apply]
    }
    /// Platz für das Bild, sobald etwas einen Schatten wirft
    pub fn fit(&mut self, gpu: &Gpu, need: bool) -> Result<()> {
        if need && self.map.is_none() {
            self.map = Some(gpu.image(&ImageDesc::d2("hair shadow", F16, MAP, MAP).color())?);
        }
        Ok(())
    }
    pub fn clear(&mut self) {
        self.map = None;
    }
    pub fn tex(&self) -> u32 {
        self.map.as_ref().map_or(0, |m| m.tex)
    }
    /// Von der Sonne aus zeichnen
    pub fn draw(&self, cmd: &Cmd, x: &Ctx, job: &Job, push: &HairPush) {
        let (Some(map), Some(args)) = (self.map.as_ref().filter(|_| job.suns > 0), &job.args) else { return };
        cmd.render(&[Attach { img: map, clear: Some([0.0; 4]) }], None, |c| {
            for n in job.fields..job.fields + job.suns {
                c.bind(x.pl.get(self.draw), &HairPush { n, ..*push });
                c.mesh_tasks_indirect(args, n as u64 * ARGS + 4);
            }
        });
    }
    /// Nach dem Entrauschen: Was die Haare schlucken, fehlt im Licht der Sonne
    pub fn apply(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages, job: &Job, push: &HairPush) {
        let Some(map) = self.map.as_ref().filter(|_| job.suns > 0) else { return };
        let t = x.t;
        cmd.scope("hair shadow", |cmd| {
            cmd.sampled(&[map, &t.depth[x.cur], &g.material]).storage(&[&g.work[1][2]]);
            let push = HairPush { first: job.fields, count: job.suns, ..*push };
            cmd.dispatch_px(x.pl.get(self.apply), &push, t.res[0], t.res[1]);
        });
    }
}
