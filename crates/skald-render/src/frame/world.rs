//! Die Raytracing-Welt: Netze der Figuren nachführen, dann alle Dinge neu eintragen.
use super::{eye::Eye, figures::Skins};
use crate::{
    I_TERRAIN, I_WIND, Instance, MAX_INST,
    gpu_types::{InstanceGpu, rows},
    res::Resources,
};
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance};
use skald_work::gather;
use std::sync::Arc;

/// So viele Dinge trägt ein Kern am Stück ein
const GRAIN: usize = 512;
/// Ab diesem Fehler in Metern gilt ein Netz als Landschaft
const COARSE: f32 = 0.4;

pub struct World {
    tlas: Arc<Accel>,
    scratch: Buffer,
    blas_scratch: Buffer,
}
impl World {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.world(MAX_INST)?;
        Ok(Self {
            scratch: gpu.gpu_buffer("tlas scratch", tlas.scratch + 256)?,
            blas_scratch: gpu.gpu_buffer("blas scratch", 64 << 20)?,
            tlas,
        })
    }

    /// `n`: Nummer des Bildes
    pub fn record(&self, cmd: &Cmd, res: &Resources, s: &Scene, n: u64) {
        self.figures(cmd, res, s.skins, n);
        cmd.barrier();
        let all = gather(s.things.len(), GRAIN, |r, out| {
            out.extend(r.filter(|k| s.casts(res, *k)).filter_map(|k| s.entry(res, k)));
        });
        cmd.build_tlas(&self.tlas, &self.scratch, &all);
        cmd.barrier();
    }

    /// Reihum neu bauen, dazwischen nur anpassen
    fn figures(&self, cmd: &Cmd, res: &Resources, skins: &Skins, n: u64) {
        let all: Vec<_> = skins
            .iter()
            .filter(|(_, p)| p.build)
            .map(|(&s, p)| {
                let k = &res.skinned[s as usize];
                let blas = if p.near { k.near.as_ref() } else { k.far.as_ref() }.unwrap();
                let full = k.fresh || !k.built[p.near as usize] || (n as usize + s as usize * 3) % 8 == 0;
                (blas, res.skin_geo(k.mesh, !p.near, p.at), full)
            })
            .collect();
        cmd.build_dynamic(&all, &self.blas_scratch);
    }
}

/// Die Dinge eines Bildes, wie der Schritt sie braucht
pub struct Scene<'a> {
    pub eye: &'a Eye,
    pub things: &'a [Instance],
    /// Tabelle dazu, siehe `instances.rs`
    pub table: &'a [InstanceGpu],
    pub skins: &'a Skins,
}
impl Scene<'_> {
    /// Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
    fn casts(&self, res: &Resources, k: usize) -> bool {
        let i = &self.things[k];
        i.rt && i.dissolve < 0.5
            && (i.skinned.is_some()
                || res.meshes[i.mesh as usize].gpu.sphere[3] * self.table[k].scale
                    > 0.004 * (i.xform.w_axis.truncate().distance(self.eye.pos) - 4.0))
    }

    fn entry(&self, res: &Resources, k: usize) -> Option<TlasInstance> {
        let i = &self.things[k];
        let m = &res.meshes[i.mesh as usize];
        let blas = match i.skinned {
            Some(s) => {
                let k = &res.skinned[s as usize];
                if self.skins[&s].near { k.near.as_ref()?.addr } else { k.far.as_ref()?.addr }
            }
            None => m.blas.as_ref()?.addr,
        };
        // Das Strahlennetz des Geländes ist gröber als das sichtbare. Um den größten Fehler abgesenkt, ragt es
        // nirgends heraus und wirft keine falschen Schattenflecken in Mulden. Berge in der Ferne ebenso.
        let mut x = i.xform;
        if i.flags & I_TERRAIN != 0 || i.skinned.is_none() && m.info.rt_error > COARSE {
            x.w_axis.y -= m.info.rt_error;
        }
        // Durchbrochene Blätter prüft der Strahl nur in der Nähe genau
        let far = i.xform.w_axis.truncate().distance(self.eye.pos) - m.gpu.sphere[3] * self.table[k].scale > 14.0;
        // 8: steht dem Wasser im Weg, 16: Figuren, 32: hält Regen ab, 64: Gelände
        let mask =
            1 | if i.skinned.is_some() {
                16
            } else if i.flags & I_WIND == 0 {
                8 | 32
            } else {
                32
            } | if i.flags & I_TERRAIN != 0 { 64 } else { 0 };
        Some(TlasInstance::new(bytemuck::cast(rows(&x)), k as u32, mask, blas, far))
    }
}
