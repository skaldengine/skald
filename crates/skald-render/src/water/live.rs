use super::{SeaView, Train};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use half::f16;
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Cell {
    pub level: f32,
    pub flow: [f16; 2],
    pub depth: f16,
    pub churn: f16,
}
impl Cell {
    pub fn new(level: f32, flow: [f32; 2], depth: f32, churn: f32) -> Self {
        Self { level, flow: flow.map(f16::from_f32), depth: f16::from_f32(depth), churn: f16::from_f32(churn) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Cells {
    pub corner: [f32; 2],
    pub cell: f32,
    pub n: [u32; 2],
    pub list: Arc<Vec<Cell>>,
}
#[derive(Clone, Debug, Default)]
pub struct Live {
    pub lift: f32,
    pub trains: Vec<Train>,
    pub cells: Option<Cells>,
    pub area: [f32; 4],
    pub open: bool,
    pub span: [f32; 2],
    pub sea: bool,
}
impl Live {
    pub fn moves(&self) -> bool {
        self.sea || self.cells.is_some() || !self.trains.is_empty()
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Hull {
    pub pos: [f32; 3],
    pub long: f32,
    pub turn: [f32; 4],
    pub wide: f32,
    pub high: f32,
    pub bow: f32,
    pub pad: f32,
}
impl Hull {
    pub fn new(mid: Vec3, turn: Quat, size: [f32; 3], bow: f32) -> Self {
        let [long, wide, high] = size.map(|v| v * 0.5);
        Self { pos: mid.into(), long, turn: turn.to_array(), wide, high, bow, pad: 0.0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Tide {
    pub list: Vec<Live>,
    pub hulls: Vec<Hull>,
    pub eye: Option<(usize, f32)>,
    pub sea: Option<SeaView>,
}
impl Tide {
    pub fn level(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let all = self.list.iter().filter_map(|l| l.cells.as_ref()?.level(x, z));
        all.min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
    }
}
impl Cells {
    fn level(&self, x: f32, z: f32) -> Option<f32> {
        let (u, v) = ((x - self.corner[0]) / self.cell, (z - self.corner[1]) / self.cell);
        let inside = u >= 0.0 && v >= 0.0 && u < self.n[0] as f32 && v < self.n[1] as f32;
        let c = self.list.get((inside.then_some(v as usize)?) * self.n[0] as usize + u as usize)?;
        (c.depth > f16::ZERO).then_some(c.level)
    }
}
