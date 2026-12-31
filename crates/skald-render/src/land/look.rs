use super::tuft::{Tuft, thickest};
use crate::{fields::Growth, res::Resources};
use bytemuck::{Pod, Zeroable};

pub const GROUNDS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct GroundLook {
    pub material: String,
    pub sides: bool,
    pub blend: f32,
    pub wet: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TurfLook {
    pub models: Vec<String>,
    pub grounds: u32,
    pub biome: usize,
    pub per_m2: f32,
    pub scale: f32,
    pub far: f32,
    pub tint: [f32; 3],
    pub paints: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LandLook {
    pub grounds: Vec<GroundLook>,
    pub turfs: Vec<TurfLook>,
    pub wood: [f32; 3],
    pub wood_from: f32,
    pub water: [f32; 3],
    pub water_from: f32,
}
impl Default for LandLook {
    fn default() -> Self {
        Self {
            grounds: vec![],
            turfs: vec![],
            wood: [0.030, 0.042, 0.016],
            wood_from: 700.0,
            water: [0.012, 0.022, 0.026],
            water_from: 1000.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LandGpu {
    ids: [u32; GROUNDS],
    ground: [[f32; 4]; GROUNDS],
    wood: [f32; 3],
    wood_from: f32,
    water: [f32; 3],
    water_from: f32,
    turf: [[f32; 4]; GROUNDS],
    leaf: [[f32; 4]; GROUNDS],
    turf_end: f32,
    pad: f32,
    paints: [u32; GROUNDS / 4],
}
impl LandGpu {
    pub fn new(l: &LandLook, res: &Resources, growth: Option<&Growth>) -> Self {
        let mut g =
            Self { wood: l.wood, wood_from: l.wood_from, water: l.water, water_from: l.water_from, ..Self::zeroed() };
        for (k, s) in l.grounds.iter().take(GROUNDS).enumerate() {
            g.ids[k] = res.material_ids.get(&s.material).copied().unwrap_or(0);
            g.ground[k] = [s.blend.clamp(0.02, 1.0), s.wet, s.sides as u8 as f32, 0.0];
        }
        g.turf_end = growth.map_or(1.0, |w| w.limit[0].max(0.01));
        let amount = growth.map_or(1.0, |w| w.amount);
        let turfs: Vec<(&TurfLook, Tuft)> =
            l.turfs.iter().filter_map(|t| Some((t, Tuft::of(&t.models, res)?.grown(t, amount)))).collect();
        for k in 0..l.grounds.len().min(GROUNDS) {
            if let Some(t) = thickest(turfs.iter().filter(|t| t.0.grounds >> k & 1 != 0)) {
                g.turf[k] = [t.color[0], t.color[1], t.color[2], t.stands];
                g.leaf[k] = [t.lies, t.sss, t.ao, t.vary];
                g.ground[k][3] = t.far;
                g.paints[k / 4] |= ((t.paints * 255.0).round() as u32) << (k % 4 * 8);
            }
        }
        g
    }
}
