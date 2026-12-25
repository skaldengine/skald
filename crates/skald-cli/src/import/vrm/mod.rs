mod face;
mod loose;
mod meta;
mod moods;
#[cfg(test)]
mod tests;

pub use face::face;
pub use loose::soft;
pub use meta::{Terms, terms};

use super::limbs::slots;
use serde_json::Value;
use skald_read::gltf::{Doc, index};

const MOST: usize = 4096;

pub fn is(d: &Doc) -> bool {
    let x = &d.j["extensions"];
    x["VRM"].is_object() || x["VRMC_vrm"].is_object()
}
fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten().take(MOST)
}
fn named(d: &Doc) -> Vec<(String, usize)> {
    let x = &d.j["extensions"];
    let old = &x["VRM"]["humanoid"]["humanBones"];
    if old.is_array() {
        return list(old).filter_map(|b| Some((b["bone"].as_str()?.to_string(), index(&b["node"])?))).collect();
    }
    let new = ["VRMC_vrm", "VRMC_vrm_animation"].iter().find_map(|e| x[*e]["humanoid"]["humanBones"].as_object());
    let new = new.into_iter().flatten().take(MOST);
    new.filter_map(|(n, b)| Some((n.clone(), index(&b["node"])?))).collect()
}
pub fn bones(d: &Doc) -> Vec<(usize, usize, String)> {
    let slot = |(name, node): (String, usize)| Some((slots(std::slice::from_ref(&name))[0]?, node, name));
    named(d).into_iter().filter_map(slot).collect()
}
fn eyes(d: &Doc) -> [Option<usize>; 2] {
    let all = named(d);
    ["leftEye", "rightEye"].map(|e| all.iter().find(|n| n.0 == e).map(|n| n.1))
}
