#[derive(Debug, Default)]
pub struct Drying {
    pub data: Vec<u8>,
    pub wide: u32,
    pub high: u32,
    pub step: u32,
    pub version: u64,
}
