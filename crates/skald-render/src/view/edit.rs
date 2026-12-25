use std::collections::HashMap;

pub const MARK_SELECTED: u32 = 1;
pub const MARK_PRIMARY: u32 = 2;
pub const MARK_HOVER: u32 = 4;
pub const MARK_AGENT: u32 = 8;

#[derive(Clone, Default, Debug)]
pub struct EditView {
    pub marks: HashMap<u32, u32>,
    pub grid: Option<Grid>,
    pub pick: Option<Pick>,
}
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub axis: u32,
    pub at: f32,
    pub cell: f32,
    pub strength: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    pub tag: u32,
    pub from: [f32; 2],
    pub to: [f32; 2],
}
#[derive(Clone, Default, Debug)]
pub struct Picked {
    pub tag: u32,
    pub id: Option<u32>,
    pub at: Option<(glam::Vec3, glam::Vec3)>,
    pub ids: Vec<u32>,
}
