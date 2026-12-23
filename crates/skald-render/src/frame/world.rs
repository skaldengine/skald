//! Die Raytracing-Welt: Netze der Figuren nachführen, dann alle Dinge neu eintragen.
use super::{eye::Eye, figures::Skins};
use crate::{
    I_TERRAIN, I_WIND, Instance, MAX_INST,
    gpu_types::{InstanceGpu, rows},
    res::Resources,
    view::{I_CLEAR, I_GLASS},
};
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance};
use std::sync::Arc;

/// Ab diesem Fehler in Metern gilt ein Netz als Landschaft
const COARSE: f32 = 0.4;

pub struct World {
    tlas: Arc<Accel>,
    /// Nur das Durchsichtige: So kostet die Frage, was das Licht unterwegs einfärbt, fast nichts
    clear: Accel,
    clear_scratch: Buffer,
    scratch: Buffer,
    blas_scratch: Buffer,
}
/// So viele durchsichtige Dinge passen in die eigene Welt
const MAX_CLEAR: usize = 4096;

impl World {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let tlas = gpu.world(MAX_INST)?;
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

    /// `n`: Nummer des Bildes
    pub fn record(&self, cmd: &Cmd, res: &Resources, s: &Scene, n: u64) {
        self.figures(cmd, res, s.skins, n);
        cmd.barrier();
        let all: Vec<_> = (0..s.things.len()).filter(|k| s.casts(res, *k)).filter_map(|k| s.entry(res, k)).collect();
        cmd.build_tlas(&self.tlas, &self.scratch, &all);
        if s.table.iter().any(|t| t.flags & I_GLASS != 0) {
            let ids = (0..s.things.len()).filter(|k| s.table[*k].flags & I_GLASS != 0 && s.casts(res, *k));
            let glass: Vec<_> = ids.filter_map(|k| s.pane(res, k)).take(MAX_CLEAR).collect();
            cmd.build_tlas(&self.clear, &self.clear_scratch, &glass);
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
        // Durchsichtiges zeichnen Strahlen auch dann, wenn es keinen Schatten wirft oder gerade vergeht
        let clear = self.table[k].flags & I_GLASS != 0;
        (i.rt && i.dissolve < 0.5 || clear && i.dissolve < 1.0)
            && (i.skinned.is_some()
                || res.meshes[i.mesh as usize].gpu.sphere[3] * self.table[k].scale
                    > 0.004 * (i.xform.w_axis.truncate().distance(self.eye.pos) - 4.0))
    }

    fn blas(&self, res: &Resources, i: &Instance) -> Option<u64> {
        Some(match i.skinned {
            Some(s) => {
                let k = &res.skinned[s as usize];
                if self.skins.get(&s)?.near { k.near.as_ref()?.addr } else { k.far.as_ref()?.addr }
            }
            None => res.meshes[i.mesh as usize].blas.as_ref()?.addr,
        })
    }

    /// Eintrag in der Welt des Durchsichtigen. Die Maske sagt, welche Arten daran vorkommen. 128: wirft keinen Schatten
    fn pane(&self, res: &Resources, k: usize) -> Option<TlasInstance> {
        let i = &self.things[k];
        let g = &self.table[k];
        let mask = if i.rt { (g.flags >> 8 & 7) as u8 } else { 128 };
        let t = TlasInstance::new(bytemuck::cast(rows(&i.xform)), k as u32, mask, self.blas(res, i)?, false);
        Some(if g.flags & I_CLEAR == 0 { t.open() } else { t })
    }

    fn entry(&self, res: &Resources, k: usize) -> Option<TlasInstance> {
        let i = &self.things[k];
        let m = &res.meshes[i.mesh as usize];
        let blas = self.blas(res, i)?;
        let clear = self.table[k].flags & (I_GLASS | I_CLEAR);
        // 128: nur für Strahlen durch Glas. Das hält auch Regen ab, ein Schleier nicht
        if clear & I_CLEAR != 0 || clear != 0 && !(i.rt && i.dissolve < 0.5) {
            let mask = if i.rt && self.table[k].flags >> 8 & 3 != 0 { 128 | 32 } else { 128 };
            return Some(TlasInstance::new(bytemuck::cast(rows(&i.xform)), k as u32, mask, blas, false));
        }
        // Das Strahlennetz des Geländes ist gröber als das sichtbare. Um den größten Fehler abgesenkt, ragt es
        // nirgends heraus und wirft keine falschen Schattenflecken in Mulden. Berge in der Ferne ebenso.
        let mut x = i.xform;
        if i.flags & I_TERRAIN != 0 || i.skinned.is_none() && m.info.rt_error > COARSE {
            x.w_axis.y -= m.info.rt_error;
        }
        // Durchbrochene Blätter prüft der Strahl nur in der Nähe genau
        let far = i.xform.w_axis.truncate().distance(self.eye.pos) - m.gpu.sphere[3] * self.table[k].scale > 14.0;
        // 8: steht dem Wasser im Weg, 16: Figuren, 32: hält Regen ab, 64: Gelände, 128: etwas daran ist durchsichtig
        let mask =
            1 | if i.skinned.is_some() {
                16
            } else if i.flags & I_WIND == 0 {
                8 | 32
            } else {
                32
            } | if i.flags & I_TERRAIN != 0 { 64 } else { 0 };
        let x = bytemuck::cast(rows(&x));
        Some(match clear {
            0 => TlasInstance::new(x, k as u32, mask, blas, far),
            _ => TlasInstance::new(x, k as u32, mask | 128, blas, false).open(),
        })
    }
}
