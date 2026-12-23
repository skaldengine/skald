//! Formziele: Jeder Regler einer Form wird zu einem Ziel mit Verschiebungen für alle Punkte.
use super::{Build, name, three};
use crate::gltf::limits::SHAPES;
use serde_json::{Value, json};
use ufbx::{BlendShape, Mesh};

/// Verschiebungen je Punkt des Netzes
pub struct Target {
    pub name: String,
    pos: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
}
/// Offene Liste von Punkten in eine volle verwandeln. Die Datei darf Punkte nennen, die es nicht gibt
fn spread(s: &BlendShape, moves: &[ufbx::Vec3], points: usize) -> Vec<[f32; 3]> {
    let mut o = vec![[0.0; 3]; if moves.is_empty() { 0 } else { points }];
    for (i, (v, d)) in s.offset_vertices.iter().zip(moves).enumerate() {
        let k = s.offset_weights.get(i).map_or(1.0, |w| *w as f32);
        if let Some(o) = o.get_mut(*v as usize) {
            *o = three(d).map(|x| if x.is_finite() { x * k } else { 0.0 });
        }
    }
    o
}
impl Build<'_> {
    pub fn shapes(&mut self, m: &Mesh) -> Vec<Target> {
        let mut out: Vec<Target> = vec![];
        for c in m.blend_deformers.iter().flat_map(|d| d.channels.iter()) {
            let last = c.keyframes.iter().next_back().map(|k| k.shape.as_ref());
            let Some(s) = c.target_shape.as_ref().map(|s| s.as_ref()).or(last) else { continue };
            // "blendShape1.smile": Der Regler heißt hinter dem Punkt
            let own = [&c.element, &s.element].map(|e| e.name.rsplit('.').next().unwrap_or_default().to_string());
            let own = own.into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| format!("morph{}", out.len()));
            if out.len() == SHAPES {
                self.note(format!("'{}' has more than {SHAPES} shapes, the rest is left out", name(&m.element)));
                break;
            }
            let points = m.num_vertices;
            let (pos, normal) = (spread(s, &s.position_offsets, points), spread(s, &s.normal_offsets, points));
            if c.keyframes.count > 1 {
                self.note(format!("Shape '{own}' has steps in between, only its last one is taken"));
            }
            out.push(Target { name: own, pos, normal });
        }
        out
    }
    /// Ein Ziel für die Ecken eines Teils
    pub fn target<const N: usize>(&mut self, t: &Target, keys: &[[u32; N]]) -> Value {
        let of = |v: &[[f32; 3]]| -> Vec<f32> {
            keys.iter().flat_map(|k| v.get(k[0] as usize).copied().unwrap_or_default()).collect()
        };
        let mut j = json!({"POSITION": self.doc.add_floats(3, &of(&t.pos))});
        if !t.normal.is_empty() {
            j["NORMAL"] = self.doc.add_floats(3, &of(&t.normal)).into();
        }
        j
    }
}
