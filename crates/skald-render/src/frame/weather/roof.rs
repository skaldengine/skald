//! Schutz vor Regen und Schnee: zwei Karten der höchsten Fläche über jedem Ort, die mit der Kamera wandern.
use super::super::{Ctx, instances::Scene};
use crate::{I_WIND, res::Resources};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// Kante der nahen und der fernen Karte in Metern und in Zellen
pub const SIZE: [f32; 2] = [64.0, 512.0];
const CELLS: [u32; 2] = [512, 256];
/// So viele bewegte Dinge nimmt die nahe Karte in jedem Bild genau mit
const MOVING: usize = 12;

pub struct Roof {
    pipe: Pipe,
    pub img: Option<[Image; 2]>,
    /// Mitte und Regenrichtung, für die die Karten gelten
    at: Option<(Vec2, Vec3)>,
    /// Mindestens einmal gemessen. Vorher darf kein Shader hineinsehen
    pub filled: bool,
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
    corner: [i32; 2],
    part: [u32; 2],
}
impl Roof {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("roof_trace.slang", "roof_trace"), img: None, at: None, filled: false }
    }
    pub fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
        if self.img.is_none() {
            let mk = |n, k: usize| gpu.image(&ImageDesc::d2(n, vk::Format::R32_SFLOAT, CELLS[k], CELLS[k]).storage());
            self.img = Some([mk("shelter near", 0)?, mk("shelter far", 1)?]);
        }
        Ok(())
    }
    /// Eine Weile wird nicht gemessen: Danach gilt nichts mehr
    pub fn rest(&mut self) {
        self.at = None;
    }
    /// Die Welt ist umgezogen: Kacheln liegen jetzt woanders, also neu
    pub fn shift(&mut self, _by: Vec2) {
        self.at = None;
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx, res: &Resources, s: &Scene) {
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
                corner: [0; 2],
                part: [0; 2],
            };
            cmd.dispatch_px(x.pl.get(self.pipe), &q, CELLS[k], CELLS[k]);
            // Ein fahrendes Dach nimmt seinen Schutz mit, und dahinter regnet es sofort wieder
            for (corner, part) in moving(res, s, now, dir).filter(|_| k == 0 && old.is_some()).take(MOVING) {
                cmd.dispatch_px(x.pl.get(self.pipe), &Push { corner, part, ..q }, part[0], part[1]);
            }
            cmd.sampled(&[i]);
        }
        (self.at, self.filled) = (Some((now, dir)), true);
    }
}
/// Ausschnitte der nahen Karte unter allem, was sich seit dem letzten Bild bewegt hat: erste Zelle und Größe
fn moving<'a>(
    res: &'a Resources,
    s: &'a Scene,
    mid: Vec2,
    rain: Vec3,
) -> impl Iterator<Item = ([i32; 2], [u32; 2])> + 'a {
    let (slope, cell) = (Vec2::new(rain.x, rain.z) / rain.y, SIZE[0] / CELLS[0] as f32);
    s.things.iter().enumerate().filter(|(_, i)| i.xform != i.prev).filter_map(move |(k, i)| {
        if i.skinned.is_some() || !i.rt || i.flags & I_WIND != 0 {
            return None;
        }
        let ball = res.meshes[i.mesh as usize].gpu.sphere;
        let r = ball[3] * s.table[k].scale;
        let on = |m: glam::Mat4| {
            let p = m.transform_point3(Vec3::new(ball[0], ball[1], ball[2]));
            Vec2::new(p.x, p.z) - slope * p.y
        };
        let (a, b) = (on(i.xform), on(i.prev));
        let wide = r * (1.0 + slope.length_squared()).sqrt() + 0.3;
        // Kleinkram hält keinen Regen ab, und Riesen wären zu teuer
        if !(0.4..9.0).contains(&r) || a.distance(b) > 8.0 || (a - mid).abs().max_element() > SIZE[0] * 0.5 {
            return None;
        }
        let (lo, hi) = (((a.min(b) - wide) / cell).floor(), ((a.max(b) + wide) / cell).ceil());
        Some((lo.as_ivec2().into(), (hi - lo).as_uvec2().min(glam::UVec2::splat(CELLS[0])).into()))
    })
}
