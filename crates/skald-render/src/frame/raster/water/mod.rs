mod bed;
mod pieces;
mod spray;
#[cfg(test)]
mod tests;

use crate::{
    Level, View, WaterSet,
    frame::{Ctx, mips::mips, pipes::F16},
    gpu_types::FrameGpu,
};
use anyhow::Result;
use bed::{Bed, Pool};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use pieces::{Frame, Piece, SIDE, seen};
use skald_draw::{Blend, Depth, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, Steps, vk};
use spray::Spray;
use std::sync::Arc;

const TILE: u32 = 256;
const NOBODY: u32 = u32::MAX;
const FILE: &str = "raster_water.slang";

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(super) struct WaterValues {
    frame: [f32; 4],
    eye_pool: u32,
    mirror: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(super) struct WaveValues {
    size: [u32; 2],
}
pub struct Water {
    steps: Steps,
    waves: Steps,
    bed: Option<Bed>,
    tile: Option<Image>,
    fresh: bool,
    face: Option<[Image; 2]>,
    spray: Spray,
}
pub struct Shown {
    pools: Vec<Pool>,
    pieces: Vec<Piece>,
    frame: Frame,
    under: Option<usize>,
}
impl Water {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        let (steps, waves) = (Steps::later(pl, pass()?), Steps::later(pl, tile()?));
        Ok(Self { steps, waves, bed: None, tile: None, fresh: false, face: None, spray: Spray::new(pl) })
    }
    pub fn pipes(&self) -> impl Iterator<Item = Pipe> + use<> {
        let mut all = if self.bed.is_some() { [self.steps.pipes(), self.waves.pipes()].concat() } else { vec![] };
        all.extend(self.bed.iter().filter(|b| !b.falls.is_empty()).map(|_| self.spray.0));
        all.into_iter()
    }
    pub fn prepare(&mut self, gpu: &Arc<Gpu>, set: &Arc<WaterSet>) -> Result<()> {
        if self.bed.as_ref().is_some_and(|b| Arc::ptr_eq(&b.set, set)) {
            return Ok(());
        }
        self.bed = None;
        if set.list.is_empty() {
            self.face = None;
            return Ok(());
        }
        self.bed = Some(Bed::new(gpu, set)?);
        if self.tile.is_none() {
            let desc = ImageDesc::d2("wave tile", F16, TILE, TILE).mips(TILE.ilog2() + 1).storage();
            (self.tile, self.fresh) = (Some(gpu.image(&desc)?), true);
        }
        Ok(())
    }
    pub fn fill(&self, d: &mut FrameGpu) {
        if let Some(b) = self.bed.as_ref().filter(|b| !b.set.map.is_empty()) {
            (d.water_map, d.water_area) = (b.map.tex, b.area());
        }
    }
    pub fn record(&mut self, gpu: &Gpu, cmd: &Cmd, x: &Ctx, (mirror, fine): (bool, Level)) -> Result<()> {
        let (Some(bed), Some(tile)) = (&self.bed, &self.tile) else { return Ok(()) };
        if std::mem::take(&mut self.fresh) {
            let bound = Bound { buffers: &[x.f.into()], images: &[tile] };
            self.waves.record(cmd, x.pl, &bound, &[(Go::Over([TILE, TILE, 1]), WaveValues { size: [TILE; 2] })]);
            mips(cmd, tile);
            cmd.sampled(&[tile]);
        }
        let s = shown(bed, x);
        if s.pieces.is_empty() && s.under.is_none() {
            return Ok(());
        }
        let [w, h] = x.t.res;
        let [face, front] = match self.face.take() {
            Some(old) if [old[0].w(), old[0].h()] == [w, h] => self.face.insert(old),
            _ => self.face.insert([
                gpu.image(&ImageDesc::d2("water face", F16, w, h).color())?,
                gpu.image(&ImageDesc::d2("water front", vk::Format::D32_SFLOAT, w, h).depth())?,
            ]),
        };
        let nothing = [Piece::zeroed()];
        let pieces = if s.pieces.is_empty() { &nothing[..] } else { &s.pieces[..] };
        let t = x.t;
        let bound = Bound {
            buffers: &[x.f.into(), cmd.data(&s.pools).into(), (&bed.banks).into(), cmd.data(pieces).into()],
            images: &[tile, &t.depth[x.cur], face, front, &t.full.taa[x.old], &t.hdr[x.cur], &t.mask],
        };
        self.steps.record(cmd, x.pl, &bound, &jobs(&s, mirror));
        self.spray.record(cmd, x, &bed.falls, fine);
        Ok(())
    }
}

