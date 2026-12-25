use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct VolumeTex {
    pub first: u32,
    pub frames: u32,
    pub wide: f32,
    pub lo: [f32; 3],
    pub size: [f32; 3],
    pub pace: f32,
    pub rise: f32,
    pub gas: bool,
}
#[derive(Clone, Debug)]
pub struct FireView {
    pub pos: Vec3,
    pub scale: f32,
    pub heat: f32,
    pub stretch: [f32; 2],
    pub taper: f32,
    pub lean: [f32; 2],
    pub tint: [f32; 3],
    pub volume: String,
}
#[derive(Clone, Debug)]
pub struct VolumeView {
    pub file: String,
    pub pos: Vec3,
    pub height: f32,
    pub yaw: f32,
    pub lean: [f32; 2],
    pub part: f32,
    pub loops: bool,
    pub heat: f32,
    pub density: f32,
    pub color: [f32; 3],
    pub tint: [f32; 3],
}
