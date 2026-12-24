//! Der Bewuchs einer Landschaft als Feld für die Shader, für jede Kamera mit ihren eigenen Grenzen.
use super::{
    BLOCK, Soil, Sort,
    kinds::{bare, widest},
    store::{FieldGpu, KindGpu},
};
use crate::{I_WIND, View, res::Resources};
use anyhow::Result;
use bytemuck::Zeroable;
use skald_gpu::Cmd;
use std::sync::{Arc, Mutex, MutexGuard};

/// Der Bewuchs, wie ihn eine Kamera sieht
#[derive(Clone)]
pub struct Growth {
    pub soil: Arc<Mutex<Soil>>,
    pub sorts: Arc<Vec<Sort>>,
    /// Bis zu welchem Teil ihrer Sichtweite etwas steht: Gras, alles andere, und alles andere für Strahlen
    pub limit: [f32; 3],
    pub snow: f32,
    /// Anteil des Grases
    pub amount: f32,
}
impl Growth {
    pub fn soil(&self) -> MutexGuard<'_, Soil> {
        self.soil.lock().unwrap()
    }
    /// Lässt etwas davon Licht durch?
    pub(crate) fn is_clear(&self, res: &Resources) -> bool {
        let mut known = self.sorts.iter().filter_map(|s| res.mesh_ids.get(&s.model));
        known.any(|i| res.meshes[*i as usize].clear.kinds != 0)
    }
    fn kind(&self, res: &Resources, s: &Sort, sheet: &dyn Fn(u32) -> u32) -> KindGpu {
        let k = bare(res, &s.model);
        // Dünne Blätter verschwinden in groben Stufen, und große Lappen statt Laub sieht man weit
        let cards = k.mesh != u32::MAX && res.meshes[k.mesh as usize].info.cards;
        KindGpu {
            flags: k.flags | if s.wind { I_WIND } else { 0 },
            lod_bias: s.detail * if cards { 1.5 } else { 1.0 },
            far: s.far,
            limit: self.limit[!s.grass as usize],
            amount: if s.grass { self.amount } else { -1.0 },
            sheet: if s.wind && !s.grass && k.mesh != u32::MAX { sheet(k.mesh) } else { u32::MAX },
            ..k
        }
    }
    /// Das Feld für die Shader. `sheet`: Bogen mit den Bildern eines Netzes
    pub(super) fn field(
        &self,
        cmd: &Cmd,
        res: &Resources,
        v: &View,
        sheet: &dyn Fn(u32) -> u32,
    ) -> Result<Option<FieldGpu>> {
        let mut soil = self.soil();
        if soil.top == 0 {
            return Ok(None);
        }
        soil.follow(cmd, &res.gpu)?;
        let Some(card) = &soil.card else { return Ok(None) };
        let kinds: Vec<KindGpu> = self.sorts.iter().map(|s| self.kind(res, s, sheet)).collect();
        Ok(Some(FieldGpu {
            seeds: card.seeds.addr,
            blocks: card.balls.addr,
            marks: card.marks.addr,
            time: soil.clock,
            limit: [self.limit[0], self.limit[1]],
            kinds: cmd.data(&kinds),
            count: soil.top * BLOCK as u32,
            block_count: soil.top,
            snow: self.snow,
            least: v.snow_least,
            reach: widest(&kinds),
            ..Zeroable::zeroed()
        }))
    }
}
