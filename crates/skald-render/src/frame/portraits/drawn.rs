use super::{EDGE, Portraits, Sheet, WHOLE};
use crate::{
    frame::{
        Ctx,
        mips::mips,
        shade::{
            gpu::{SightGpu, Work},
            lists::Lists,
            plan::{S_CUT, S_SOLID, ShadowValues, choose, choose_jobs},
        },
    },
    gpu_types::{FrameGpu, InstanceGpu, rows},
    res::Resources,
    view::I_CUT,
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bind, Bound, Buffer, Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, Steps, vk};

const CELLS: u32 = 4;
const FINE: u32 = 4;
const WIDE: f32 = 1.06;
const REST: u64 = 120;
const TURNS: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ShrinkValues {
    first: u32,
}
pub struct Drawer {
    draw: Steps,
    shrink: Steps,
    room: Option<(Lists, [Image; 4])>,
}
impl Drawer {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self { draw: Steps::later(pl, draw()?), shrink: Steps::later(pl, shrink()?), room: None })
    }
    pub fn pipes(&self) -> Vec<Pipe> {
        [self.draw.pipes(), self.shrink.pipes()].concat()
    }
    pub fn record(
        &mut self,
        gpu: &Gpu,
        cmd: &mut Cmd,
        x: &Ctx,
        p: &mut Portraits,
        (asks, depth, asked): (&Buffer, u32, bool),
    ) -> Result<bool> {
        let jobs = std::mem::take(&mut p.jobs);
        if jobs.is_empty() {
            return Ok(asked);
        }
        let room = match self.room.take() {
            Some(r) => r,
            None => (Lists::new(gpu)?, images(gpu)?),
        };
        let (l, [color, shape, inner, near]) = &*self.room.insert(room);
        cmd.scope("portraits", |cmd| {
            let mut asked = asked;
            for (row, j) in jobs.iter().enumerate() {
                let s = &mut p.sheets[j.sheet];
                for first in (j.first..j.first + j.count).step_by(CELLS as usize) {
                    let mut w = Work::default();
                    (0..CELLS).for_each(|k| w.add((0, 1.0), sight(s.gpu.ball[3], [first + k, k]), &[row as u32]));
                    let buffers: &[Bind] = &[
                        p.stand.into(),
                        cmd.data(&w.sights).into(),
                        cmd.data(&w.seeds).into(),
                        (&l.work).into(),
                        (&l.visible).into(),
                        (&l.orders).into(),
                        asks.into(),
                    ];
                    cmd.barrier();
                    let images = &[color, shape, inner, near];
                    self.draw.record(cmd, x.pl, &Bound { buffers, images }, &draw_jobs(depth, asked));
                    let [a, b, c] = s.images.each_ref();
                    let bound = Bound { buffers: &[], images: &[color, shape, inner, a, b, c] };
                    let all = Go::Over([EDGE * 2, EDGE * 2, 1]);
                    self.shrink.record(cmd, x.pl, &bound, &[(all, ShrinkValues { first })]);
                    asked = true;
                }
                if j.first + j.count == WHOLE {
                    s.images.iter().for_each(|i| mips(cmd, i));
                    cmd.sampled(&s.images.each_ref());
                    p.taken += 1;
                }
                s.count(j);
            }
        });
        Ok(true)
    }
}
fn images(gpu: &Gpu) -> Result<[Image; 4]> {
    let edge = EDGE * FINE * 2;
    let kept = |name| gpu.image(&ImageDesc::d2(name, vk::Format::R8G8B8A8_UNORM, edge, edge).color());
    let near = ImageDesc::d2("tree depth", vk::Format::D32_SFLOAT, edge, edge).depth();
    Ok([kept("tree colour")?, kept("tree shape")?, kept("tree inside")?, gpu.image(&near)?])
}
fn sight(radius: f32, corner: [u32; 2]) -> SightGpu {
    SightGpu { sides: [[0.0, 0.0, 0.0, 1.0]; 5], texel: radius * WIDE / EDGE as f32, corner, ..Zeroable::zeroed() }
}
pub fn draw() -> Result<Pass> {
    let mut p = Plan::new::<ShadowValues>("tree pictures");
    let kept = ["colour", "shape", "inside"].map(|n| p.image(n, Format::Rgba8));
    let near = p.image("depth", Format::Depth32F);
    let chosen = choose(&mut p);
    let kinds = [
        ("tree solid", ["bake_solid_vs", "bake_solid_fs"], S_SOLID),
        ("tree cut", ["bake_cut_vs", "bake_cut_fs"], S_CUT),
    ];
    let one = |k| kinds.map(|(name, e, q)| chosen.counted(Draw::new(name, "raster_far_bake.slang", e), q, k));
    let draws: Vec<Draw> = (0..CELLS).flat_map(one).collect();
    let depth = Depth { image: near, clear: Some(0.0), writes: true };
    let targets = kept.map(|image| Target { image, clear: Some([0.0; 4]) });
    p.step(Step::raster(&targets, Some(depth), &draws).reads(&chosen.shown));
    p.done()
}
pub fn shrink() -> Result<Pass> {
    let mut p = Plan::new::<ShrinkValues>("tree pictures smaller");
    let from = ["colour", "shape", "inside"].map(|n| p.image(n, Format::Rgba8));
    let color = p.image("sheet colour", Format::Rgba16F);
    let [shape, inner] = ["sheet shape", "sheet inside"].map(|n| p.image(n, Format::Rgba8));
    let step = Step::compute("raster_far_shrink.slang", "shrink_sheet", [8, 8, 1]);
    p.step(step.reads(&from).writes(&[color, shape, inner]));
    p.done()
}
pub fn draw_jobs(depth: u32, asked: bool) -> Vec<(Go, ShadowValues)> {
    let mut jobs = choose_jobs(CELLS, depth, asked);
    jobs.extend((0..CELLS).flat_map(|level| [(Go::Counted, ShadowValues { level, count: CELLS }); 2]));
    jobs
}

impl Portraits {
    pub fn lay(&mut self, cmd: &Cmd, res: &Resources, data: &FrameGpu) {
        if self.jobs.is_empty() {
            return;
        }
        let still = rows(&Mat4::IDENTITY);
        let row = |mesh: u32| {
            let m = &res.meshes[mesh as usize];
            InstanceGpu {
                m: still,
                p: still,
                mesh,
                flags: if m.cut { I_CUT } else { 0 },
                scale: 1.0,
                glow: 1.0,
                lod_bias: 1.0,
                channels: 1,
                materials: m.gpu.materials,
                ..InstanceGpu::zeroed()
            }
        };
        let table: Vec<_> = self.jobs.iter().map(|j| row(self.sheets[j.sheet].mesh)).collect();
        self.stand = cmd.data(&[FrameGpu { instances: cmd.data(&table), thin: 0, ..*data }]);
    }
}
impl Sheet {
    pub(super) fn is_due_drawn(&mut self, arrived: u64, now: u64, exact: bool) -> bool {
        if self.done == WHOLE {
            let finer = arrived != self.arrived && (exact || self.turns < TURNS && now >= self.since + REST);
            if !finer {
                return false;
            }
            (self.done, self.turns) = (0, self.turns + 1);
        }
        if self.done == 0 {
            (self.since, self.arrived) = (now, arrived);
        }
        true
    }
}

#[test]
fn pictures_are_taken_four_at_a_time() {
    use super::{SIDE, wish::PORTION};
    assert!([SIDE, WHOLE, PORTION].iter().all(|n| n.is_multiple_of(CELLS)), "four in a row of the sheet");
    assert_eq!(draw_jobs(3, false).len(), draw().unwrap().jobs());
}
