use super::{
    MESH_VERSION, Mesh, MeshInfo, RawMesh, Vertex,
    foliage::{Sort, foliage},
    hierarchy::{Care, Surface, hierarchy},
    holes::open_edges,
    parts::{limbs, part_size, set_in, tufts},
    ray::add_ray_meshes,
    shrink::{prune, sort_by_need},
    unpack_normal,
};
use anyhow::{Result, bail};
use glam::Vec3;
use meshopt::VertexDataAdapter;

const ATTRS: usize = 7;
const FOLD: f32 = 0.07;
const MORPHS: usize = 6;
const LIMB: f32 = 0.02;

struct Bounds {
    min: Vec3,
    max: Vec3,
    center: Vec3,
    radius: f32,
}
impl Bounds {
    fn of(verts: &[Vertex]) -> Self {
        let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
        for v in verts {
            min = min.min(v.pos.into());
            max = max.max(v.pos.into());
        }
        let center = (min + max) * 0.5;
        let radius = verts.iter().map(|v| Vec3::from(v.pos).distance(center)).fold(0.0, f32::max);
        Self { min, max, center, radius }
    }
}

impl RawMesh {
    pub fn cook(self, cut: &[String], fur: &[String]) -> Result<Mesh> {
        self.cook_with(cut, fur, &[])
    }
    pub fn cook_with(mut self, cut: &[String], fur: &[String], stickers: &[String]) -> Result<Mesh> {
        if self.skin.is_empty() && self.morphs.targets.is_empty() && !self.materials.iter().any(|m| cut.contains(m)) {
            self.join_corners();
        }
        self.clean();
        if self.indices.is_empty() {
            bail!("the mesh contains no triangles");
        }
        let bounds = Bounds::of(&self.vertices);
        let cover = self.cover(bounds.max - bounds.min);
        let (attrs, weight) = self.surface();
        let mut out =
            Mesh { vertices: self.vertices.clone(), skin: std::mem::take(&mut self.skin), ..Default::default() };
        let morph = out.take_morphs(&mut self);

        let loose = self.solids(cut, stickers, &attrs, &weight, &mut out)?;
        let floor = if loose.is_empty() { 14_000 } else { 2_000 };
        let hair: Vec<u32> = loose.iter().map(|l| l.1).filter(|m| fur.contains(&self.materials[*m as usize])).collect();
        let strands: Vec<u32> = loose.iter().map(|l| l.1).collect();
        out.cut = self.materials.iter().map(|m| cut.contains(m)).collect();
        out.airy = (0..self.materials.len() as u32).map(|m| hair.contains(&m)).collect();
        let leaves: Vec<bool> = (0..).zip(&out.cut).map(|(m, cut)| *cut || strands.contains(&m)).collect();
        if self.tri_material.iter().filter(|m| leaves[**m as usize]).count() * 3 > self.tri_material.len() {
            out.leaves = leaves;
        }
        for (parts, m) in loose {
            let cards = cut.contains(&self.materials[m as usize]);
            out.info.cards |= cards;
            let sort = if cards {
                Sort::Cards
            } else if hair.contains(&m) {
                Sort::Hair
            } else {
                Sort::Blades
            };
            foliage(parts, m, sort, &mut out);
        }
        prune(&mut out, 1.5e-4);

        let (mut rt_error, mut rt_far, mut need) = (0.0, 0, vec![]);
        if !out.skin.is_empty() {
            let total = self.tri_material.iter().filter(|m| !hair.contains(m)).count();
            let cards = out.cut.clone();
            (rt_error, rt_far) = add_ray_meshes(&mut out, bounds.radius, total, floor, &hair, &cards, &strands);
            need = sort_by_need(&mut out, rt_far as usize, !hair.is_empty());
        }
        out.info = MeshInfo {
            version: MESH_VERSION,
            materials: self.materials,
            center: bounds.center,
            radius: bounds.radius,
            min: bounds.min,
            max: bounds.max,
            bones: self.bones,
            source_tris: self.tri_material.len(),
            rt_error,
            rt_far,
            need,
            cover,
            morph,
            cards: out.info.cards,
            ground: false,
        };
        Ok(out)
    }

