//! Aufkleber: ihre Tabelle und die Raytracing-Welt aus Quadern, in der die Shader sie finden. Gebaut wird nur, wenn sich
//! etwas geändert hat.
use crate::{
    Decal, MAX_DECALS, MAX_ON_THING,
    gpu_types::{DecalGpu, FrameGpu, rows},
    res::Resources,
};
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance};
use std::sync::Arc;

pub struct Decals {
    cube: Accel,
    tlas: Arc<Accel>,
    scratch: Buffer,
    table: Buffer,
    /// Stand, der auf der Karte liegt
    held: Option<(Arc<Vec<Decal>>, u32)>,
    n: u32,
}
impl Decals {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.world(2, MAX_DECALS as u32)?;
        Ok(Self {
            cube: gpu.box_blas()?,
            scratch: gpu.gpu_buffer("decal scratch", tlas.scratch + 256)?,
            table: gpu.gpu_buffer("decals", (MAX_DECALS * size_of::<DecalGpu>()) as u64)?,
            tlas,
            held: None,
            n: 0,
        })
    }
    /// Vor allen Schritten des Bildes
    pub fn record(&mut self, cmd: &Cmd, res: &Resources, all: &Arc<Vec<Decal>>) {
        // Teilt noch jemand diese Welt, kann inzwischen anderes darin stehen
        let own = Arc::strong_count(&self.tlas) == 2;
        if self.held.as_ref().is_some_and(|(h, e)| own && Arc::ptr_eq(h, all) && *e == res.looks()) {
            return;
        }
        // Zu viele: die ältesten weichen
        let list = &all[all.len().saturating_sub(MAX_DECALS)..];
        let known: Vec<_> = list.iter().filter_map(|d| Some((d, gpu(res, d)?))).collect();
        self.n = known.len() as u32;
        self.held = Some((all.clone(), res.looks()));
        if known.is_empty() {
            return;
        }
        let entry = |(k, (d, _)): (usize, &(&Decal, DecalGpu))| {
            TlasInstance::new(bytemuck::cast(rows(&d.at)), k as u32, 255, self.cube.addr, false)
        };
        let boxes: Vec<_> = known.iter().enumerate().map(entry).collect();
        cmd.barrier();
        cmd.upload(&self.table, 0, &known.iter().map(|k| k.1).collect::<Vec<_>>());
        cmd.build_tlas(&self.tlas, &self.scratch, &boxes);
        cmd.barrier();
    }
    pub fn fill(&self, d: &mut FrameGpu) {
        (d.decals_n, d.decals) = (self.n, self.table.addr);
    }
}

/// Aufkleber, die an einem Ding haften: Adresse und Anzahl
pub fn on_thing(cmd: &Cmd, res: &Resources, all: Option<&Arc<Vec<Decal>>>) -> (u64, u32) {
    let Some(all) = all.filter(|a| !a.is_empty()) else { return (0, 0) };
    let list: Vec<_> = all[all.len().saturating_sub(MAX_ON_THING)..].iter().filter_map(|d| gpu(res, d)).collect();
    if list.is_empty() { (0, 0) } else { (cmd.data(&list), list.len() as u32) }
}

fn gpu(res: &Resources, d: &Decal) -> Option<DecalGpu> {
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
        pad: 0,
    })
}
