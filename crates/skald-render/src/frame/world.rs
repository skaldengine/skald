//! Die Raytracing-Welt: Netze der Figuren nachführen, dann alle Dinge neu eintragen.
use super::{figures::Skins, rays::MAX_RAYS};
use crate::res::Resources;
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance};

pub struct World {
    tlas: Accel,
    scratch: Buffer,
    blas_scratch: Buffer,
}
impl World {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.tlas(MAX_RAYS as u32)?;
        gpu.bind_tlas(0, &tlas);
        Ok(Self {
            scratch: gpu.gpu_buffer("tlas scratch", tlas.scratch + 256)?,
            blas_scratch: gpu.gpu_buffer("blas scratch", 64 << 20)?,
            tlas,
        })
    }

    /// `all`: Einträge aller Dinge, siehe `rays.rs`. `n`: Nummer des Bildes
    pub fn record(&self, cmd: &Cmd, res: &Resources, skins: &Skins, all: &[TlasInstance], n: u64) {
        self.figures(cmd, res, skins, n);
        cmd.barrier();
        cmd.build_tlas(&self.tlas, &self.scratch, all);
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
