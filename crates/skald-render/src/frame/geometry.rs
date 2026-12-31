use super::{
    Ctx, GEOMETRY_ORDER,
    own_steps::OwnSteps,
    pipes::{Soil, land_own, solid, stuck},
    portraits::{Far, Pipes},
    pyramid::Pyramid,
    sieve::*,
};
use crate::fields::{FieldSet, Low};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Buffer, Cmd, Gpu, Pipe, PipeDesc, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GeoPush {
    f: u64,
    w: u64,
    phase: u32,
    level: u32,
    vis: u32,
    size: [u32; 2],
    dst: [u32; 6],
    pad: u32,
}
const WIDE: u32 = 256;

pub struct Task {
    pub things: u32,
    pub rows: [u32; 2],
    pub depth: u32,
    pub fields: FieldSet,
    pub low: Low,
    pub far: Far,
}

pub struct Geometry {
    reset: Pipe,
    things: Pipe,
    blocks: Pipe,
    blocks_late: Pipe,
    seeds: Pipe,
    seeds_late: Pipe,
    seeds_again: Pipe,
    nodes: Pipe,
    late: Pipe,
    clusters: Pipe,
    order: [Pipe; 2],
    again: Pipe,
    gather: Pipe,
    geo: Pipe,
    geo_cut: Pipe,
    dice: Pipe,
    geo_patch: Pipe,
    resolve: [[Pipe; 2]; 2],
    slim_fine: Pipe,
    land: [Pipe; 2],
    land_own: Option<[Pipe; 2]>,
    pub soil: Soil,
    pub own: Option<OwnSteps>,
    pub own_large: bool,
    pub mine: bool,
    stuck: Option<Pipe>,
    pub sticky: bool,
    pub rich: bool,
    pub fine: bool,
    pub marked: bool,
    pub far: Pipes,
    pyramid: Pyramid,
    pub sieve: Sieve,
}
impl Geometry {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        use vk::ShaderStageFlags as S;
        let file = "geometry.slang";
        let mut raster = |name, mesh, pixel| {
            let vis = vec![vk::Format::R32_UINT];
            pl.add(solid(name, file, vec![(mesh, S::MESH_EXT), (pixel, S::FRAGMENT)], vis))
        };
        let geo = raster("geometry", "ms", "fs");
        let geo_cut = raster("geometry cut", "ms_cut", "fs_cut");
        let geo_patch = raster("geometry relief", "ms_patch", "fs_patch");
        Ok(Self {
            reset: pl.compute(file, "reset"),
            things: pl.compute(file, "cull_things"),
            blocks: pl.compute(file, "cull_blocks"),
            blocks_late: pl.compute(file, "cull_blocks_late"),
            seeds: pl.compute(file, "cull_seeds"),
            seeds_late: pl.compute(file, "cull_seeds_late"),
            seeds_again: pl.compute(file, "cull_seeds_again"),
            nodes: pl.compute(file, "cull_nodes"),
            late: pl.compute(file, "cull_late"),
            clusters: pl.compute(file, "cull_clusters"),
            order: ["order_begin", "order_place"].map(|e| pl.compute(file, e)),
            again: pl.compute(file, "cull_again"),
            gather: pl.compute(file, "gather"),
            geo,
            geo_cut,
            dice: pl.compute(file, "dice"),
            geo_patch,
            resolve: [
                [pl.compute(file, "resolve"), pl.later(PipeDesc::compute(file, "resolve_marked"))],
                ["resolve_rich", "resolve_rich_marked"].map(|e| pl.later(PipeDesc::compute(file, e))),
            ],
            slim_fine: pl.later(PipeDesc::compute(file, "resolve_fine")),
            land: ["resolve_land", "resolve_land_stuck"].map(|e| pl.later(PipeDesc::compute("land.slang", e))),
            land_own: land_own(pl),
            soil: Soil::default(),
            rich: false,
            fine: false,
            marked: false,
            own: OwnSteps::new(pl, true),
            own_large: false,
            mine: false,
            stuck: stuck(pl),
            sticky: false,
            far: Pipes::new(pl),
            pyramid: Pyramid::new(pl),
            sieve: Sieve::new(gpu)?,
        })
    }

    pub fn want_land(&mut self, pl: &mut Pipelines, stuck: bool, own: bool) -> Result<()> {
        if own && self.land_own.is_none() {
            self.land_own = land_own(pl);
        }
        let all = [Some(self.land), self.land_own.filter(|_| own)].into_iter().flatten();
        pl.wake(|| "a landscape".into(), all.flat_map(|p| p.into_iter().take(1 + stuck as usize)))
    }

    pub fn has_land(&self, pl: &Pipelines) -> bool {
        pl.made(self.land[0]) || self.land_own.is_some_and(|l| pl.made(l[0]))
    }
    pub fn rare(&self, marked: bool, rich: bool, fine: bool) -> impl Iterator<Item = Pipe> + use<> {
        let [[_, stuck], [large, both]] = self.resolve;
        let all = [(marked, stuck), (rich, large), (marked && rich, both), (fine, self.slim_fine)];
        all.into_iter().filter(|p| p.0).map(|p| p.1)
    }
    pub fn sleepers(&self, land: bool, r: super::Rare) -> impl Iterator<Item = Pipe> + use<> {
        let large = self.own.filter(|_| r.own_rich || r.decals || r.contact);
        let rest = [self.stuck.filter(|_| r.decals), large.map(|o| o.first()[1])];
        let ground = [Some(self.land), self.land_own].into_iter().filter(move |_| land).flatten().flatten();
        ground.chain(rest.into_iter().flatten()).chain(self.far.pipes().into_iter().filter(move |_| r.far))
    }
    pub fn want_own(&mut self, pl: &mut Pipelines) -> Result<()> {
        match &mut self.own {
            Some(o) => o.follow(pl),
            None => {
                self.own = OwnSteps::new(pl, true);
                if self.own.is_some() {
                    pl.refresh()?;
                }
            }
        }
        Ok(())
    }
    pub fn choose_own(&mut self, pl: &mut Pipelines, seen: u128, large: bool, gentle: bool) -> Result<u128> {
        self.own.as_mut().map_or(Ok(u128::MAX), |o| o.choose(pl, seen, large, gentle))
    }
    pub fn want_stuck(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.stuck.is_none() {
            self.stuck = stuck(pl);
        }
        pl.wake(|| "decals with a shader of the game".into(), self.stuck.into_iter())
    }

    pub fn clusters(&self) -> &Buffer {
        &self.sieve.visible
    }

    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, j: &Task, n: u64) {
        let (pl, t, hz, s) = (x.pl, x.t, &x.t.hzb, &self.sieve);
        let base = GeoPush {
            f: x.f,
            w: cmd.data(&[s.gpu(x, n, j.fields.at, j.rows, &j.far)]),
            phase: 0,
            level: 0,
            vis: t.vis.tex,
            size: t.res,
            dst: t.rays.as_ref().map_or([0; 6], |g| g.surface(&t.motion, x.cur).map(|i| i.rw[0])),
            pad: 0,
        };
        let indirect =
            |cmd: &Cmd, p: Pipe, push: &GeoPush, q: u64| cmd.dispatch_indirect(pl.get(p), push, &s.lists, q * QUEUE);
        let descend = |cmd: &Cmd, phase: u32| {
            for d in 0..j.depth.min(7) {
                let level = d + phase * 8;
                indirect(cmd, self.nodes, &GeoPush { phase, level, ..base }, Q_NODES + level as u64);
                cmd.barrier();
            }
        };
        cmd.scope("select", |cmd| {
            cmd.sampled(&[hz]);
            cmd.dispatch(pl.get(self.reset), &base, [1, 1, 1]);
            cmd.barrier();
            for (k, blocks) in j.fields.blocks.iter().enumerate() {
                let g = blocks.div_ceil(64);
                let push = GeoPush { level: k as u32, ..base };
                cmd.dispatch(pl.get(self.blocks), &push, [g.min(WIDE), g.div_ceil(WIDE).max(1), 1]);
            }
            if j.fields.at != 0 {
                cmd.barrier();
                indirect(cmd, self.seeds, &base, Q_BLOCKS);
            }
            let g = j.things.div_ceil(64);
            cmd.dispatch(pl.get(self.things), &base, [g.min(WIDE), g.div_ceil(WIDE).max(1), 1]);
            cmd.barrier();
            descend(cmd, 0);
            indirect(cmd, self.clusters, &base, Q_CLUSTERS);
            cmd.barrier();
            indirect(cmd, self.dice, &base, Q_DICE);
            if x.saves(GEOMETRY_ORDER) {
                cmd.dispatch(pl.get(self.order[0]), &base, [1, 1, 1]);
                cmd.barrier();
                indirect(cmd, self.order[1], &base, Q_ORDER);
            }
            cmd.barrier();
        });
        cmd.scope("geometry", |cmd| self.draw(cmd, x, &base, j, false));
        cmd.scope("recheck", |cmd| {
            let second = GeoPush { phase: 1, ..base };
            self.pyramid.record(cmd, x);
            cmd.sampled(&[hz]);
            indirect(cmd, self.things, &second, Q_LATE_THINGS);
            indirect(cmd, self.late, &second, Q_LATE_NODES);
            if j.fields.at != 0 {
                indirect(cmd, self.seeds_late, &second, Q_LATE_SEEDS);
                indirect(cmd, self.blocks_late, &second, Q_LATE_BLOCKS);
                cmd.barrier();
                indirect(cmd, self.seeds_again, &second, Q_BLOCKS_AGAIN);
            }
            cmd.barrier();
            descend(cmd, 1);
            indirect(cmd, self.clusters, &second, Q_CLUSTERS + 1);
            indirect(cmd, self.again, &second, Q_RETRY);
            cmd.barrier();
            indirect(cmd, self.dice, &second, Q_DICE + 1);
            cmd.barrier();
            self.draw(cmd, x, &base, j, true);
            self.pyramid.record(cmd, x);
            indirect(cmd, self.gather, &base, Q_PAGES);
            cmd.copy_buffer(&s.lists, 0, s.stats(n), 0, s.lists.size);
        });
        let Some(g) = &t.rays else { return };
        cmd.scope("materials", |cmd| {
            cmd.sampled(&[&t.vis]).storage(&g.surface(&t.motion, x.cur));
            let made = |p: &Pipe| pl.get(*p) != vk::Pipeline::null();
            let stuck = self.stuck.filter(|p| self.sticky && made(p));
            let own = self.own.filter(|_| self.mine);
            let own_large = own.map(|o| o.shown[1]).filter(|p| self.own_large && made(p));
            let deep = GeoPush { level: t.depth[x.cur].tex, ..base };
            if let Some(o) = own {
                cmd.barrier();
                let push = GeoPush { phase: own_large.is_some() as u32, ..deep };
                cmd.dispatch_px(pl.get(o.gather), &push, t.res[0], t.res[1]);
            }
            let both = self.rich && stuck.is_none();
            for r in 0..=both as usize {
                let fine = Some(self.slim_fine).filter(|_| self.fine && !self.marked && r == 0);
                let pipe = stuck.or(fine).unwrap_or(self.resolve[r][self.marked as usize]);
                cmd.dispatch_px(pl.get(pipe), &GeoPush { phase: 2 * both as u32, ..deep }, t.res[0], t.res[1]);
            }
            if x.v.land.is_some() {
                let p = self.soil.of(self.land_own, self.land).find(made).unwrap_or(self.land[0]);
                cmd.dispatch_px(pl.get(p), &base, t.res[0], t.res[1]);
            }
            if j.far.at != 0 {
                cmd.dispatch_px(pl.get(self.far.resolve), &base, t.res[0], t.res[1]);
            }
            if let Some(o) = own {
                cmd.barrier();
                indirect(cmd, o.shown[0], &base, Q_OWN);
                if let Some(large) = own_large {
                    indirect(cmd, large, &base, Q_OWN + 1);
                }
            }
        });
    }

    fn draw(&self, cmd: &Cmd, x: &Ctx, base: &GeoPush, j: &Task, again: bool) {
        let clear = (!again).then_some([0.0; 4]);
        let push = |phase| GeoPush { phase, ..*base };
        let depth = Attach { img: &x.t.depth[x.cur], clear };
        let l = &self.sieve.lists;
        cmd.render(&[Attach { img: &x.t.vis, clear }], Some(depth), |c| {
            c.bind(x.pl.get(self.geo), &push(again as u32));
            c.mesh_tasks_indirect(l, (Q_SOLID + again as u64) * QUEUE);
            c.bind(x.pl.get(self.geo_cut), &push(2 | again as u32));
            c.mesh_tasks_indirect(l, (Q_CUT + again as u64) * QUEUE);
            c.bind(x.pl.get(self.geo_patch), &push(again as u32));
            c.mesh_tasks_indirect(l, (Q_PATCH + again as u64) * QUEUE);
            if j.far.at != 0 {
                c.bind(x.pl.get(self.far.draw), &push(again as u32));
                c.mesh_tasks_indirect(l, (Q_PORTRAIT + again as u64) * QUEUE);
            }
        });
    }
}
