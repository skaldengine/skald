//! Ein Rohnetz mit wenigen Dreiecken, für Figuren, die zu Tausenden herumstehen.
use super::{RawMesh, RawMorphs, Vertex};
use anyhow::Result;
use meshopt::{SimplifyOptions, VertexDataAdapter};

impl RawMesh {
    /// Auf etwa so viele Dreiecke vereinfachen. Knochen, Materialien und ihre Grenzen bleiben, Formziele nicht
    pub fn thin(&mut self, triangles: usize) -> Result<()> {
        let all = self.tri_material.len();
        if all <= triangles {
            return Ok(());
        }
        let (attrs, weight) = (self.attributes(), self.weights());
        let (mut indices, mut tri_material) = (vec![], vec![]);
        let vd = VertexDataAdapter::new(bytemuck::cast_slice(&self.vertices), size_of::<Vertex>(), 0)?;
        let place = meshopt::generate_position_remap(&vd);
        let mut border = self.material_borders(&place);
        // Die Grenze steht an einer Ecke je Ort, gesperrt sind alle dort
        border = place.iter().map(|p| border[*p as usize]).collect();
        for m in 0..self.materials.len() as u32 {
            let idx = self.of_material(m);
            // Auch was klein ist, etwa ein Auge, behält eine Form
            let want = (idx.len() as f32 * triangles as f32 / all as f32) as usize / 3 * 3;
            let less = |how| {
                let (stride, want) = (weight.len() * 4, want.max(180));
                meshopt::simplify_with_attributes_and_locks(
                    &idx,
                    &vd,
                    &attrs,
                    &weight,
                    stride,
                    &border,
                    want,
                    f32::MAX,
                    how,
                    None,
                )
            };
            let kept =
                if idx.len() <= 180 { idx.clone() } else { less(SimplifyOptions::Prune | SimplifyOptions::Permissive) };
            tri_material.extend(std::iter::repeat_n(m, kept.len() / 3));
            indices.extend(kept);
        }
        (self.indices, self.tri_material, self.morphs) = (indices, tri_material, RawMorphs::default());
        self.drop_unused();
        Ok(())
    }
    /// Ecken ohne Dreieck weglassen
    fn drop_unused(&mut self) {
        let mut at = vec![u32::MAX; self.vertices.len()];
        let mut keep = vec![];
        for i in &mut self.indices {
            let k = &mut at[*i as usize];
            if *k == u32::MAX {
                *k = keep.len() as u32;
                keep.push(*i as usize);
            }
            *i = *k;
        }
        self.vertices = keep.iter().map(|k| self.vertices[*k]).collect();
        if !self.skin.is_empty() {
            self.skin = keep.iter().map(|k| self.skin[*k]).collect();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Skin, pack_normal};
    use glam::Vec3;
    /// Kugel aus zwei Materialien, oben und unten
    fn ball(n: u32) -> RawMesh {
        let mut m = RawMesh { materials: vec!["a".into(), "b".into()], ..Default::default() };
        for y in 0..=n {
            for x in 0..=n {
                let (a, b) = (x as f32 / n as f32 * std::f32::consts::TAU, y as f32 / n as f32 * std::f32::consts::PI);
                let p = Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
                m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(p), ..Default::default() });
                m.skin.push(Skin { joints: [0; 4], weights: [255, 0, 0, 0] });
            }
        }
        for y in 0..n {
            for x in 0..n {
                let i = y * (n + 1) + x;
                m.indices.extend([i, i + n + 1, i + n + 2, i, i + n + 2, i + 1]);
                m.tri_material.extend([(y * 2 / n); 2]);
            }
        }
        m
    }
    #[test]
    fn few_triangles_keep_the_shape() {
        let mut m = ball(96);
        m.thin(900).unwrap();
        let n = m.tri_material.len();
        assert!((400..1400).contains(&n), "{n} triangles");
        assert_eq!(m.indices.len(), n * 3);
        assert_eq!(m.skin.len(), m.vertices.len());
        assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
        assert!(m.tri_material.contains(&0) && m.tri_material.contains(&1));
        let mid = |t: &[u32]| t.iter().map(|i| Vec3::from(m.vertices[*i as usize].pos)).sum::<Vec3>().length() / 3.0;
        assert!(m.indices.chunks_exact(3).all(|t| mid(t) > 0.9), "the surface stays where it was");
    }
}
