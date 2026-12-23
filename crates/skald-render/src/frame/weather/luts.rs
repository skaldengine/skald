//! Tabellen der Atmosphäre: Durchlässigkeit, Mehrfachstreuung, Himmel ringsum, Luft in der Ferne.
use super::super::{Ctx, pipes::F16};
use crate::AirGpu;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// So weit reicht die Tabelle der Ferne, in km. Steht auch in air_compose.slang
const REACH: f32 = 48.0;
const FAR: u32 = 32;

pub struct Luts {
    trans: Pipe,
    multi: Pipe,
    view: Pipe,
    far: Pipe,
    ambient: Pipe,
    /// Dunst und Ozon, für die die ersten beiden Tabellen gelten
    made: Option<[f32; 2]>,
    /// Wofür der Himmel ringsum gilt, siehe [`cause`]
    seen: Option<[f32; 19]>,
    pub img: Option<Tables>,
}
pub struct Tables {
    pub trans: Image,
    pub multi: Image,
    pub view: Image,
    pub far: Image,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    dst: u32,
    size: [u32; 3],
    reach: f32,
    pad: u32,
}
/// Alles, wovon der wolkenlose Himmel abhängt. Die Höhe zählt in 40 km: So viel wie ein Hundertstel Grad beim Licht sind
/// bei ihr vier Meter
fn cause(a: &AirGpu, y: f32) -> [f32; 19] {
    let mut all = [0.0; 19];
    let lights = [a.sun_dir, a.sun_light, a.moon_dir, a.moon_light, a.key_light];
    for (to, v) in
        all.iter_mut().zip(lights.into_iter().flatten().chain([a.haze, a.ozone, (a.altitude + y) / 40_000.0, a.glow]))
    {
        *to = v;
    }
    all
}
fn moved(old: &[f32; 19], now: &[f32; 19]) -> bool {
    old.iter().zip(now).any(|(a, b)| (a - b).abs() > 1e-4)
}

impl Luts {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut pipe = |e| pl.compute("air_tables.slang", e);
        Self {
            trans: pipe("air_trans"),
            multi: pipe("air_multi"),
            view: pipe("air_view"),
            far: pipe("air_far"),
            ambient: pl.compute("air_ambient.slang", "air_ambient"),
            made: None,
            seen: None,
            img: None,
        }
    }
    pub fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
        if self.img.is_none() {
            let mk = |n, w, h| gpu.image(&ImageDesc::d2(n, F16, w, h).storage());
            self.img = Some(Tables {
                trans: mk("air trans", 256, 64)?,
                multi: mk("air multi", 32, 32)?,
                view: mk("air view", 256, 128)?,
                far: gpu.image(&ImageDesc::d3("air far", vk::Format::R16G16B16A16_SFLOAT, FAR, FAR, FAR).storage())?,
            });
        }
        Ok(())
    }
    fn run(cmd: &Cmd, x: &Ctx, p: Pipe, i: &Image, size: [u32; 3]) {
        cmd.storage(&[i]);
        let q = Push { f: x.f, dst: i.rw[0], size, reach: REACH, pad: 0 };
        cmd.dispatch_px(x.pl.get(p), &q, size[0], size[1]);
        cmd.sampled(&[i]);
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let Some(t) = &self.img else { return };
        let now = [x.v.air.gpu.haze, x.v.air.gpu.ozone];
        if self.made != Some(now) {
            Self::run(cmd, x, self.trans, &t.trans, [256, 64, 1]);
            Self::run(cmd, x, self.multi, &t.multi, [32, 32, 1]);
            self.made = Some(now);
        }
        // Steht die Zeit, bleibt auch der Himmel, wie er ist
        let now = cause(&x.v.air.gpu, x.v.cam.pos.y);
        if self.seen.is_none_or(|old| moved(&old, &now)) {
            Self::run(cmd, x, self.view, &t.view, [256, 128, 1]);
            self.seen = Some(now);
        }
    }
    pub fn far(&self, cmd: &Cmd, x: &Ctx) {
        if let Some(t) = &self.img {
            Self::run(cmd, x, self.far, &t.far, [FAR; 3]);
        }
    }
    /// Schreibt in die Rahmendaten, deshalb danach eine Sperre
    pub fn ambient(&self, cmd: &Cmd, x: &Ctx) {
        cmd.dispatch(x.pl.get(self.ambient), &[x.f], [1; 3]);
        cmd.barrier();
    }
}
