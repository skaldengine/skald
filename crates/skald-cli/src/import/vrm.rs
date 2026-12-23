//! VRM sagt selbst, welcher Knoten welcher Knochen ist, egal wie er heißt. Fassung 0 und 1 und Animationen dazu.
use super::limbs::slots;
use skald_read::gltf::{Doc, index};

/// So viele Knochen nennt keine echte Datei
const MOST: usize = 4096;

/// Gelenk des gemeinsamen Skeletts, Nummer des Knotens in der Datei und Name bei VRM. Leer, wenn es kein VRM ist
pub fn bones(d: &Doc) -> Vec<(usize, usize, String)> {
    let x = &d.j["extensions"];
    let pair = |name: &str, node: &serde_json::Value| {
        let slot = slots(&[name.to_string()])[0]?;
        Some((slot, index(node)?, name.to_string()))
    };
    // Fassung 0: eine Liste aus Name und Knoten
    if let Some(list) = x["VRM"]["humanoid"]["humanBones"].as_array() {
        return list.iter().take(MOST).filter_map(|b| pair(b["bone"].as_str()?, &b["node"])).collect();
    }
    let v1 = ["VRMC_vrm", "VRMC_vrm_animation"].iter().find_map(|e| x[*e]["humanoid"]["humanBones"].as_object());
    v1.map_or(vec![], |m| m.iter().take(MOST).filter_map(|(n, b)| pair(n, &b["node"])).collect())
}

/// Was in der Datei als Federknochen steht: Nummer des Knotens, Härte und Bremsung wie in `[spring]`
pub fn soft(d: &Doc) -> Vec<(usize, [f32; 2])> {
    let x = &d.j["extensions"];
    let list = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
    let num = |v: &serde_json::Value, or: f32| v.as_f64().map_or(or, |v| v as f32);
    // Eine Härte von 1 ist dort das Übliche, 4 fast starr
    let keys =
        |stiff: f32, drag: f32| [(stiff / (stiff.max(0.0) + 1.0)).clamp(0.05, 0.95), (drag * 0.8).clamp(0.0, 1.0)];
    let mut out = vec![];
    for g in list(&x["VRM"]["secondaryAnimation"]["boneGroups"]) {
        // Der Schreibfehler gehört zum Format
        let k = keys(num(&g["stiffiness"], 1.0), num(&g["dragForce"], 0.4));
        out.extend(list(&g["bones"]).iter().filter_map(index).map(|n| (n, k)));
    }
    for s in list(&x["VRMC_springBone"]["springs"]) {
        let joints = list(&s["joints"]);
        let bone = |j: &serde_json::Value| {
            Some((index(&j["node"])?, keys(num(&j["stiffness"], 1.0), num(&j["dragForce"], 0.5))))
        };
        out.extend(joints.iter().filter_map(bone));
    }
    out.truncate(MOST);
    out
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
    #[test]
    fn springs_of_both_versions() {
        for x in [
            json!({"VRM": {"secondaryAnimation": {"boneGroups": [{"stiffiness": 1, "dragForce": 0.5, "bones": [3]}]}}}),
            json!({"VRMC_springBone": {"springs": [{"joints": [{"node": 3, "stiffness": 1.0, "dragForce": 0.5}]}]}}),
        ] {
            let j = json!({"asset": {"version": "2.0"}, "extensions": x});
            let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
            assert_eq!(soft(&d), [(3, [0.5, 0.4])]);
        }
    }
}
