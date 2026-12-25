use super::flat::Flat;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct Report {
    pub size: f32,
    pub lowest: Place,
    pub highest: Place,
    pub slopes: BTreeMap<&'static str, f32>,
    pub ground: BTreeMap<String, f32>,
    pub water_share: f32,
    pub rivers: Vec<RiverNote>,
    pub lakes: Vec<LakeNote>,
    pub ways: Vec<WayNote>,
    pub plants: BTreeMap<String, u64>,
    pub flat_places: Vec<Flat>,
    pub views: Vec<Place>,
    pub problems: Vec<String>,
    pub took: BTreeMap<String, f32>,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Place {
    pub at: [f32; 2],
    pub height: f32,
}
#[derive(Debug, Serialize)]
pub struct RiverNote {
    pub name: String,
    pub length: f32,
    pub from: Place,
    pub to: Place,
    pub falls: Vec<Place>,
}
#[derive(Debug, Serialize)]
pub struct LakeNote {
    pub name: String,
    pub at: [f32; 2],
    pub level: f32,
    pub deepest: f32,
    pub area: f32,
}
#[derive(Debug, Serialize)]
pub struct WayNote {
    pub name: String,
    pub kind: &'static str,
    pub length: f32,
    pub steepest: f32,
    pub tightest_bend: f32,
    pub climbs: f32,
    pub bridges: Vec<[f32; 2]>,
}