fn shown(bed: &Bed, x: &Ctx) -> Shown {
    let (v, cam, list) = (x.v, x.v.cam.pos, &bed.set.list);
    let lift = |k: usize| lift(v, k);
    let mut s = Shown {
        pools: list.iter().enumerate().map(|(k, d)| Pool::of(d, lift(k))).collect(),
        pieces: vec![],
        frame: Frame::NONE,
        under: None,
    };
    let near = |k: usize, lo: Vec3, hi: Vec3| {
        let far = list.get(k).map_or(0.0, |d| d.far);
        far <= 0.0 || cam.distance(cam.clamp(lo, hi)) <= far
    };
    let mut add = |k: usize, lo, hi, new: &mut dyn Iterator<Item = Piece>| {
        if near(k, lo, hi) && seen(&x.eye.frustum, lo, hi) {
            s.pieces.extend(new);
            s.frame = s.frame.with(Frame::around(&x.eye.vp_clean, lo, hi));
        }
    };
    for (k, d) in list.iter().enumerate().filter(|(_, d)| d.path.is_empty()) {
        let (piece, [lo, hi]) = bed::lake(d, d.pos.y + lift(k), k as u32);
        add(k, lo, hi, &mut std::iter::once(piece));
    }
    bed.reaches.iter().for_each(|r| add(r.pool as usize, r.lo, r.hi, &mut r.pieces(cam)));
    if let Some(level) = bed.set.at(cam.x, cam.z) {
        let k = bed.set.who_at(cam);
        s.under = (cam.y < level.y + lift(k) && k < list.len()).then_some(k);
    }
    s
}
fn lift(v: &View, k: usize) -> f32 {
    v.tide.as_ref().and_then(|t| t.list.get(k)).map_or(0.0, |l| l.lift)
}
fn jobs(s: &Shown, mirror: bool) -> [(Go, WaterValues); 3] {
    let frame = if s.under.is_some() { Frame::ALL } else { s.frame };
    let values = WaterValues { frame: frame.0, eye_pool: s.under.map_or(NOBODY, |k| k as u32), mirror: mirror as u32 };
    let whole = Go::Draw { corners: 6, copies: 1 };
    [Go::Draw { corners: SIDE * SIDE * 6, copies: s.pieces.len().max(1) as u32 }, whole, whole].map(|go| (go, values))
}

pub(super) fn tile() -> Result<Pass> {
    let mut p = Plan::new::<WaveValues>("raster waves");
    let (frame, made) = (p.buffer("frame"), p.image("made", Format::Rgba16F));
    p.step(Step::compute("raster_waves.slang", "wave_tile", [8, 8, 1]).reads(&[frame]).writes(&[made]));
    p.done()
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<WaterValues>("raster water");
    let [frame, pools, banks, pieces] = ["frame", "pools", "banks", "pieces"].map(|n| p.buffer(n));
    let waves = p.image("waves", Format::Rgba16F);
    let depth = p.image("depth", Format::Depth32F);
    let face = p.image("face", Format::Rgba16F);
    let front = p.image("front", Format::Depth32F);
    let before = p.image("before", Format::Rgba16F);
    let (color, mask) = (p.image("color", Format::Rgba16F), p.image("mask", Format::Rg8));
    let nearest = Depth { image: front, clear: Some(0.0), writes: true };
    let draw = Draw::new("water face", FILE, ["face_vs", "face_fs"]);
    let empty = Target { image: face, clear: Some([0.0; 4]) };
    p.step(Step::raster(&[empty], Some(nearest), &[draw]).reads(&[frame, pools, banks, pieces, waves, depth]));
    let targets = [color, mask].map(|image| Target { image, clear: None });
    let draws = [
        Draw::new("water tint", FILE, ["paint_vs", "tint_fs"]).blend(Blend::Multiply),
        Draw::new("water light", FILE, ["paint_vs", "paint_fs"]).blend(Blend::Premul),
    ];
    p.step(Step::raster(&targets, None, &draws).reads(&[frame, pools, depth, face, front, before]));
    p.done()
}
