//! Die Gewässer einer Szene auf der Karte: Netze der Flüsse, Karte des Wasserstands, Wasserfälle. Entsteht auf Wunsch
//! neben dem Spiel.
use super::sight::Sight;
use crate::water::{self, WaterGpu, WaterSet};
use anyhow::Result;
use bytemuck::{Zeroable, cast_slice};
use glam::Vec3;
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, Loader, vk};
use std::sync::Arc;

pub struct Bed {
    pub set: Arc<WaterSet>,
    pub list: Buffer,
    pub counts: Vec<u32>,
    pub map: Image,
    pub flow: Image,
    pub falls: Buffer,
    pub falls_n: u32,
    pub fall_list: Vec<water::Fall>,
    /// Wo jedes Gewässer liegt, um zu wissen, ob es im Blick ist
    pub sight: Vec<Sight>,
    verts: Vec<Buffer>,
}
impl Bed {
    pub fn new(l: &mut Loader, set: &Arc<WaterSet>) -> Result<Self> {
        let (mut verts, mut counts, mut list, mut sight) = (vec![], vec![], vec![], vec![]);
        for w in &set.list {
            let b = w.band();
            sight.push(Sight::new(w, &b.iter().map(|v| Vec3::from(v.pos)).collect::<Vec<_>>()));
            let at = if b.is_empty() {
                0
            } else {
                verts.push(l.buffer("river", cast_slice(&b))?);
                verts[verts.len() - 1].addr
            };
            let q = w.gpu(at, b.len());
            counts.push((q.cols - 1) * (q.rows - 1) * 6);
            list.push(q);
        }
        if list.is_empty() {
            list.push(WaterGpu::zeroed());
        }
        let dry = set.map.is_empty();
        let n = set.n.max(1) as u32;
        let level: Vec<f32> = if dry { vec![water::DRY] } else { set.map.iter().map(|v| v.y).collect() };
        let speed: Vec<[f32; 2]> = if dry { vec![[0.0; 2]] } else { set.map.iter().map(|v| [v.x, v.z]).collect() };
        let mut falls: Vec<_> = set.list.iter().flat_map(|w| w.falls()).collect();
        falls.truncate(12);
        let falls_n = falls.len() as u32;
        falls.resize(falls.len().max(1), water::Fall::zeroed());
        let map = ImageDesc::d2("water level", vk::Format::R32_SFLOAT, n, n);
        let flow = ImageDesc::d2("water speed", vk::Format::R32G32_SFLOAT, n, n);
        Ok(Self {
            map: l.image(&map, cast_slice(&level), &[0])?,
            flow: l.image(&flow, cast_slice(&speed), &[0])?,
            falls: l.buffer("falls", cast_slice(&falls))?,
            list: l.buffer("waters", cast_slice(&list))?,
            falls_n,
            fall_list: falls,
            sight,
            counts,
            verts,
            set: set.clone(),
        })
    }
    pub fn free(self, g: &Gpu) {
        self.verts.into_iter().chain([self.list, self.falls]).for_each(|b| g.destroy_buffer(b));
        [self.map, self.flow].into_iter().for_each(|i| g.destroy_image(i));
    }
}
