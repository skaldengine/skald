use super::sight::Sight;
use crate::water::{self, WaterGpu, WaterSet};
use anyhow::Result;
use bytemuck::{Zeroable, cast_slice};
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, Loader, vk};
use std::sync::Arc;

pub struct Bed {
    pub set: Arc<WaterSet>,
    pub list: Buffer,
    pub map: Image,
    pub flow: Image,
    pub falls: Buffer,
    pub falls_n: u32,
    pub fall_list: Vec<water::Fall>,
    pub sight: Vec<Sight>,
    lines: Vec<Buffer>,
}
impl Bed {
    pub fn new(l: &mut Loader, set: &Arc<WaterSet>) -> Result<Self> {
        let (mut lines, mut list, mut sight) = (vec![], vec![], vec![]);
        for w in &set.list {
            let rows = w.rows();
            sight.push(Sight::new(w, &rows));
            if !rows.is_empty() {
                lines.push(l.buffer("river", cast_slice(&rows))?);
            }
            let at = lines.last().filter(|_| !rows.is_empty()).map_or(0, |b| b.addr);
            list.push(w.gpu(at, rows.len()));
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
            lines,
            set: set.clone(),
        })
    }
    pub fn free(self, g: &Gpu) {
        self.lines.into_iter().chain([self.list, self.falls]).for_each(|b| g.destroy_buffer(b));
        [self.map, self.flow].into_iter().for_each(|i| g.destroy_image(i));
    }
}
