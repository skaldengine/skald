//! Sichtbare Dreiecke finden und zeichnen, in zwei Durchgängen mit Verdeckungsprüfung. Danach je Pixel sein Material.
use super::{Ctx, pipes::solid, pyramid::Pyramid};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Buffer, Cmd, FRAMES, Gpu, Pipe, Pipelines, gpu_location_readback, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GeoPush {
    f: u64,
    l: u64,
    chunks: u64,
    visible: u64,
    retry: u64,
    work: u64,
    hzb: u32,
    hzb_mips: u32,
    hzb_size: [u32; 2],
    phase: u32,
    work_count: u32,
    vis: u32,
    size: [u32; 2],
    dst: [u32; 5],
}

pub struct Geometry {
    reset: Pipe,
    cull_inst: Pipe,
    cull_clust: Pipe,
    cull_again: Pipe,
    geo: Pipe,
    geo_cut: Pipe,
    resolve: Pipe,
    /// Boden einer Landschaft. Entsteht erst mit der ersten
    land: Option<Pipe>,
    resolve_rich: Pipe,
    /// Ein Material hat Lack oder weitere Lagen
    pub rich: bool,
    pyramid: Pyramid,
    lists: Buffer,
    chunks: Buffer,
    visible: Buffer,
    retry: Buffer,
    stats: [Buffer; FRAMES],
}
impl Geometry {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        use vk::ShaderStageFlags as S;
        let file = "geometry.slang";
        let vis = vec![vk::Format::R32_UINT];
        Ok(Self {
            reset: pl.compute(file, "reset"),
            cull_inst: pl.compute(file, "cull_instances"),
            cull_clust: pl.compute(file, "cull_clusters"),
            cull_again: pl.compute(file, "cull_again"),
            geo: pl.add(solid("geometry", file, vec![("ms", S::MESH_EXT), ("fs", S::FRAGMENT)], vis.clone())),
            geo_cut: pl.add(solid("geometry cut", file, vec![("ms_cut", S::MESH_EXT), ("fs_cut", S::FRAGMENT)], vis)),
            resolve: pl.compute(file, "resolve"),
            land: None,
            resolve_rich: pl.compute(file, "resolve_rich"),
            rich: false,
            pyramid: Pyramid::new(pl),
            lists: gpu.gpu_buffer("lists", 128)?,
            chunks: gpu.gpu_buffer("chunks", 65536 * 8)?,
            visible: gpu.gpu_buffer("visible", 524288 * 8)?,
            retry: gpu.gpu_buffer("retry", 524288 * 8)?,
            stats: [(); FRAMES].map(|_| gpu.buffer("stats", 128, gpu_location_readback()).unwrap()),
        })
    }

    /// Gleich kommt eine Landschaft ins Bild
    pub fn want_land(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.land.is_none() {
            self.land = Some(pl.compute("land.slang", "resolve_land"));
            pl.refresh()?;
        }
        Ok(())
    }

    /// Liste der Cluster, auf die das Bild der Dreiecke zeigt: Ding und Cluster
    pub fn clusters(&self) -> &Buffer {
        &self.visible
    }

    /// Gezeichnete Cluster und Dreiecke des letzten fertigen Bildes
    pub fn counts(&self, n: u64) -> (u32, u32) {
        let s: &[u32] = bytemuck::cast_slice(&self.stats[(n % FRAMES as u64) as usize].read()[..128]);
        (s[13] + s[15], s[16])
    }

    /// `work`: siehe `work.rs`, `n`: Nummer des Bildes
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, work: &[[u32; 2]], n: u64) {
        let (pl, t, hz) = (x.pl, x.t, &x.t.hzb);
        let works = work.len() as u32;
        let base = self.push(x, if work.is_empty() { 0 } else { cmd.data(work) }, works);
        let push = |phase| GeoPush { phase, ..base };
        cmd.scope("select", |cmd| {
            cmd.sampled(&[hz]);
            cmd.dispatch(pl.get(self.reset), &push(0), [1, 1, 1]);
            cmd.barrier();
            cmd.dispatch(pl.get(self.cull_inst), &push(0), [works.min(4096), works.div_ceil(4096).max(1), 1]);
            cmd.barrier();
            cmd.dispatch_indirect(pl.get(self.cull_clust), &push(0), &self.lists, 0);
            cmd.barrier();
        });
        cmd.scope("geometry", |cmd| self.draw(cmd, x, &base, false));
        cmd.scope("recheck", |cmd| {
            self.pyramid.record(cmd, x);
            cmd.sampled(&[hz]);
            cmd.dispatch_indirect(pl.get(self.cull_again), &push(1), &self.lists, 12);
            cmd.barrier();
            self.draw(cmd, x, &base, true);
            self.pyramid.record(cmd, x);
            cmd.copy_buffer(&self.lists, 0, &self.stats[(n % FRAMES as u64) as usize], 0, 128);
        });
        cmd.scope("materials", |cmd| {
            cmd.sampled(&[&t.vis]).storage(&[&t.albedo, &t.normal[x.cur], &t.material, &t.motion, &t.emissive]);
            let pipe = if self.rich { self.resolve_rich } else { self.resolve };
            cmd.dispatch_px(pl.get(pipe), &push(0), t.res[0], t.res[1]);
            if let (Some(p), Some(_)) = (self.land, &x.v.land) {
                cmd.dispatch_px(pl.get(p), &push(0), t.res[0], t.res[1]);
            }
        });
    }

    /// Adresse der Liste gezeichneter Cluster
    pub fn visible(&self) -> u64 {
        self.visible.addr
    }

    fn push(&self, x: &Ctx, work: u64, work_count: u32) -> GeoPush {
        let (t, hz) = (x.t, &x.t.hzb);
        GeoPush {
            work,
            work_count,
            f: x.f,
            l: self.lists.addr,
            chunks: self.chunks.addr,
            visible: self.visible.addr,
            retry: self.retry.addr,
            hzb: hz.tex,
            hzb_mips: hz.mips,
            hzb_size: [hz.w(), hz.h()],
            phase: 0,
            vis: t.vis.tex,
            size: t.res,
            dst: [t.albedo.rw[0], t.normal[x.cur].rw[0], t.material.rw[0], t.motion.rw[0], t.emissive.rw[0]],
        }
    }

    /// Erst Dichtes, dann Ausgeschnittenes. `again`: zweiter Durchgang mit dem, was die Prüfung nachreicht
    fn draw(&self, cmd: &Cmd, x: &Ctx, base: &GeoPush, again: bool) {
        let clear = (!again).then_some([0.0; 4]);
        let push = |phase| GeoPush { phase, ..*base };
        let depth = Attach { img: &x.t.depth[x.cur], clear };
        cmd.render(&[Attach { img: &x.t.vis, clear }], Some(depth), |c| {
            c.bind(x.pl.get(self.geo), &push(again as u32));
            c.mesh_tasks_indirect(&self.lists, if again { 36 } else { 24 });
            c.bind(x.pl.get(self.geo_cut), &push(2 | again as u32));
            c.mesh_tasks_indirect(&self.lists, if again { 100 } else { 88 });
        });
    }
}
