//! Aussehen eines Landes: welche Böden es gibt und was in der Ferne die Pflanzen und das Wasser ersetzt.
use crate::res::Resources;
use bytemuck::{Pod, Zeroable};

/// So viele Böden trägt eine Ecke
pub const GROUNDS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct GroundLook {
    /// Name in der Materialtabelle
    pub material: String,
    /// Von allen Seiten statt nur von oben
    pub sides: bool,
    pub blend: f32,
    pub wet: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LandLook {
    pub grounds: Vec<GroundLook>,
    /// Farbe eines fernen Waldes und ab wo er die Bäume ersetzt
    pub wood: [f32; 3],
    pub wood_from: f32,
    /// Farbe fernen Wassers und ab wo es das richtige ersetzt
    pub water: [f32; 3],
    pub water_from: f32,
}
impl Default for LandLook {
    fn default() -> Self {
        Self {
            grounds: vec![],
            wood: [0.030, 0.042, 0.016],
            wood_from: 700.0,
            water: [0.012, 0.022, 0.026],
            water_from: 1000.0,
        }
    }
}

/// Gegenstück: `LandLook` in shaders/land_types.slang. Steht dort, wo andere Dinge ihre Materialliste haben, deshalb
/// beginnt es mit den Nummern der Materialien
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LandGpu {
    ids: [u32; GROUNDS],
    /// Übergang, Nässe, von allen Seiten, frei
    ground: [[f32; 4]; GROUNDS],
    wood: [f32; 3],
    wood_from: f32,
    water: [f32; 3],
    water_from: f32,
}
impl LandGpu {
    pub fn new(l: &LandLook, res: &Resources) -> Self {
        let mut g = Self {
            wood: l.wood,
            wood_from: l.wood_from,
            water: l.water,
            water_from: l.water_from,
            ..Self::zeroed()
        };
        for (k, s) in l.grounds.iter().take(GROUNDS).enumerate() {
            g.ids[k] = res.material_ids.get(&s.material).copied().unwrap_or(0);
            g.ground[k] = [s.blend.clamp(0.02, 1.0), s.wet, s.sides as u8 as f32, 0.0];
        }
        g
    }
}
