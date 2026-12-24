//! VRM: glTF mit einer Beschreibung der Figur dazu. Hier steht, welcher Knoten welcher Knochen ist, egal wie er heißt.
//! Fassung 0 und 1 und Animationen dazu. Gesicht, lose Knochen und Bedingungen des Urhebers haben ihre eigenen Dateien.
mod face;
mod loose;
mod meta;
mod moods;
#[cfg(test)]
mod tests;

pub use face::{Face, face};
pub use loose::soft;
pub use meta::{Terms, terms};

use super::limbs::slots;
use serde_json::Value;
use skald_read::gltf::{Doc, index};

/// So viele Einträge hat keine echte Liste
const MOST: usize = 4096;

/// Ist die Datei eine Figur in VRM? Fassung 0 oder 1
pub fn is(d: &Doc) -> bool {
    let x = &d.j["extensions"];
    x["VRM"].is_object() || x["VRMC_vrm"].is_object()
}
fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten().take(MOST)
}
/// Name bei VRM und Nummer des Knotens in der Datei. Leer, wenn es kein VRM ist
fn named(d: &Doc) -> Vec<(String, usize)> {
    let x = &d.j["extensions"];
    // Fassung 0: eine Liste aus Name und Knoten
    let old = &x["VRM"]["humanoid"]["humanBones"];
    if old.is_array() {
        return list(old).filter_map(|b| Some((b["bone"].as_str()?.to_string(), index(&b["node"])?))).collect();
    }
    let new = ["VRMC_vrm", "VRMC_vrm_animation"].iter().find_map(|e| x[*e]["humanoid"]["humanBones"].as_object());
    let new = new.into_iter().flatten().take(MOST);
    new.filter_map(|(n, b)| Some((n.clone(), index(&b["node"])?))).collect()
}
/// Gelenk des gemeinsamen Skeletts, Nummer des Knotens in der Datei und Name bei VRM. Leer, wenn es kein VRM ist
pub fn bones(d: &Doc) -> Vec<(usize, usize, String)> {
    let slot = |(name, node): (String, usize)| Some((slots(std::slice::from_ref(&name))[0]?, node, name));
    named(d).into_iter().filter_map(slot).collect()
}
/// Knoten des linken und rechten Auges
fn eyes(d: &Doc) -> [Option<usize>; 2] {
    let all = named(d);
    ["leftEye", "rightEye"].map(|e| all.iter().find(|n| n.0 == e).map(|n| n.1))
}
