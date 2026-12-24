//! Die Raytracing-Welt: Netze der Figuren nachführen, dann alle Dinge neu eintragen.
use super::{
    figures::Skins,
    rays::{MAX_CLEAR, MAX_RAYS, Rays},
};
use crate::res::Resources;
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu};
use std::sync::Arc;

/// Das Netz der Figur `s` für die Strahlen, fein oder grob
fn mesh(res: &Resources, s: u32, near: bool) -> &Accel {
    let k = &res.skinned[s as usize];
    let found = if near { &k.near } else { &k.far };
    found.as_ref().unwrap()
}

pub struct World {
    tlas: Arc<Accel>,
    /// Nur das Durchsichtige: So kostet die Frage, was das Licht unterwegs einfärbt, fast nichts
    clear: Accel,
    clear_scratch: Buffer,
    scratch: Buffer,
    blas_scratch: Buffer,
}

impl World {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.world(MAX_RAYS as u32)?;
        let clear = gpu.tlas(MAX_CLEAR as u32)?;
        Ok(Self {
            clear_scratch: gpu.gpu_buffer("glass scratch", clear.scratch + 256)?,
            clear,
            scratch: gpu.gpu_buffer("tlas scratch", tlas.scratch + 256)?,
            blas_scratch: gpu.gpu_buffer("blas scratch", 64 << 20)?,
            tlas,
        })
    }

    /// Adresse der Welt des Durchsichtigen
    pub fn clear(&self) -> u64 {
        self.clear.addr
    }

    /// Zwischenspeicher so groß, wie ihn das größte Netz dieses Bildes braucht. Fast immer reicht der erste
    pub fn make_room(&mut self, gpu: &Gpu, res: &Resources, skins: &Skins) -> Result<()> {
        let most = skins.iter().filter(|(_, p)| p.build).map(|(&s, p)| mesh(res, s, p.near).scratch).max();
        let need = most.unwrap_or(0) + 256;
        if self.blas_scratch.size < need {
            self.blas_scratch = gpu.gpu_buffer("blas scratch", need)?;
        }
        Ok(())
    }

    /// `all`: Einträge aller Dinge, siehe `rays.rs`. `n`: Nummer des Bildes
    pub fn record(&self, cmd: &Cmd, res: &Resources, skins: &Skins, all: &Rays, n: u64) {
        self.figures(cmd, res, skins, n);
        cmd.barrier();
        cmd.build_world(&self.tlas, &self.scratch, &all.all);
        if !all.clear.is_empty() {
            cmd.build_tlas(&self.clear, &self.clear_scratch, &all.clear);
        }
        cmd.barrier();
    }

    /// Reihum neu bauen, dazwischen nur anpassen
    fn figures(&self, cmd: &Cmd, res: &Resources, skins: &Skins, n: u64) {
        let all: Vec<_> = skins
            .iter()
            .filter(|(_, p)| p.build)
            .map(|(&s, p)| {
                let k = &res.skinned[s as usize];
                let full = k.fresh || !k.built[p.near as usize] || (n as usize + s as usize * 3) % 8 == 0;
                (mesh(res, s, p.near), res.skin_geo(k.mesh, !p.near, p.at), full)
            })
            .collect();
        cmd.build_dynamic(&all, &self.blas_scratch);
    }
}
