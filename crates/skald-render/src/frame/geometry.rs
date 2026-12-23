//! Sichtbare Dreiecke finden und zeichnen, in zwei Durchgängen mit Verdeckungsprüfung. Danach je Pixel sein Material.
use super::{Ctx, pipes::solid, pyramid::Pyramid, sieve::*};
use crate::fields::FieldSet;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Buffer, Cmd, Gpu, Pipe, Pipelines, vk};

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
}

fn own(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_resolve.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "resolve_own"))
}

pub struct Geometry {
    reset: Pipe,
    things: Pipe,
    blocks: Pipe,
    seeds: Pipe,
    seeds_late: Pipe,
    nodes: Pipe,
    late: Pipe,
    clusters: Pipe,
    again: Pipe,
    gather: Pipe,
    geo: Pipe,
    geo_cut: Pipe,
    dice: Pipe,
    geo_patch: Pipe,
    resolve: Pipe,
    /// Boden einer Landschaft: nackt, mit Aufklebern, mit Shadern des Spiels. Jeder entsteht erst, wenn ihn ein Bild
    /// braucht oder brauchen könnte
    land: [Option<Pipe>; 3],
    /// Welcher davon in diesem Bild dran ist
    pub soil: usize,
    resolve_rich: Pipe,
    /// Dinge mit einem Shader des Spiels. Gibt es nur, wenn es einen mitbringt
    own: Option<Pipe>,
    /// So ein Ding steht in diesem Bild
    pub mine: bool,
    /// Ein Material hat Lack oder weitere Lagen
    pub rich: bool,
    pyramid: Pyramid,
    pub sieve: Sieve,
}
impl Geometry {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        use vk::ShaderStageFlags as S;
        let file = "geometry.slang";
        let vis = vec![vk::Format::R32_UINT];
        Ok(Self {
            reset: pl.compute(file, "reset"),
            things: pl.compute(file, "cull_things"),
            blocks: pl.compute(file, "cull_blocks"),
            seeds: pl.compute(file, "cull_seeds"),
            seeds_late: pl.compute(file, "cull_seeds_late"),
            nodes: pl.compute(file, "cull_nodes"),
            late: pl.compute(file, "cull_late"),
            clusters: pl.compute(file, "cull_clusters"),
            again: pl.compute(file, "cull_again"),
            gather: pl.compute(file, "gather"),
            geo: pl.add(solid("geometry", file, vec![("ms", S::MESH_EXT), ("fs", S::FRAGMENT)], vis.clone())),
            geo_cut: pl.add(solid(
                "geometry cut",
                file,
                vec![("ms_cut", S::MESH_EXT), ("fs_cut", S::FRAGMENT)],
                vis.clone(),
            )),
            dice: pl.compute(file, "dice"),
            geo_patch: pl.add(solid(
                "geometry relief",
                file,
                vec![("ms_patch", S::MESH_EXT), ("fs_patch", S::FRAGMENT)],
                vis,
            )),
            resolve: pl.compute(file, "resolve"),
            land: [None; 3],
            soil: 0,
            resolve_rich: pl.compute(file, "resolve_rich"),
            rich: false,
            own: own(pl),
            mine: false,
            pyramid: Pyramid::new(pl),
            sieve: Sieve::new(gpu)?,
        })
    }

    /// Gleich kommt eine Landschaft ins Bild. `stuck`: Dieses Spiel hat Aufkleber, `own`: ein Boden hat einen eigenen
    /// Shader. Alles auf einmal, damit der erste Blutfleck nicht stockt
    pub fn want_land(&mut self, pl: &mut Pipelines, stuck: bool, own: bool) -> Result<()> {
        let mine = "own_land.slang";
        let all = [
            (true, "land.slang", "resolve_land"),
            (stuck, "land.slang", "resolve_land_stuck"),
            (own && pl.own().made.contains_key(mine), mine, "resolve_land_own"),
        ];
        let mut new = false;
        for (have, (want, file, entry)) in self.land.iter_mut().zip(all) {
            if want && have.is_none() {
                *have = Some(pl.compute(file, entry));
                new = true;
            }
        }
        if new { pl.refresh().map(drop) } else { Ok(()) }
    }

    /// Das Spiel hat inzwischen eigene Shader bekommen
    pub fn want_own(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.own.is_none() {
            self.own = own(pl);
            if self.own.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }

    /// Liste der Cluster, auf die das Bild der Dreiecke zeigt: Ding und Cluster, dahinter die Teile von Reliefs
    pub fn clusters(&self) -> &Buffer {
        &self.sieve.visible
    }
    /// Ihre Adresse
    pub fn visible(&self) -> u64 {
        self.sieve.visible.addr
    }

    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, j: &Task, n: u64) {
        let (pl, t, hz, s) = (x.pl, x.t, &x.t.hzb, &self.sieve);
        let base = GeoPush {
            f: x.f,
            w: cmd.data(&[s.gpu(x, n, j.fields.at, j.rows)]),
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
            cmd.barrier();
        });
        cmd.scope("geometry", |cmd| self.draw(cmd, x, &base, false));
        cmd.scope("recheck", |cmd| {
            let second = GeoPush { phase: 1, ..base };
            self.pyramid.record(cmd, x);
            cmd.sampled(&[hz]);
            indirect(cmd, self.things, &second, Q_LATE_THINGS);
            indirect(cmd, self.late, &second, Q_LATE_NODES);
            if j.fields.at != 0 {
                indirect(cmd, self.seeds_late, &second, Q_LATE_SEEDS);
            }
            cmd.barrier();
            descend(cmd, 1);
            indirect(cmd, self.clusters, &second, Q_CLUSTERS + 1);
            indirect(cmd, self.again, &second, Q_RETRY);
            cmd.barrier();
            indirect(cmd, self.dice, &second, Q_DICE + 1);
            cmd.barrier();
            self.draw(cmd, x, &base, true);
            self.pyramid.record(cmd, x);
            indirect(cmd, self.gather, &base, Q_PAGES);
            cmd.copy_buffer(&s.lists, 0, s.stats(n), 0, s.lists.size);
        });
        cmd.scope("materials", |cmd| {
            cmd.sampled(&[&t.vis]).storage(&[&t.albedo, &t.normal[x.cur], &t.material, &t.motion, &t.emissive]);
            let pipe = if self.rich { self.resolve_rich } else { self.resolve };
            cmd.dispatch_px(pl.get(pipe), &base, t.res[0], t.res[1]);
            if let (Some(p), Some(_)) = (self.land[self.soil].or(self.land[0]), &x.v.land) {
                cmd.dispatch_px(pl.get(p), &base, t.res[0], t.res[1]);
            }
            if let Some(p) = self.own.filter(|_| self.mine) {
                cmd.dispatch_px(pl.get(p), &base, t.res[0], t.res[1]);
            }
        });
    }

    /// Erst Dichtes, dann Ausgeschnittenes. `again`: zweiter Durchgang mit dem, was die Prüfung nachreicht
    fn draw(&self, cmd: &Cmd, x: &Ctx, base: &GeoPush, again: bool) {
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
        });
    }
}
