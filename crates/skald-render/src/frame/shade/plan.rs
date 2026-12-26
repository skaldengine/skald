use super::lists::{COUNTERS, SIGHTS};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Slot, Step};

const CHOOSE: &str = "raster_shadow_choose.slang";
const DRAW: &str = "raster_shadow_draw.slang";
pub const LEVELS: u32 = 7;
pub const ORDER: u64 = 16;
pub const S_NODES: u32 = 0;
pub const S_CLUSTERS: u32 = 8;
pub const S_SOLID: u32 = 16;
pub const S_CUT: u32 = 32;
pub const S_TRIS: u32 = 48;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default, Pod, Zeroable)]
pub struct ShadowValues {
    pub level: u32,
    pub count: u32,
}

pub struct Choice {
    orders: Slot,
    pub shown: [Slot; 4],
}
impl Choice {
    pub fn counted(&self, draw: Draw, q: u32, sight: u32) -> Draw {
        draw.counted(self.orders, (q + sight) as u64 * ORDER)
    }
}
pub fn choose(p: &mut Plan) -> Choice {
    let [frame, sights, seeds, work, visible, orders, asks] =
        ["frame", "sights", "seeds", "work", "visible", "orders", "asks"].map(|n| p.buffer(n));
    let order = || Step::compute(CHOOSE, "order_shadows", [1, 1, 1]).reads(&[work]).writes(&[orders]);
    let counted = |entry, group, q: u32| Step::compute_counted(CHOOSE, entry, [group, 1, 1], orders, q as u64 * ORDER);
    p.step(Step::compute(CHOOSE, "reset_shadows", [64, 1, 1]).writes(&[work, asks]));
    p.step(Step::compute(CHOOSE, "seed_shadows", [64, 1, 1]).reads(&[frame, seeds]).writes(&[work]));
    for level in 0..LEVELS {
        p.step(order());
        p.step(counted("follow_shadows", 32, S_NODES + level).reads(&[frame, sights]).writes(&[work, asks]));
    }
    p.step(order());
    p.step(counted("pick_shadows", 64, S_CLUSTERS).reads(&[frame, sights]).writes(&[work, visible]));
    p.step(order());
    Choice { orders, shown: [frame, sights, visible, orders] }
}
pub fn pass() -> Result<Pass> {
    let mut p = Plan::new::<ShadowValues>("shadows");
    let maps: [Slot; SIGHTS] = std::array::from_fn(|_| p.image("shadow map", Format::Depth32F));
    let chosen = choose(&mut p);
    for (k, image) in maps.into_iter().enumerate() {
        let draws = [
            ("shadow solid", ["shadow_solid_vs", "shadow_solid_fs"], S_SOLID),
            ("shadow cut", ["shadow_cut_vs", "shadow_cut_fs"], S_CUT),
        ]
        .map(|(name, entries, q)| chosen.counted(Draw::new(name, DRAW, entries), q, k as u32));
        let depth = Depth { image, clear: Some(0.0), writes: true };
        p.step(Step::raster(&[], Some(depth), &draws).reads(&chosen.shown));
    }
    p.done()
}

pub fn choose_jobs(seeds: u32, depth: u32, asked: bool) -> Vec<(Go, ShadowValues)> {
    let at = |level| ShadowValues { level, count: seeds };
    let mut jobs = vec![(Go::Over([COUNTERS, 1, 1]), at(asked as u32)), (Go::Over([seeds, 1, 1]), at(0))];
    for level in 0..LEVELS {
        let there = level < depth;
        let go = |g| if there { g } else { Go::Skip };
        jobs.extend([(go(Go::Over([1, 1, 1])), at(S_NODES + level)), (go(Go::Counted), at(level))]);
    }
    jobs.extend([(Go::Over([1, 1, 1]), at(S_CLUSTERS)), (Go::Counted, at(0))]);
    jobs.push((Go::Over([S_TRIS - S_SOLID, 1, 1]), at(S_SOLID)));
    jobs
}
pub fn jobs(seeds: u32, depth: u32, sights: usize, asked: bool) -> Vec<(Go, ShadowValues)> {
    let mut jobs = choose_jobs(seeds, depth, asked);
    for k in 0..SIGHTS {
        let values = ShadowValues { level: k as u32, count: seeds };
        jobs.extend([(if k < sights { Go::Counted } else { Go::Skip }, values); 2]);
    }
    jobs
}