    fn solids(
        &self,
        cut: &[String],
        stickers: &[String],
        attrs: &[f32],
        weight: &[f32],
        out: &mut Mesh,
    ) -> Result<Vec<(Vec<Vec<u32>>, u32)>> {
        let vd = VertexDataAdapter::new(bytemuck::cast_slice(&self.vertices), size_of::<Vertex>(), 0)?;
        let pos_id = meshopt::generate_position_remap(&vd);
        let fixed = self.material_borders(&pos_id);
        let mut loose = vec![];
        let leafy = self.materials.iter().any(|m| cut.contains(m) && !stickers.contains(m)) && out.skin.is_empty();
        let whole = Bounds::of(&self.vertices);
        let least = whole.min.distance(whole.max) * 0.5 * LIMB;
        let open = if leafy || !out.skin.is_empty() { vec![] } else { open_edges(&self.indices, &pos_id) };
        for m in 0..self.materials.len() as u32 {
            let idx = self.of_material(m);
            if idx.is_empty() {
                continue;
            }
            let sticks = stickers.contains(&self.materials[m as usize]);
            let leafy = leafy && !sticks;
            let panes = |p: &Vec<Vec<u32>>| !leafy && out.skin.is_empty() && set_in(p, &pos_id, &fixed);
            if let Some(parts) = tufts(&idx, &pos_id).filter(|p| !sticks && !panes(p)) {
                loose.push((parts, m));
                continue;
            }
            let wood = if leafy { limbs(&idx, &self.vertices, &pos_id, least) } else { None };
            let sets = wood.map_or_else(|| vec![(idx, false)], |[l, s]| vec![(l, true), (s, false)]);
            for (idx, limb) in sets.into_iter().filter(|s| !s.0.is_empty()) {
                let size = if leafy { part_size(&idx, &self.vertices, &pos_id) } else { f32::MAX };
                let thin = if leafy { (size * 0.1 / 0.35).clamp(0.06, 1.0) } else { 1.0 };
                let weight: Vec<f32> =
                    weight.iter().enumerate().map(|(k, w)| if k < 5 { w * thin } else { *w }).collect();
                let first = out.clusters.len();
                let surface = Surface {
                    verts: &self.vertices,
                    vd: &vd,
                    attrs,
                    weight: &weight,
                    pos_id: &pos_id,
                    fixed: &fixed,
                    open: &open,
                };
                let thick = limb || !leafy && !sticks;
                hierarchy(&idx, m, &surface, Care { thick, turned: true, rods: !sticks, sticks }, out);
                if leafy && !limb {
                    let less = if size < 1.5 { 0.2 } else { 0.5 };
                    for c in &mut out.clusters[first..] {
                        c.lod_error *= less;
                        c.parent_error = if c.parent_error < f32::MAX { c.parent_error * less } else { f32::MAX };
                    }
                }
            }
        }
        Ok(loose)
    }

    pub(super) fn of_material(&self, m: u32) -> Vec<u32> {
        self.indices
            .chunks_exact(3)
            .zip(&self.tri_material)
            .filter(|(_, k)| **k == m)
            .flat_map(|(t, _)| t.iter().copied())
            .collect()
    }

    pub(super) fn material_borders(&self, pos_id: &[u32]) -> Vec<bool> {
        let mut owner = vec![u32::MAX; self.vertices.len()];
        let mut fixed = vec![false; self.vertices.len()];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            for i in t {
                let p = pos_id[*i as usize] as usize;
                if owner[p] == u32::MAX {
                    owner[p] = *m;
                } else if owner[p] != *m {
                    fixed[p] = true;
                }
            }
        }
        fixed
    }

    fn surface(&self) -> (Vec<f32>, Vec<f32>) {
        let (attrs, weight) = (self.attributes(), self.weights().to_vec());
        if self.morphs.targets.is_empty() {
            return (attrs, weight);
        }
        let more = self.morphs.features::<MORPHS>();
        let all = attrs.chunks_exact(ATTRS).zip(&more).flat_map(|(a, m)| a.iter().chain(m).copied()).collect();
        (all, [weight, vec![0.5; MORPHS]].concat())
    }

    pub(super) fn attributes(&self) -> Vec<f32> {
        let bone = |i: usize| -> [f32; 2] {
            let Some(s) = self.skin.get(i) else { return [0.0; 2] };
            (0..4).fold([0.0; 2], |a, k| {
                let (t, w) = (s.joints[k] as f32 * 2.399, s.weights[k] as f32 / 255.0);
                [a[0] + t.cos() * w, a[1] + t.sin() * w]
            })
        };
        let mut soft = vec![false; if self.cloth.is_empty() { 0 } else { self.vertices.len() }];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            if self.cloth.contains(&self.materials[*m as usize]) {
                t.iter().for_each(|i| soft[*i as usize] = true);
            }
        }
        let wave = FOLD / self.weights()[5].max(1e-6);
        let fold = |p: Vec3| {
            let on = |x, y, z| p.dot(Vec3::new(x, y, z)) / FOLD;
            [on(0.9, 0.45, 0.0).sin() * wave, on(0.0, 0.45, 0.9).cos() * wave]
        };
        self.vertices
            .iter()
            .enumerate()
            .flat_map(|(i, v)| -> [f32; ATTRS] {
                let n = unpack_normal(v.normal);
                let b = if soft.get(i) == Some(&true) { fold(v.pos.into()) } else { bone(i) };
                [n.x, n.y, n.z, v.color[0] as f32 / 255.0, v.color[1] as f32 / 255.0, b[0], b[1]]
            })
            .collect()
    }

    pub(super) fn weights(&self) -> [f32; ATTRS] {
        let mut l: Vec<f32> =
            self.bones.iter().filter(|b| b.parent >= 0).map(|b| b.pos.length()).filter(|l| *l > 0.01).collect();
        l.sort_by(f32::total_cmp);
        let limb = l.get(l.len() / 2).copied().unwrap_or(if self.cloth.is_empty() { 0.0 } else { FOLD / 0.15 });
        [0.35, 0.35, 0.35, 0.15, 0.15, limb * 0.15, limb * 0.15]
    }
}
