#[derive(Clone, Copy, Debug, Default)]
pub struct FigureCost {
    pub clock: skald_work::Clock,
    pub frames: u32,
    pub walk: f64,
    pub pose: f64,
    pub posed: u32,
    pub all: u32,
}
