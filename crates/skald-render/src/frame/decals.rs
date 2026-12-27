mod cells;

use crate::{
    Decal, MAX_DECALS, MAX_ON_THING, Wipe,
    gpu_types::{DecalGpu, FrameGpu, rows},
    res::Resources,
};
use anyhow::Result;
use glam::Mat4;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance, slow};
use std::sync::Arc;

struct Room {
    tlas: Accel,
    scratch: Buffer,
    table: Buffer,
}
pub struct Decals {
    cube: Option<Accel>,
    room: Option<Room>,
    plain: Option<Plain>,
    held: Option<(Arc<Vec<Decal>>, u32)>,
    n: u32,
}
struct Plain {
    table: Buffer,
    cells: Buffer,
}
impl Room {
    fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.tlas(MAX_DECALS as u32)?;
        Ok(Self {
            scratch: gpu.gpu_buffer("decal scratch", tlas.scratch + 256)?,
            table: gpu.gpu_buffer("decals", (MAX_DECALS * size_of::<DecalGpu>()) as u64)?,
            tlas,
        })
    }
}
impl Decals {
    pub fn new(gpu: &Gpu, rays: bool) -> Result<Self> {
        let cube = if rays { Some(slow("The first structure for ray tracing", || gpu.box_blas())?) } else { None };
        Ok(Self { cube, room: None, plain: None, held: None, n: 0 })
    }
    pub fn record(&mut self, cmd: &Cmd, res: &Resources, all: &Arc<Vec<Decal>>) -> Result<()> {
        if self.held.as_ref().is_some_and(|(h, e)| Arc::ptr_eq(h, all) && *e == res.looks()) {
            return Ok(());
        }
        let list = &all[all.len().saturating_sub(MAX_DECALS)..];
        let known: Vec<_> = list.iter().filter_map(|d| Some((d, gpu(res, d)?))).collect();
        self.n = known.len() as u32;
        self.held = Some((all.clone(), res.looks()));
        if known.is_empty() {
            return Ok(());
        }
        let Some(cube) = &self.cube else {
            let places: Vec<Mat4> = known.iter().map(|k| k.0.at).collect();
            let table: Vec<_> = known.iter().map(|k| k.1).collect();
            return self.lay_plain(cmd, bytemuck::cast_slice(&table), bytemuck::cast_slice(&cells::table(&places)));
        };
        if self.room.is_none() {
            self.room = Some(Room::new(&cmd.gpu)?);
        }
        let Some(r) = &self.room else { return Ok(()) };
        let entry = |(k, (d, _)): (usize, &(&Decal, DecalGpu))| {
            TlasInstance::new(bytemuck::cast(rows(&d.at)), k as u32, 255, cube.addr, false)
        };
        let boxes: Vec<_> = known.iter().enumerate().map(entry).collect();
        cmd.barrier();
        cmd.upload(&r.table, 0, &known.iter().map(|k| k.1).collect::<Vec<_>>());
        cmd.build_tlas(&r.tlas, &r.scratch, &boxes);
        cmd.barrier();
        Ok(())
    }
    fn lay_plain(&mut self, cmd: &Cmd, table: &[u8], cells: &[u8]) -> Result<()> {
        let fits = |p: &Plain| p.table.size >= table.len() as u64 && p.cells.size >= cells.len() as u64;
        if !self.plain.as_ref().is_some_and(fits) {
            let room = |name, b: &[u8]| cmd.gpu.gpu_buffer(name, (b.len() as u64).next_power_of_two());
            self.plain = Some(Plain { table: room("decals", table)?, cells: room("decal cells", cells)? });
        }
        let Some(p) = &self.plain else { return Ok(()) };
        cmd.barrier();
        cmd.upload(&p.table, 0, table);
        cmd.upload(&p.cells, 0, cells);
        cmd.barrier();
        Ok(())
    }
    pub fn fill(&self, d: &mut FrameGpu) {
        if let Some(p) = self.plain.as_ref().filter(|_| self.n > 0) {
            (d.decals_n, d.decals, d.decal_world) = (self.n, p.table.addr, p.cells.addr);
        }
        if let Some(r) = self.room.as_ref().filter(|_| self.n > 0) {
            (d.decals_n, d.decals, d.decal_world) = (self.n, r.table.addr, r.tlas.addr);
        }
    }
}

pub fn on_thing(res: &Resources, all: &[Decal]) -> Vec<DecalGpu> {
    all[all.len().saturating_sub(MAX_ON_THING)..].iter().filter_map(|d| gpu(res, d)).collect()
}

fn wiper(d: &Decal, w: &Wipe) -> DecalGpu {
    DecalGpu {
        m: rows(&d.at.inverse()),
        uv: [w.reach[0], w.reach[1], w.swing[0], w.swing[1]],
        tint: [w.angle, w.rate, w.rest],
        material: u32::MAX,
        alpha: w.gap,
        born: f32::MAX,
        ..bytemuck::Zeroable::zeroed()
    }
}

fn gpu(res: &Resources, d: &Decal) -> Option<DecalGpu> {
    if let Some(w) = &d.wipe {
        return Some(wiper(d, w));
    }
    let (material, k) = res.decal(&d.material)?;
    let [cols, lines] = k.cells.map(|c| c.max(1));
    let cell = d.cell % (cols * lines);
    let size = [1.0 / cols as f32, 1.0 / lines as f32];
    Some(DecalGpu {
        m: rows(&d.at.inverse()),
        uv: [(cell % cols) as f32 * size[0], (cell / cols) as f32 * size[1], size[0], size[1]],
        tint: d.tint,
        material,
        alpha: d.alpha,
        color: k.color,
        normal: k.normal,
        rough: k.rough,
        metal: k.metal,
        wet: k.wet,
        glow: d.glow,
        angle: k.angle.clamp(1.0, 180.0).to_radians().cos(),
        edge: k.edge.clamp(0.0, 1.0),
        ragged: k.ragged.clamp(0.0, 1.0),
        born: d.born,
        ends: d.ends,
        fade_in: d.fade_in.max(1e-3),
        fade: d.fade.max(1e-3),
        seed: d.seed,
        own: res.own_decal(material),
    })
}
