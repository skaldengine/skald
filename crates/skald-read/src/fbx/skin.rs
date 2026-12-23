//! Haut: Knochen mit ihrer Grundhaltung und die Gewichte der Ecken.
use super::{Build, name};
use serde_json::{Value, json};
use ufbx::{Matrix, Mesh, SkinDeformer};

/// Gewichte je Ecke, in Gruppen zu vier
const MOST: usize = 8;

fn columns(m: &Matrix) -> [f32; 16] {
    [m.m00, m.m10, m.m20, 0.0, m.m01, m.m11, m.m21, 0.0, m.m02, m.m12, m.m22, 0.0, m.m03, m.m13, m.m23, 1.0]
        .map(|x| x as f32)
}
fn deformer(m: &Mesh) -> Option<&SkinDeformer> {
    m.skin_deformers.iter().map(|s| s.as_ref()).find(|s| s.clusters.count > 0)
}
impl Build<'_> {
    pub fn skin(&mut self, m: &Mesh) -> Option<usize> {
        let s = deformer(m)?;
        if m.skin_deformers.count > 1 {
            self.note(format!("'{}' has several skins, only the first one is taken", name(&m.element)));
        }
        let root = self.scene.root_node.element.typed_id;
        let joints: Vec<u32> =
            s.clusters.iter().map(|c| c.bone_node.as_ref().map_or(root, |b| b.element.typed_id)).collect();
        let bind: Vec<f32> = s.clusters.iter().flat_map(|c| columns(&c.geometry_to_bone)).collect();
        let bind = self.doc.add_floats(16, &bind);
        Some(self.doc.add("skins", json!({"joints": joints, "inverseBindMatrices": bind})))
    }
    /// Gewichte zu den Ecken eines Teils. Das Erste in jedem Schlüssel ist der Punkt
    pub fn weights<const N: usize>(&mut self, m: &Mesh, keys: &[[u32; N]], to: &mut Value) {
        let Some(s) = deformer(m) else { return };
        let sets = s.max_weights_per_vertex.clamp(1, MOST).div_ceil(4);
        for set in 0..sets {
            let (mut joints, mut weights) = (Vec::with_capacity(keys.len() * 4), Vec::with_capacity(keys.len() * 4));
            for k in keys {
                let v = s.vertices.get(k[0] as usize);
                // Sortiert nach Gewicht, das größte zuerst
                let own = v.and_then(|v| s.weights.get(v.weight_begin as usize..)).unwrap_or_default();
                let own = &own[..own.len().min(v.map_or(0, |v| v.num_weights as usize))];
                for i in set * 4..set * 4 + 4 {
                    let w = own.get(i).filter(|w| (w.cluster_index as usize) < s.clusters.count);
                    joints.push(w.map_or(0, |w| w.cluster_index));
                    // Ein Punkt ohne Gewicht geht mit dem ersten Knochen, statt stehen zu bleiben
                    weights.push(w.map_or(if own.is_empty() && i == 0 { 1.0 } else { 0.0 }, |w| w.weight as f32));
                }
            }
            to[format!("JOINTS_{set}")] = self.doc.add_numbers(4, &joints).into();
            to[format!("WEIGHTS_{set}")] = self.doc.add_floats(4, &weights).into();
        }
    }
}
