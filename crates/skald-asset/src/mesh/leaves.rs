use super::{
    RawMesh, Vertex,
    parts::{loose, set_in, tufts},
};
use meshopt::VertexDataAdapter;

pub(super) struct Leaves {
    parts: Vec<(u32, usize)>,
    old: Vec<[f32; 3]>,
}

impl Leaves {
    pub fn new(m: &RawMesh) -> Self {
        let at = m.places();
        let count = |k: u32| Some((k, tufts(&m.on_places(k, &at), &at)?.len()));
        let parts: Vec<_> = (0..m.materials.len() as u32).filter_map(count).collect();
        let old = if parts.is_empty() { vec![] } else { m.vertices.iter().map(|v| v.pos).collect() };
        Self { parts, old }
    }

    pub fn part(self, m: &mut RawMesh) {
        if self.parts.is_empty() {
            return;
        }
        let at = m.places();
        let fixed = m.material_borders(&at);
        let mut leaf = vec![false; m.materials.len()];
        for (k, before) in self.parts {
            let now = loose(&m.on_places(k, &at), &at);
            leaf[k as usize] = now.len() * 2 > before && !set_in(&now, &at, &fixed);
        }
        let mut free = vec![true; m.vertices.len()];
        for (t, k) in m.indices.chunks_exact(3).zip(&m.tri_material) {
            t.iter().for_each(|i| free[*i as usize] &= leaf[*k as usize]);
        }
        let all = m.vertices.iter_mut().zip(self.old).zip(free);
        all.filter(|v| v.1).for_each(|((v, old), _)| v.pos = old);
    }
}

impl RawMesh {
    pub fn has_leaves(&self) -> bool {
        !Leaves::new(self).parts.is_empty()
    }
    pub(super) fn places(&self) -> Vec<u32> {
        let verts = VertexDataAdapter::new(bytemuck::cast_slice(&self.vertices), size_of::<Vertex>(), 0);
        meshopt::generate_position_remap(&verts.expect("corners start with their place"))
    }
    fn on_places(&self, material: u32, at: &[u32]) -> Vec<u32> {
        self.of_material(material).into_iter().map(|i| at[i as usize]).collect()
    }
}
