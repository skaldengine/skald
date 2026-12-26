use super::lists::Q_FEW;
use crate::{fields::BLOCK, frame::sieve::*};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Slot, Step, Target};

const CHOOSE: &str = "raster_choose.slang";
const DRAW: &str = "raster_draw.slang";
const LEVELS: u32 = 7;
const SECOND: u32 = 8;
const DRAWS: u32 = 6;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct Values {
    pub phase: u32,
    pub level: u32,
    pub pyramid_size: [u32; 2],
    pub pyramid_mips: u32,
    pub first_row: u32,
    pub most_rows: u32,
    pub far_px: f32,
}

struct Slots {
    frame: Slot,
    work: Slot,
    visible: Slot,
    orders: Slot,
    fields: Slot,
    blocks: Slot,
    rows: Slot,
    ids: Slot,
    depth: Slot,
    pyramid: Slot,
}
impl Slots {
    fn of(p: &mut Plan) -> Self {
        Self {
            frame: p.buffer("frame"),
            work: p.buffer("work"),
            visible: p.buffer("visible"),
            orders: p.buffer("orders"),
            fields: p.buffer("fields"),
            blocks: p.buffer("blocks"),
            rows: p.buffer("rows"),
            ids: p.image("numbers", Format::R32U),
            depth: p.image("depth", Format::Depth32F),
            pyramid: p.image("pyramid", Format::R32F),
        }
    }
    fn order(&self) -> Step {
        Step::compute(CHOOSE, "make_order", [1, 1, 1]).reads(&[self.work]).writes(&[self.orders])
    }
    fn test(&self, step: Step) -> Step {
        step.reads(&[self.frame, self.pyramid]).writes(&[self.work, self.visible])
    }
    fn counted(&self, entry: &'static str, group: u32, queue: u64) -> Step {
        self.test(Step::compute_counted(CHOOSE, entry, [group, 1, 1], self.orders, queue * QUEUE))
    }
    fn descend(&self, p: &mut Plan, first: u32) {
        for level in first..first + LEVELS {
            p.step(self.order());
            p.step(self.counted("cull_nodes", 32, Q_NODES + level as u64));
        }
    }
    fn draw(&self, again: bool) -> Step {
        let clear = !again;
        let numbers = Target { image: self.ids, clear: clear.then_some([0.0; 4]) };
        let depth = Depth { image: self.depth, clear: clear.then_some(0.0), writes: true };
        let kinds = [
            ("raster solid", ["solid_vs", "solid_fs"], Q_SOLID),
            ("raster few", ["few_vs", "solid_fs"], Q_FEW),
            ("raster cut", ["cut_vs", "cut_fs"], Q_CUT),
        ];
        let draws = kinds
            .map(|(name, entries, q)| Draw::new(name, DRAW, entries).counted(self.orders, (q + again as u64) * QUEUE));
        Step::raster(&[numbers], Some(depth), &draws).reads(&[self.frame, self.visible, self.orders])
    }
}

pub(super) fn first() -> Result<Pass> {
    let mut p = Plan::new::<Values>("raster first");
    let s = Slots::of(&mut p);
    p.step(Step::compute(CHOOSE, "reset", [64, 1, 1]).writes(&[s.work]));
    let sow = Step::compute("raster_fields.slang", "cull_seeds", [64, 1, 1]);
    p.step(sow.reads(&[s.frame, s.fields, s.blocks]).writes(&[s.work, s.visible, s.rows]));
    p.step(s.test(Step::compute(CHOOSE, "cull_things", [64, 1, 1])));
    s.descend(&mut p, 0);
    p.step(s.order());
    p.step(s.counted("cull_clusters", 64, Q_CLUSTERS));
    p.step(s.order());
    p.step(s.draw(false));
    p.done()
}
pub(super) fn second() -> Result<Pass> {
    let mut p = Plan::new::<Values>("raster second");
    let s = Slots::of(&mut p);
    p.step(s.order());
    p.step(s.counted("cull_things", 64, Q_LATE_THINGS));
    p.step(s.counted("cull_late", 64, Q_LATE_NODES));
    s.descend(&mut p, SECOND);
    p.step(s.order());
    p.step(s.counted("cull_clusters", 64, Q_CLUSTERS + 1));
    p.step(s.counted("cull_again", 64, Q_RETRY));
    p.step(s.order());
    p.step(s.draw(true));
    p.step(s.order());
    p.step(s.counted("gather", 64, Q_PAGES));
    p.done()
}

type Job = (Go, Values);
fn orders(first: u64, count: u32, v: Values) -> Job {
    (Go::Over([count, 1, 1]), Values { level: first as u32, ..v })
}
fn descend(first: u32, depth: u32, v: Values) -> impl Iterator<Item = Job> {
    (0..LEVELS).flat_map(move |d| {
        let level = Values { level: first + d, ..v };
        let there = d < depth;
        [Go::Over([1, 1, 1]), Go::Counted].map(|go| (if there { go } else { Go::Skip }, level))
    })
}
pub(super) fn first_jobs(things: u32, blocks: u32, depth: u32, asked: bool, v: Values) -> Vec<Job> {
    let v = Values { phase: 0, level: 0, ..v };
    let reset = if asked { Go::Skip } else { Go::Over([super::lists::COUNTERS, 1, 1]) };
    let sow = if blocks > 0 { Go::Over([blocks * BLOCK as u32, 1, 1]) } else { Go::Skip };
    let mut jobs = vec![(reset, v), (sow, v), (Go::Over([things, 1, 1]), v)];
    jobs.extend(descend(0, depth, v));
    jobs.extend([orders(Q_CLUSTERS, 1, v), (Go::Counted, v), orders(Q_SOLID, DRAWS, v)]);
    jobs.extend([(Go::Counted, v); 3]);
    jobs
}
pub(super) fn second_jobs(depth: u32, v: Values) -> Vec<Job> {
    let v = Values { phase: 1, level: 0, ..v };
    let counted = (Go::Counted, v);
    let mut jobs = vec![orders(Q_RETRY, 3, v), counted, counted];
    jobs.extend(descend(SECOND, depth, v));
    jobs.extend([orders(Q_CLUSTERS + 1, 1, v), counted, counted, orders(Q_SOLID, DRAWS, v), counted, counted, counted]);
    jobs.extend([orders(Q_PAGES, 1, v), counted]);
    jobs
}
