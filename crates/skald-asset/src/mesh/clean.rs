use super::{RawMesh, STILL, Skin, Vertex, holes::open_edges, leaves::Leaves, pack_tangent, unpack_normal};
use glam::{IVec3, Vec2, Vec3};
use std::collections::HashMap;

const SAME: f32 = 1e-6;
const CELL: f32 = 64.0;
const NONE: u32 = u32::MAX;

impl RawMesh {
    pub(super) fn join_corners(&mut self) {
        let near = self.vertices.iter().flat_map(|v| v.pos).fold(0.0, |a: f32, x| a.max(x.abs())) * SAME;
        if !near.is_normal() {
            return;
        }
        let shut = self.shut();
        if !shut.contains(&false) {
            return;
        }
        let leaves = Leaves::new(self);
        let cell = |p: Vec3| (p / (near * CELL)).floor().as_ivec3();
        let mut last: HashMap<IVec3, u32> = HashMap::new();
        let mut before = vec![NONE; self.vertices.len()];
        for i in (0..self.vertices.len()).filter(|i| !shut[*i]) {
            let p = Vec3::from(self.vertices[i].pos);
            let (lo, hi) = (cell(p - near), cell(p + near));
            let cells = (lo.x..=hi.x)
                .flat_map(|x| (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).map(move |z| IVec3::new(x, y, z))));
            let known = cells.filter_map(|c| last.get(&c).copied()).find_map(|k| {
                let mut all = std::iter::successors(Some(k), |k| Some(before[*k as usize]).filter(|k| *k != NONE));
                all.find(|k| Vec3::from(self.vertices[*k as usize].pos).distance(p) <= near)
            });
            match known {
                Some(k) => self.vertices[i].pos = self.vertices[k as usize].pos,
                None => before[i] = last.insert(cell(p), i as u32).unwrap_or(NONE),
            }
        }
        leaves.part(self);
    }

    fn shut(&self) -> Vec<bool> {
        let at = self.places();
        let open = open_edges(&self.indices, &at);
        let mut used = vec![false; at.len()];
        self.indices.iter().for_each(|i| used[at[*i as usize] as usize] = true);
        at.iter().map(|p| used[*p as usize] && !open[*p as usize]).collect()
    }

    pub(super) fn clean(&mut self) {
        self.morphs.tidy();
        self.weld();
        self.drop_flat();
        if !self.tangents {
            self.make_tangents();
        }
    }

    fn weld(&mut self) {
        let (count, remap) = if self.skin.is_empty() {
            meshopt::generate_vertex_remap(&self.vertices, Some(&self.indices))
        } else {
            meshopt::generate_vertex_remap(&self.with_skin(), Some(&self.indices))
        };
        let mut nv = vec![Vertex::default(); count];
        let mut ns = vec![Skin::default(); if self.skin.is_empty() { 0 } else { count }];
        let mut nm = vec![STILL; if self.morphs.of.is_empty() { 0 } else { count }];
        for (i, r) in remap.iter().enumerate().filter(|(_, r)| **r != u32::MAX) {
            nv[*r as usize] = self.vertices[i];
            if !ns.is_empty() {
                ns[*r as usize] = self.skin[i];
            }
            if !nm.is_empty() {
                nm[*r as usize] = self.morphs.of[i];
            }
        }
        for i in &mut self.indices {
            *i = remap[*i as usize];
        }
        (self.vertices, self.skin, self.morphs.of) = (nv, ns, nm);
    }

    fn with_skin(&self) -> Vec<[u32; 11]> {
        self.vertices
            .iter()
            .zip(&self.skin)
            .enumerate()
            .map(|(i, (v, s))| {
                let mut o = [self.morphs.of.get(i).copied().unwrap_or(STILL); 11];
                o[..8].copy_from_slice(bytemuck::cast_slice(std::slice::from_ref(v)));
                o[8..10].copy_from_slice(&[u32::from_ne_bytes(s.joints), u32::from_ne_bytes(s.weights)]);
                o
            })
            .collect()
    }

    fn drop_flat(&mut self) {
        let mut idx = Vec::with_capacity(self.indices.len());
        let mut mat = Vec::with_capacity(self.tri_material.len());
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            let p = [0, 1, 2].map(|k| Vec3::from(self.vertices[t[k] as usize].pos));
            let own = t[0] != t[1] && t[1] != t[2] && t[0] != t[2];
            if own && (p[1] - p[0]).cross(p[2] - p[0]).length_squared() > 1e-20 {
                idx.extend_from_slice(t);
                mat.push(*m);
            }
        }
        (self.indices, self.tri_material) = (idx, mat);
    }

    fn make_tangents(&mut self) {
        let mut tan = vec![Vec3::ZERO; self.vertices.len()];
        let mut bit = vec![Vec3::ZERO; self.vertices.len()];
        for t in self.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|k| self.vertices[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            let w = v.map(|v| Vec2::from(v.uv));
            let (e1, e2, d1, d2) = (p[1] - p[0], p[2] - p[0], w[1] - w[0], w[2] - w[0]);
            let det = d1.x * d2.y - d2.x * d1.y;
            if det.abs() > 1e-16 {
                let (a, b) = ((e1 * d2.y - e2 * d1.y) / det, (e2 * d1.x - e1 * d2.x) / det);
                let area = e1.cross(e2).length();
                for &k in t {
                    tan[k as usize] += a.normalize_or_zero() * area;
                    bit[k as usize] += b.normalize_or_zero() * area;
                }
            }
        }
        for (i, v) in self.vertices.iter_mut().enumerate() {
            let nn = unpack_normal(v.normal);
            let t = (tan[i] - nn * nn.dot(tan[i])).try_normalize().unwrap_or_else(|| nn.any_orthonormal_vector());
            v.tangent = pack_tangent(t, nn.cross(t).dot(bit[i]));
        }
    }
}
