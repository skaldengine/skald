//! VRM sagt selbst, welcher Knoten welcher Knochen ist, egal wie er heißt. Fassung 0 und 1 und Animationen dazu.
use super::limbs::slots;
use skald_asset::gltf::{Doc, index};

/// Gelenk des gemeinsamen Skeletts, Nummer des Knotens in der Datei und Name bei VRM. Leer, wenn es kein VRM ist
pub fn bones(d: &Doc) -> Vec<(usize, usize, String)> {
    let x = &d.j["extensions"];
    let pair = |name: &str, node: &serde_json::Value| {
        let slot = slots(&[name.to_string()])[0]?;
        Some((slot, index(node)?, name.to_string()))
    };
    // Fassung 0: eine Liste aus Name und Knoten
    if let Some(list) = x["VRM"]["humanoid"]["humanBones"].as_array() {
        return list.iter().filter_map(|b| pair(b["bone"].as_str()?, &b["node"])).collect();
    }
    let v1 = ["VRMC_vrm", "VRMC_vrm_animation"].iter().find_map(|e| x[*e]["humanoid"]["humanBones"].as_object());
    v1.map_or(vec![], |m| m.iter().filter_map(|(n, b)| pair(n, &b["node"])).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use skald_asset::motion::Human as H;
    #[test]
    fn both_versions() {
        for x in [
            json!({"VRM": {"humanoid": {"humanBones": [{"bone": "leftUpperArm", "node": 7}]}}}),
            json!({"VRMC_vrm": {"humanoid": {"humanBones": {"leftUpperArm": {"node": 7}}}}}),
        ] {
            let j = json!({"asset": {"version": "2.0"}, "extensions": x});
            let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
            assert_eq!(bones(&d), [(H::ARM[0], 7, "leftUpperArm".to_string())]);
        }
    }
}
