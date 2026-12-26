use super::{
    SightGpu,
    casters::{Stage, stamp},
    lists::{Lists, NODES, SIGHTS},
    plan,
};
use crate::{
    AirGpu,
    frame::Ctx,
    view::{I_CLEAR, I_UNSEEN},
};
use anyhow::{Context, Result};
use glam::{Mat4, Vec2, Vec3, Vec4};
use skald_gpu::{Bind, Bound, Buffer, Cmd, Gpu, Image, ImageDesc, Steps, vk};
use skald_work::gather;

pub const RANGE: u32 = 400;
const BELOW: f32 = 150.0;
const CLIMB: f32 = 60.0;
pub const SIZE: u32 = 1024;
const HALF: [f32; 2] = [32.0, 256.0];
const STEP: [f32; 2] = [4.0, 24.0];
const REST: [u64; 2] = [12, 120];
const FADED: f32 = 0.47;
const TURNED: f32 = 0.05;
const COARSE: f32 = 1.5;
const GRAIN: usize = 512;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit {
    slope: Vec2,
    mid: Vec2,
    half: f32,
    step: f32,
    low: f32,
}
impl Fit {
    pub fn new(slope: Vec2, eye: Vec3, nr: usize) -> Self {
        let (half, step) = (HALF[nr], STEP[nr]);
        let mid = (flat(slope, eye) / step).round() * step;
        Self { slope, mid, half, step, low: (eye.y / CLIMB).round() * CLIMB - BELOW }
    }
    pub fn holds(&self, slope: Vec2, eye: Vec3) -> bool {
        let away = (flat(self.slope, eye) - self.mid).abs().max_element();
        slope.distance(self.slope) < TURNED && away <= self.step && (eye.y - self.low - BELOW).abs() <= CLIMB
    }
    pub fn meets(&self, p: Vec3, r: f32) -> bool {
        let away = (flat(self.slope, p) - self.mid).abs().max_element();
        let wide = r * (1.0 + self.slope.length_squared()).sqrt();
        away <= self.half + wide && p.y + r >= self.low && r > self.texel()
    }
    fn texel(&self) -> f32 {
        self.half * 2.0 / SIZE as f32
    }
    pub fn matrix(&self) -> Mat4 {
        let across = Vec4::new(1.0, -self.slope.x, 0.0, -self.mid.x) / self.half;
        let down = Vec4::new(0.0, -self.slope.y, 1.0, -self.mid.y) / self.half;
        let up = Vec4::new(0.0, 1.0, 0.0, -self.low) / RANGE as f32;
        Mat4::from_cols(across, down, up, Vec4::W).transpose()
    }
    pub fn sides(&self) -> [Vec4; 5] {
        let side = |n: Vec3, mid: f32| n.extend(self.half - mid) / n.length();
        let (across, down) = (Vec3::new(1.0, -self.slope.x, 0.0), Vec3::new(0.0, -self.slope.y, 1.0));
        [
            side(across, self.mid.x),
            side(-across, -self.mid.x),
            side(down, self.mid.y),
            side(-down, -self.mid.y),
            Vec3::Y.extend(-self.low),
        ]
    }
    pub fn at(&self) -> [f32; 4] {
        [self.mid.x, self.mid.y, self.low, 0.5 / self.half]
    }
}
pub fn flat(slope: Vec2, p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z) - slope * p.y
}

