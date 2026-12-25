use std::collections::BTreeMap;

#[derive(Default)]
pub struct Calls {
    pub talk: Option<i32>,
    pub since: f32,
    pub able: bool,
    pub records: bool,
    pub said: Vec<(u16, Vec<u8>)>,
    pub heard: Vec<Call>,
    pub own: f32,
    pub loud: BTreeMap<usize, f32>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub seat: usize,
    pub n: u16,
    pub data: Vec<u8>,
    pub from: Option<u32>,
    pub range: f32,
}
