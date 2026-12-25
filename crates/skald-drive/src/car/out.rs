use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelOut {
    pub touching: bool,
    pub at: Vec3,
    pub normal: Vec3,
    pub load: f32,
    pub most: f32,
    pub slip: f32,
    pub angle: f32,
    pub slide: f32,
    pub flow: Vec3,
    pub surface: u8,
    pub wet: f32,
    pub float: f32,
    pub who: u32,
    pub force: Vec3,
    pub kick: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Scrape {
    pub at: Vec3,
    pub normal: Vec3,
    pub vel: Vec3,
    pub force: f32,
    pub surface: u8,
}
#[derive(Clone, Debug, Default)]
pub struct Out {
    pub wheels: [WheelOut; 4],
    pub scrape: Option<Scrape>,
    pub hit: f32,
    pub g: Vec3,
    pub load: f32,
    pub throttle: f32,
    pub brake: f32,
    pub abs: f32,
    pub traction: f32,
    pub align: f32,
    pub shifted: bool,
    pub cut: bool,
    pub blow: bool,
    pub mended: bool,
}
impl Out {
    pub(super) fn begin(&mut self) {
        let wheels = self.wheels.map(|w| WheelOut { surface: w.surface, ..Default::default() });
        *self = Self { wheels, throttle: self.throttle, ..Default::default() };
    }
}
