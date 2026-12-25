use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Point,
    Spot,
    Rect,
    Disc,
    Tube,
    Mesh,
}

pub const KEYED: u16 = 1 << 11;

#[derive(Clone, Debug)]
pub struct Lamp {
    pub id: u64,
    pub shape: Shape,
    pub pos: Vec3,
    pub dir: Vec3,
    pub side: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub range: f32,
    pub cone: Option<[f32; 2]>,
    pub size: [f32; 2],
    pub picture: String,
    pub channels: u16,
    pub both: bool,
    pub shadow: bool,
    pub visible: bool,
    pub gap: f32,
    pub fog: f32,
    pub mesh: Option<(u32, Mat4)>,
}
impl Default for Lamp {
    fn default() -> Self {
        Self {
            id: 0,
            shape: Shape::Point,
            pos: Vec3::ZERO,
            dir: Vec3::NEG_Y,
            side: Vec3::X,
            color: Vec3::ONE,
            radius: 0.15,
            range: 18.0,
            cone: None,
            size: [1.0; 2],
            picture: String::new(),
            channels: u8::MAX as u16,
            both: false,
            shadow: true,
            visible: false,
            gap: 0.0,
            fog: 1.0,
            mesh: None,
        }
    }
}
