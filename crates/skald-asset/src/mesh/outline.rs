//! Ein Modell so grob, wie es aus der Ferne reicht. Anders als die Stufen eines fertigen Netzes bleibt hier von jedem
//! Material ein eigenes, loses Netz: Die Fernsicht einer Zone färbt danach jedes Dreieck einzeln, siehe `outlook`.
use super::{RawMesh, Vertex, foliage::fewer, parts::tufts};
use anyhow::Result;
use meshopt::{SimplifyOptions, VertexDataAdapter};

/// Ein Halm soll so viel größer sein als der erlaubte Fehler: Dünner zählt er einzeln nicht mehr
const BLADE: f32 = 3.0;

impl RawMesh {
    /// Höchstens `error` Meter daneben, und was kleiner ist, fehlt. `cards`: je Material, ob die Textur seinen Umriss
    /// ausschneidet
    pub fn outline(&self, error: f32, cards: &[bool]) -> Result<Self> {
        let mut out = Self { materials: self.materials.clone(), ..Default::default() };
        for m in 0..self.materials.len() as u32 {
            let (verts, idx) = self.only(m);
            if idx.is_empty() {
                continue;
            }
            let vd = VertexDataAdapter::new(bytemuck::cast_slice(&verts), size_of::<Vertex>(), 0)?;
            let cut = cards.get(m as usize) == Some(&true);
            let (verts, idx) = match tufts(&idx, &meshopt::generate_position_remap(&vd)) {
                Some(parts) => fewer(&parts, &verts, cut, error * BLADE),
                None => {
                    let how = SimplifyOptions::ErrorAbsolute | SimplifyOptions::Prune | SimplifyOptions::Permissive;
                    let less = meshopt::simplify(&idx, &vd, 0, error, how, None);
                    (verts, less)
                }
            };
            let first = out.vertices.len() as u32;
            out.tri_material.extend(std::iter::repeat_n(m, idx.len() / 3));
            out.indices.extend(idx.iter().map(|i| i + first));
            out.vertices.extend(verts);
        }
        Ok(out)
    }
    /// Die Dreiecke eines Materials mit nur ihren Ecken
    fn only(&self, m: u32) -> (Vec<Vertex>, Vec<u32>) {
        let (mut at, mut verts, mut idx) = (vec![u32::MAX; self.vertices.len()], vec![], self.of_material(m));
        for i in &mut idx {
            let k = &mut at[*i as usize];
            if *k == u32::MAX {
                *k = verts.len() as u32;
                verts.push(self.vertices[*i as usize]);
            }
            *i = *k;
        }
        (verts, idx)
    }
}
