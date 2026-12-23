//! Schutz vor Regen und Schnee: zwei Karten der höchsten Fläche über jedem Ort, die mit der Kamera wandern.
use super::super::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// Kante der nahen und der fernen Karte in Metern und in Zellen
pub const SIZE: [f32; 2] = [64.0, 512.0];
const CELLS: [u32; 2] = [512, 256];

pub struct Roof {
    pipe: Pipe,
    pub img: Option<[Image; 2]>,
    /// Mitte und Regenrichtung, für die die Karten gelten
    at: Option<(Vec2, Vec3)>,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    dst: u32,
    n: u32,
    size: f32,
    all: u32,
    old: [f32; 2],
    now: [f32; 2],
}
impl Roof {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("roof_trace.slang", "roof_trace"), img: None, at: None }
    }
    pub fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
        if self.img.is_none() {
            let mk = |n, k: usize| gpu.image(&ImageDesc::d2(n, vk::Format::R32_SFLOAT, CELLS[k], CELLS[k]).storage());
            self.img = Some([mk("shelter near", 0)?, mk("shelter far", 1)?]);
        }
        Ok(())
    }
    /// Die Welt ist umgezogen: Kacheln liegen jetzt woanders, also neu
    pub fn shift(&mut self, _by: Vec2) {
        self.at = None;
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let Some(img) = &self.img else { return };
        let dir = Vec3::from(x.v.air.gpu.rain_dir);
        let cam = x.v.cam.pos;
        let now = Vec2::new(cam.x, cam.z) - Vec2::new(dir.x, dir.z) / dir.y * cam.y;
        // Dreht der Wind langsam, reicht der Reihum-Durchlauf. Ein Schnitt macht alles neu
        let old = self.at.filter(|o| !x.v.cut && o.1.distance(dir) < 0.05);
        let from = old.map_or(now, |o| o.0);
        for (k, i) in img.iter().enumerate() {
            cmd.storage(&[i]);
            let q = Push {
                f: x.f,
                dst: i.rw[0],
                n: CELLS[k],
                size: SIZE[k],
                all: old.is_none() as u32,
                old: from.into(),
                now: now.into(),
            };
            cmd.dispatch_px(x.pl.get(self.pipe), &q, CELLS[k], CELLS[k]);
            cmd.sampled(&[i]);
        }
        self.at = Some((now, dir));
    }
}
