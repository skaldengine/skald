//! Sichtbare Dreiecke finden und zeichnen, in zwei Durchgängen mit Verdeckungsprüfung. Danach je Pixel sein Material.
use super::{
    Ctx, GEOMETRY_ORDER,
    pipes::{land_own, own, solid, stuck},
    portraits::{Far, Pipes},
    pyramid::Pyramid,
    sieve::*,
};
use crate::fields::FieldSet;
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
    dst: [u32; 5],
}
/// Gruppen nebeneinander, danach beginnt die nächste Zeile
const WIDE: u32 = 256;

/// Was es in diesem Bild zu prüfen gibt
pub struct Task {
    /// Dinge vorn in der Instanztabelle
    pub things: u32,
    /// Erste freie Zeile dahinter und wie viele es sind
    pub rows: [u32; 2],
    /// Tiefster Baum aller Netze
    pub depth: u32,
    pub fields: FieldSet,
    /// Bilder ferner Bäume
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
    /// Ausgeschnittenes von vorn nach hinten: Anfang jedes Fachs, dann der Platz jedes Clusters
    order: [Pipe; 2],
    again: Pipe,
    gather: Pipe,
    geo: Pipe,
    geo_cut: Pipe,
    dice: Pipe,
    geo_patch: Pipe,
    /// Alles andere: je Schalter `rich` und `marked` ein eigener
    resolve: [[Pipe; 2]; 2],
    /// Boden einer Landschaft: nackt und mit Aufklebern. Gebaut werden sie erst, wenn ein Spiel sie braucht
    land: [Pipe; 2],
    /// Derselbe mit Shadern des Spiels, wenn es welche mitbringt
    land_own: Option<Pipe>,
    /// Welcher davon in diesem Bild dran ist, 2 ist der mit Shadern des Spiels
    pub soil: usize,
    /// Dinge mit einem Shader des Spiels. Gibt es nur, wenn es einen mitbringt
    own: Option<[Pipe; 3]>,
    pub own_large: bool, // davon die große Fassung
    pub mine: bool,      // so ein Ding steht in diesem Bild
    /// Für Aufkleber mit einem Shader des Spiels, statt `resolve`
    stuck: Option<Pipe>,
    pub sticky: bool, // so ein Aufkleber klebt in diesem Bild
    /// Ein Material hat Lack oder weitere Lagen
    pub rich: bool,
    pub marked: bool, // es gibt Aufkleber oder einen Übergang zum Boden
    /// Ferne Bäume als Bilder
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
            land: ["resolve_land", "resolve_land_stuck"].map(|e| pl.later(PipeDesc::compute("land.slang", e))),
            land_own: land_own(pl),
            soil: 0,
            rich: false,
            marked: false,
            own: own(pl),
            own_large: false,
            mine: false,
            stuck: stuck(pl),
            sticky: false,
            far: Pipes::new(pl),
            pyramid: Pyramid::new(pl),
            sieve: Sieve::new(gpu)?,
        })
    }

    /// Gleich kommt eine Landschaft ins Bild. `stuck`: Dieses Spiel hat Aufkleber oder malt Straßen, `own`: ein Boden hat einen eigenen
    /// Shader. Alles auf einmal, damit der erste Blutfleck nicht stockt
    pub fn want_land(&mut self, pl: &mut Pipelines, stuck: bool, own: bool) -> Result<()> {
        if own && self.land_own.is_none() {
            self.land_own = land_own(pl);
        }
        let all = [Some(self.land[0]), Some(self.land[1]).filter(|_| stuck), self.land_own.filter(|_| own)];
        pl.wake(all.into_iter().flatten())
    }

    /// Der große Durchgang für Materialien, und beide mit Aufklebern
    pub fn rare(&self, marked: bool, rich: bool) -> impl Iterator<Item = Pipe> + use<> {
        let [[_, stuck], [large, both]] = self.resolve;
        [(marked, stuck), (rich, large), (marked && rich, both)].into_iter().filter(|p| p.0).map(|p| p.1)
    }
    /// Was sonst erst entsteht, wenn es zu sehen ist: Aufkleber mit einem Shader des Spiels, große Fassung, Böden
    pub fn sleepers(&self, land: bool, r: super::Rare) -> impl Iterator<Item = Pipe> + use<> {
        let large = self.own.filter(|_| r.own_rich || r.decals || r.contact);
        let rest = [self.stuck.filter(|_| r.decals), large.map(|o| o[2])];
        let ground = [Some(self.land[0]), Some(self.land[1]), self.land_own].into_iter().filter(move |_| land);
        ground.chain(rest).flatten()
    }
    /// Das Spiel hat inzwischen eigene Shader bekommen. `large`: Es braucht die große Fassung
    pub fn want_own(&mut self, pl: &mut Pipelines, large: bool) -> Result<()> {
        if self.own.is_none() {
            self.own = own(pl);
            if self.own.is_some() {
                pl.refresh()?;
            }
        }
        pl.wake(self.own.filter(|_| large).map(|o| o[2]).into_iter())
    }

    /// Das Spiel hat Aufkleber mit eigenem Shader
    pub fn want_stuck(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.stuck.is_none() {
            self.stuck = stuck(pl);
        }
        pl.wake(self.stuck.into_iter())
    }

    /// Liste der Cluster, auf die das Bild der Dreiecke zeigt: Ding und Cluster, dahinter die Teile von Reliefs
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
            dst: [t.albedo.rw[0], t.normal[x.cur].rw[0], t.material.rw[0], t.motion.rw[0], t.emissive.rw[0]],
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
        cmd.scope("materials", |cmd| {
            cmd.sampled(&[&t.vis]).storage(&[&t.albedo, &t.normal[x.cur], &t.material, &t.motion, &t.emissive]);
            let made = |p: &Pipe| pl.get(*p) != vk::Pipeline::null();
            let stuck = self.stuck.filter(|p| self.sticky && made(p));
            let own = self.own.filter(|_| self.mine);
            if let Some([list, ..]) = own {
                cmd.barrier();
                cmd.dispatch_px(pl.get(list), &base, t.res[0], t.res[1]);
            }
            // Der größere Durchgang rechnet nur, was ihn braucht, und der kleinere lässt es aus (SPLIT)
            let both = self.rich && stuck.is_none();
            for r in 0..=both as usize {
                let pipe = stuck.unwrap_or(self.resolve[r][self.marked as usize]);
                cmd.dispatch_px(pl.get(pipe), &GeoPush { phase: 2 * both as u32, ..base }, t.res[0], t.res[1]);
            }
            if x.v.land.is_some() {
                let p = if self.soil == 2 { self.land_own } else { self.land.get(self.soil).copied() };
                // Noch nicht gebaut: dann eben nackt
                let p = p.filter(made).unwrap_or(self.land[0]);
                cmd.dispatch_px(pl.get(p), &base, t.res[0], t.res[1]);
            }
            if j.far.at != 0 {
                cmd.dispatch_px(pl.get(self.far.resolve), &base, t.res[0], t.res[1]);
            }
            if let Some(p) = own {
                cmd.barrier();
                indirect(cmd, p[1 + (self.own_large && made(&p[2])) as usize], &base, Q_OWN);
            }
        });
    }

    /// Erst Dichtes, dann Ausgeschnittenes. `again`: zweiter Durchgang mit dem, was die Prüfung nachreicht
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