#[derive(Clone, Copy)]
struct Drawn {
    fit: Fit,
    turn: u64,
    all: u64,
    arrived: u64,
}
#[derive(Default)]
struct Under {
    seeds: Vec<u32>,
    all: u64,
    moves: bool,
}
#[derive(Default)]
pub struct Roofs {
    lists: Option<Lists>,
    maps: [Option<Image>; 2],
    drawn: [Option<Drawn>; 2],
    turn: u64,
    work: Vec<(usize, SightGpu, Vec<u32>)>,
}
impl Roofs {
    pub fn forget(&mut self) {
        self.drawn = [None; 2];
    }
    pub fn aim(&mut self, gpu: &Gpu, rain: Vec3, s: &Stage, live: bool) -> Result<()> {
        self.turn += 1;
        self.work.clear();
        if !live || s.fresh {
            self.forget();
        }
        let slope = Vec2::new(rain.x, rain.z) / rain.y.min(-0.2);
        for nr in 0..2 {
            let old = self.drawn[nr].filter(|d| d.fit.holds(slope, s.eye));
            if old.is_some_and(|d| self.turn - d.turn < REST[nr]) {
                continue;
            }
            let fit = old.map_or_else(|| Fit::new(slope, s.eye, nr), |d| d.fit);
            let under = under(s, &fit);
            let same = |d: Drawn| d.all == under.all && d.arrived == s.arrived && !(under.moves && nr == 0);
            if let Some(d) = old.filter(|d| same(*d)) {
                self.drawn[nr] = Some(Drawn { turn: self.turn, ..d });
                continue;
            }
            self.drawn[nr] = Some(Drawn { fit, turn: self.turn, all: under.all, arrived: s.arrived });
            self.draw(gpu, nr, &fit, under.seeds)?;
        }
        Ok(())
    }
    fn draw(&mut self, gpu: &Gpu, nr: usize, fit: &Fit, seeds: Vec<u32>) -> Result<()> {
        if self.lists.is_none() {
            self.lists = Some(Lists::new(gpu)?);
        }
        if self.maps[nr].is_none() {
            let d = ImageDesc::d2("roof map", vk::Format::D32_SFLOAT, SIZE, SIZE).depth();
            self.maps[nr] = Some(gpu.image(&d)?);
        }
        let sight = SightGpu {
            vp: fit.matrix().to_cols_array(),
            sides: fit.sides().map(|s| s.to_array()),
            to_light: [0.0; 4],
            texel: fit.texel() * COARSE,
            spread: 0.0,
            corner: [0; 2],
        };
        self.work.push((nr, sight, seeds));
        Ok(())
    }
    pub fn fill(&self, a: &mut AirGpu) {
        (a.img[11], a.img[12]) = (u32::MAX, u32::MAX);
        let ([Some(near), Some(far)], [Some(map), Some(wide)]) = (&self.drawn, &self.maps) else { return };
        (a.img[11], a.img[12]) = (map.tex, wide.tex);
        [a.roof_size, a.roof_far_size] = [0, 1].map(|nr| (HALF[nr] - STEP[nr]) / FADED);
        (a.roof_at, a.roof_far_at) = (near.fit.at(), far.fit.at());
        a.rain_dir = (-Vec3::new(near.fit.slope.x, 1.0, near.fit.slope.y)).normalize().into();
    }
    pub(super) fn record(
        &mut self,
        cmd: &mut Cmd,
        x: &Ctx,
        steps: &Steps,
        (asks, depth): (&Buffer, u32),
    ) -> Result<bool> {
        let work = std::mem::take(&mut self.work);
        let (Some(first), Some(l)) = (work.first(), &self.lists) else { return Ok(false) };
        let map = |k: usize| self.maps[work.get(k).unwrap_or(first).0].as_ref();
        let maps: Vec<&Image> = (0..SIGHTS).map(map).collect::<Option<_>>().context("a map of the roofs is missing")?;
        let sights: Vec<SightGpu> = work.iter().map(|w| w.1).collect();
        let marked = |(k, w): (usize, &(usize, SightGpu, Vec<u32>))| {
            let bits = (k as u32) << 21;
            w.2.iter().map(|s| s | bits).collect::<Vec<_>>()
        };
        let seeds: Vec<u32> = work.iter().enumerate().flat_map(marked).collect();
        let count = seeds.len().min(NODES as usize) as u32;
        let seeds = if seeds.is_empty() { cmd.data(&[0u32]) } else { cmd.data(&seeds) };
        let buffers: &[Bind] = &[
            x.f.into(),
            cmd.data(&sights).into(),
            seeds.into(),
            (&l.work).into(),
            (&l.visible).into(),
            (&l.orders).into(),
            asks.into(),
        ];
        cmd.scope("shelter", |cmd| {
            let jobs = plan::jobs(count, depth, sights.len(), false);
            steps.record(cmd, x.pl, &Bound { buffers, images: &maps }, &jobs);
        });
        Ok(true)
    }
}

fn under(s: &Stage, fit: &Fit) -> Under {
    let found = gather(s.things.len(), GRAIN, |r, out| {
        out.extend(r.filter_map(|k| {
            let (i, row) = (&s.things[k], &s.table[k]);
            if !i.rt || i.skinned.is_some() || i.dissolve >= 0.5 || row.flags & (I_CLEAR | I_UNSEEN) != 0 {
                return None;
            }
            let m = &s.meshes[i.mesh as usize];
            fit.meets(i.xform.transform_point3(m.center), m.radius * row.scale).then(|| (k as u32, stamp(i)))
        }));
    });
    Under {
        all: found.iter().fold(found.len() as u64, |sum, f| sum.wrapping_add(f.1)),
        moves: found.iter().any(|f| f.1 == 0),
        seeds: found.into_iter().map(|f| f.0).collect(),
    }
}
