mod course;
mod far;
mod level;
mod live;
mod sea;
mod shore;
mod sim;
mod spectrum;
mod swell;

pub use course::{COLS, Fall, WRow};
pub use level::{DRY, WaterSet};
pub use live::{Cell, Cells, Hull, Live, Tide};
pub use sea::{Bin, SEA_EDGE, SEA_SIZE, Sea, SeaDesc, SeaKept, SeaView, Shelf, Trail, ground as sea_ground};
pub use shore::Shore;
pub use sim::{Edge, SimDesc, SpringDesc};
pub use spectrum::{PATCH, WAVE_N, spectrum};
pub use swell::{Swell, SwellDesc, TRAINS, Train};

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WaterDesc {
    pub name: String,
    pub path: Vec<[f32; 4]>,
    pub pos: Vec3,
    pub size: [f32; 2],
    pub flow: f32,
    pub waves: f32,
    pub clear: f32,
    pub color: [f32; 3],
    pub foam: f32,
    pub shader: String,
    pub values: crate::Shade,
    pub rain: f32,
    pub volume: f32,
    pub sim: Option<SimDesc>,
    pub swell: Option<SwellDesc>,
    pub sea: Option<SeaDesc>,
    pub springs: Vec<SpringDesc>,
    pub fill: Vec<Vec3>,
    pub top: Option<f32>,
    pub bottom: Option<f32>,
    pub far: f32,
    #[serde(skip)]
    pub shore: Option<Arc<Shore>>,
    #[serde(skip)]
    pub begin: f32,
    #[serde(skip)]
    pub land: bool,
}
impl Default for WaterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            path: vec![],
            pos: Vec3::ZERO,
            size: [0.0; 2],
            flow: 1.0,
            waves: 0.4,
            clear: 4.0,
            color: [0.035, 0.12, 0.10],
            foam: 1.0,
            shader: String::new(),
            values: crate::Shade::new(),
            rain: 0.0,
            volume: 0.0,
            sim: None,
            swell: None,
            sea: None,
            springs: vec![],
            fill: vec![],
            top: None,
            bottom: None,
            far: 0.0,
            shore: None,
            begin: 0.0,
            land: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WaterGpu {
    pub line: u64,
    pub cols: u32,
    pub rows: u32,
    pub pos: [f32; 3],
    pub waves: f32,
    pub size: [f32; 2],
    pub clear: f32,
    pub foam: f32,
    pub color: [f32; 3],
    pub murk: f32,
    pub absorb: [f32; 3],
    pub speed: f32,
    pub rain: f32,
    pub bound: f32,
}
pub const GRID: u32 = 200;

impl WaterDesc {
    pub fn gpu(&self, line: u64, rows: usize) -> WaterGpu {
        let k = 1.6 / self.clear.max(0.05);
        let river = line != 0;
        WaterGpu {
            line,
            cols: if river { COLS as u32 } else { GRID },
            rows: if river { rows as u32 } else { GRID },
            pos: self.pos.into(),
            waves: self.waves,
            size: self.size,
            clear: self.clear,
            foam: self.foam,
            color: self.color,
            murk: 0.9 / self.clear.max(0.05),
            absorb: [k * 1.0, k * 0.34, k * 0.38],
            speed: self.flow,
            rain: self.rain,
            bound: self.shore.is_some() as u8 as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rivers_fall_and_have_a_level() {
        let w = WaterDesc {
            path: vec![[0.0, 8.0, -20.0, 4.0], [0.0, 8.0, -10.0, 4.0], [0.0, 0.0, -9.0, 4.0], [0.0, 0.0, 10.0, 6.0]],
            flow: 2.0,
            ..Default::default()
        };
        let b = w.rows();
        assert!(b.iter().any(|v| v.steep > 0.9) && b.windows(2).all(|v| v[1].pos[1] <= v[0].pos[1] + 1e-4));
        let middle = |r: &WRow| (r.vert(0).pos[0] + r.vert(COLS - 1).pos[0]) * 0.5;
        assert!(b.iter().all(|r| middle(r).abs() < 1e-4 && r.vert(COLS - 1).edge == -r.vert(0).edge));
        let s =
            WaterSet::new(&[w, WaterDesc { pos: Vec3::new(30.0, 2.0, 0.0), size: [10.0, 10.0], ..Default::default() }]);
        assert!((s.at(0.0, -15.0).unwrap().y - 8.0).abs() < 0.05);
        let v = s.at(1.0, 5.0).unwrap();
        assert!(v.y.abs() < 0.05 && v.z > 1.5);
        assert_eq!(s.at(30.0, 3.0).unwrap().y, 2.0);
        assert!(s.at(18.0, 0.0).is_none());
    }
}
