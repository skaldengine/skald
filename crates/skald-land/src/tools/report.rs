//! Was `skald land describe` über ein Land sagt.
use super::flat::Flat;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct Report {
    pub size: f32,
    pub lowest: Place,
    pub highest: Place,
    /// Anteile der Fläche nach Steilheit
    pub slopes: BTreeMap<&'static str, f32>,
    pub ground: BTreeMap<String, f32>,
    pub water_share: f32,
    pub rivers: Vec<RiverNote>,
    pub lakes: Vec<LakeNote>,
    pub ways: Vec<WayNote>,
    /// Pflanzen auf dem ganzen Land, geschätzt
    pub plants: BTreeMap<String, u64>,
    pub flat_places: Vec<Flat>,
    /// Stellen mit weiter Aussicht
    pub views: Vec<Place>,
    pub problems: Vec<String>,
    /// Sekunden der langsamsten Schichten, als das Land zuletzt ausgerechnet wurde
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
    /// Stellen, an denen er mehr als drei Meter auf zwölf fällt
    pub falls: Vec<Place>,
}
#[derive(Debug, Serialize)]
pub struct LakeNote {
    pub name: String,
    pub at: [f32; 2],
    pub level: f32,
    pub deepest: f32,
    /// Hektar
    pub area: f32,
}
#[derive(Debug, Serialize)]
pub struct WayNote {
    pub name: String,
    pub kind: &'static str,
    pub length: f32,
    /// Prozent
    pub steepest: f32,
    /// Radius in Metern
    pub tightest_bend: f32,
    pub climbs: f32,
    pub bridges: Vec<[f32; 2]>,
}
