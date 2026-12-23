//! Ein Teil der Datei als eigene Datei, zum Beispiel eine Figur aus einer ganzen Szene.
use super::{Doc, index};
use glam::Mat4;
use serde_json::{Value, json};
use std::collections::HashSet;

impl Doc {
    /// Nur diese Netze (`keep`) und nur die Animation dieser Knoten (`moving`), beides in der Zählung der Datei. `top`
    /// liegt über allem. Zahlen und Bilder teilen sich beide Dateien
    pub fn only(&self, keep: &HashSet<usize>, moving: &HashSet<usize>, top: Mat4) -> Self {
        let mut j = self.j.clone();
        let mut skins = HashSet::new();
        for (i, n) in j["nodes"].as_array_mut().into_iter().flatten().enumerate() {
            let Some(n) = n.as_object_mut() else { continue };
            n.remove("camera");
            if let Some(x) = n.get_mut("extensions").and_then(Value::as_object_mut) {
                x.remove("KHR_lights_punctual");
            }
            if keep.contains(&i) {
                skins.extend(n.get("skin").and_then(index));
            } else {
                n.remove("mesh");
                n.remove("skin");
            }
        }
        for (i, s) in j["skins"].as_array_mut().into_iter().flatten().enumerate() {
            if let Some(s) = s.as_object_mut().filter(|_| !skins.contains(&i)) {
                s.insert("joints".into(), json!([]));
            }
        }
        if let Some(all) = j["animations"].as_array_mut() {
            for a in all.iter_mut() {
                if let Some(c) = a.get_mut("channels").and_then(Value::as_array_mut) {
                    c.retain(|c| index(&c["target"]["node"]).is_some_and(|n| moving.contains(&n)));
                }
            }
            all.retain(|a| a["channels"].as_array().is_some_and(|c| !c.is_empty()));
        }
        let mut d = Self {
            j,
            buffers: self.buffers.clone(),
            dir: self.dir.clone(),
            scene: None,
            made: self.made.clone(),
            folders: self.folders.clone(),
            notes: Default::default(),
        };
        let root = d.add("nodes", json!({"matrix": top.to_cols_array(), "children": self.roots()}));
        (d.j["scenes"], d.j["scene"]) = (json!([{"nodes": [root]}]), 0.into());
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn a_part_stands_where_it_should() {
        let to = |n: usize| json!({"target": {"node": n, "path": "translation"}, "sampler": 0});
        let j = json!({"asset": {"version": "2.0"}, "skins": [{"joints": [2]}, {"joints": [0]}],
            "meshes": [{"primitives": []}], "scenes": [{"nodes": [0]}, {"nodes": [1]}], "scene": 1, "nodes": [
                {"mesh": 0}, {"translation": [3, 0, 0], "children": [2, 3]}, {"name": "Hips"},
                {"mesh": 0, "skin": 0}],
            "animations": [7, {"channels": [to(0)]}, {"name": "walk", "channels": [to(0), to(2)]}]});
        let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
        let p = d.only(&[3].into(), &[1, 2].into(), Mat4::from_translation(Vec3::X * -3.0));
        let n = p.nodes();
        assert_eq!(n.iter().filter(|n| n.mesh.is_some()).map(|n| n.index).collect::<Vec<_>>(), [3]);
        assert!(n[2].global.w_axis.truncate().length() < 1e-5 && n[2].name == "Hips");
        assert_eq!((p.list("animations").len(), p.list("animations")[0]["channels"].as_array().unwrap().len()), (1, 1));
        assert!(p.list("skins")[1]["joints"].as_array().unwrap().is_empty());
        assert_eq!(d.nodes()[1].index, 2, "the file itself stays as it is");
    }
}
