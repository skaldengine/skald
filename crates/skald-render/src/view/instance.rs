use super::Decal;
use glam::{Mat4, Vec3};
use std::{collections::BTreeMap, sync::Arc};

pub const I_TERRAIN: u32 = 1;
pub const I_LEAKS: u32 = 2;
pub const I_WIND: u32 = 4;
pub(crate) const I_CUT: u32 = 8;
pub(crate) const I_HOLES: u32 = 16;
pub const I_LAMP: u32 = 32;
pub(crate) const I_GLASS: u32 = 128;
pub(crate) const I_CLEAR: u32 = 64;
pub(crate) const DECALS_AT: u32 = 16;
pub(crate) const I_STRETCHED: u32 = 1 << 23;
pub(crate) const I_LAND: u32 = 1 << 24;
pub const I_UNSEEN: u32 = 1 << 25;
pub const I_HELD: u32 = 1 << 26;
pub(crate) const I_OWN: u32 = 1 << 27;
pub(crate) const I_MOVED: u32 = 1 << 28;
pub(crate) const I_PIERCED: u32 = 1 << 29;
pub(crate) const I_STICKER: u32 = 1 << 30;
pub const I_SHEER: u32 = 1 << 31;
pub const MAX_INST: u32 = 32768;

pub(crate) fn stretched(x: &Mat4) -> u32 {
    let [x, y, z] = [x.x_axis, x.y_axis, x.z_axis].map(|a| a.truncate().length());
    if x.min(y).min(z) < x.max(y).max(z) * 0.99 { I_STRETCHED } else { 0 }
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub id: u32,
    pub mesh: u32,
    pub xform: Mat4,
    pub prev: Mat4,
    pub skinned: Option<u32>,
    pub flags: u32,
    pub snow: f32,
    pub glow: f32,
    pub variation: f32,
    pub tint: [f32; 4],
    pub lod_bias: f32,
    pub dissolve: f32,
    pub wet: [f32; 2],
    pub dirt: [f32; 4],
    pub rt: bool,
    pub rt_detail: f32,
    pub origin: Option<(Vec3, f32)>,
    pub body: Vec<Vec3>,
    pub channels: u16,
    pub mark: u8,
    pub scars: u32,
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    pub shade: Option<Arc<crate::Shade>>,
    pub decals: Option<Arc<Vec<Decal>>>,
}
impl Instance {
    pub fn is_marked(&self) -> bool {
        self.decals.as_ref().is_some_and(|d| d.iter().any(Decal::is_mark))
    }
    pub fn new(mesh: u32, xform: Mat4) -> Self {
        Self {
            id: 0,
            mesh,
            xform,
            prev: xform,
            skinned: None,
            flags: 0,
            snow: 0.0,
            glow: 1.0,
            variation: 0.5,
            tint: [1.0, 1.0, 1.0, 0.0],
            lod_bias: 1.0,
            dissolve: 0.0,
            wet: [0.0; 2],
            dirt: [0.0; 4],
            rt: true,
            rt_detail: 1.0,
            origin: None,
            body: vec![],
            channels: 1,
            mark: 0,
            scars: 0,
            paint: None,
            shade: None,
            decals: None,
        }
    }
    pub(crate) fn spot(&self, cam: Vec3) -> Option<(Vec3, f32)> {
        let (p, s) = self.origin?;
        let near = |a: &Vec3, b: &Vec3| a.distance_squared(cam).total_cmp(&b.distance_squared(cam));
        Some((self.body.iter().copied().min_by(near).unwrap_or(p), s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    #[test]
    fn only_what_is_scaled_unevenly_is_stretched() {
        for k in 0..200 {
            let turn = Quat::from_euler(glam::EulerRot::XYZ, k as f32, k as f32 * 0.7, k as f32 * 1.3);
            let made = |s| stretched(&Mat4::from_scale_rotation_translation(s, turn, Vec3::splat(900.0)));
            assert_eq!(made(Vec3::splat(0.01 + k as f32)), 0);
            assert_eq!(made(Vec3::new(1.0, 1.05, 1.0)), I_STRETCHED);
        }
        assert_eq!(stretched(&Mat4::from_scale(Vec3::new(-2.0, 2.0, 2.0))), 0);
    }
}
