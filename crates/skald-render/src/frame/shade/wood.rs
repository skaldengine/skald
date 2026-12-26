use super::{Ctx, cascades::Cascade, cascades::Fit, gpu::SightGpu};
use crate::fields::{Tall, mixed};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Buffer, Cmd, Image, Pipe, Steps};

const FILE: &str = "raster_wood.slang";
pub const WOOD: u32 = 1 << 14;
const BLOCK: u32 = 64;

struct Job {
    slot: usize,
    sight: SightGpu,
    blocks: Vec<[u32; 2]>,
}
pub struct Wood {
    steps: Steps,
    room: Option<[Buffer; 3]>,
    tall: Vec<Tall>,
    taken: u64,
    fields: u64,
    jobs: Vec<Job>,
}
fn near<'a>(tall: &'a [Tall], f: &'a Fit) -> impl Iterator<Item = &'a Tall> {
    tall.iter().filter(move |t| f.meets(Vec3::from_slice(&t.ball), t.ball[3]))
}
pub fn stamp(tall: &[Tall], taken: u64, f: &Fit) -> u64 {
    near(tall, f).fold(0, |all: u64, t| all.wrapping_add(mixed(t.stamp, taken)))
}

impl Wood {
    pub fn new(steps: Steps) -> Self {
        Self { steps, room: None, tall: vec![], taken: 0, fields: 0, jobs: vec![] }
    }
    pub fn pipes(&self) -> Vec<Pipe> {
        self.steps.pipes().to_vec()
    }
    pub fn grow(&mut self, tall: Vec<Tall>, fields: u64, taken: u64) {
        (self.tall, self.fields, self.taken) = (tall, fields, taken);
        self.jobs.clear();
    }
    pub fn differs(&self, c: &Cascade) -> bool {
        stamp(&self.tall, self.taken, &c.fit) != c.wood
    }
    pub fn draw(&mut self, slot: usize, c: &mut Cascade, sight: Option<&SightGpu>) {
        c.wood = stamp(&self.tall, self.taken, &c.fit);
        let blocks: Vec<_> = near(&self.tall, &c.fit).map(|t| t.at).collect();
        if let Some(sight) = sight.filter(|_| !blocks.is_empty()) {
            self.jobs.push(Job { slot, sight: *sight, blocks });
        }
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, maps: &[Option<Image>], sheets: u64) -> Result<()> {
        let jobs = std::mem::take(&mut self.jobs);
        if jobs.is_empty() || sheets == 0 {
            return Ok(());
        }
        let room = match self.room.take() {
            Some(r) => r,
            None => [
                cmd.gpu.gpu_buffer("wood work", 16)?,
                cmd.gpu.gpu_buffer("wood visible", WOOD as u64 * 8)?,
                cmd.gpu.gpu_buffer("wood orders", 16)?,
            ],
        };
        let [work, visible, orders] = &*self.room.insert(room);
        let (steps, fields) = (&self.steps, self.fields);
        let one = |cmd: &Cmd, j: &Job| -> Result<()> {
            let map = maps[j.slot].as_ref().context("a shadow map is missing")?;
            let buffers = &[
                x.f.into(),
                cmd.data(&[j.sight]).into(),
                fields.into(),
                cmd.data(&j.blocks).into(),
                sheets.into(),
                work.into(),
                visible.into(),
                orders.into(),
            ];
            cmd.barrier();
            let once = Go::Over([1, 1, 1]);
            let all = Go::Over([j.blocks.len() as u32 * BLOCK, 1, 1]);
            let jobs = [once, all, once, Go::Counted].map(|go| (go, ()));
            steps.record(cmd, x.pl, &Bound { buffers, images: &[map] }, &jobs);
            Ok(())
        };
        cmd.scope("wood shadows", |cmd| jobs.iter().try_for_each(|j| one(cmd, j)))
    }
}
pub fn pass() -> Result<Pass> {
    let mut p = Plan::new::<()>("shadows of a wood");
    let [frame, sights, fields, blocks, portraits, work, visible, orders] =
        ["frame", "sights", "fields", "blocks", "portraits", "work", "visible", "orders"].map(|n| p.buffer(n));
    let map = p.image("shadow map", Format::Depth32F);
    p.step(Step::compute(FILE, "clear_wood", [1, 1, 1]).writes(&[work]));
    let choose = Step::compute(FILE, "choose_wood", [BLOCK, 1, 1]);
    p.step(choose.reads(&[frame, sights, fields, blocks]).writes(&[work, visible]));
    p.step(Step::compute(FILE, "order_wood", [1, 1, 1]).reads(&[work]).writes(&[orders]));
    let draw = Draw::new("shadow wood", FILE, ["wood_vs", "wood_fs"]).counted(orders, 0);
    let step = Step::raster(&[], Some(Depth { image: map, clear: None, writes: true }), &[draw]);
    p.step(step.reads(&[frame, sights, fields, visible, orders, portraits]));
    p.done()
}
