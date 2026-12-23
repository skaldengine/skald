//! Rohnetze in Rust zusammenbauen und als `.skraw` schreiben. Gegenstück zum Lesen in `mesh`.
use super::file::put;
use crate::mesh::{RawMesh, pack_normal, unpack_normal};
use anyhow::{Result, ensure};
use glam::Vec3;
use std::{collections::HashMap, io::Write, path::Path};

impl RawMesh {
    /// Gegenstück zu `load`: "SKRW", Länge, JSON-Kopf, dann die Datenfelder.
    pub fn save(&self, path: &Path) -> Result<()> {
        ensure!(self.tri_material.len() * 3 == self.indices.len(), "every triangle needs a material");
        ensure!(self.skin.is_empty() || self.skin.len() == self.vertices.len(), "every vertex needs bone weights");
        self.morphs.check(self.vertices.len())?;
        let morphs: Vec<_> =
            self.morphs.targets.iter().map(|t| serde_json::json!({"name": t.name, "count": t.slots.len()})).collect();
        let mut head = serde_json::to_vec(&serde_json::json!({
            "verts": self.vertices.len(), "tris": self.tri_material.len(), "materials": self.materials,
            "bones": self.bones, "skinned": !self.skin.is_empty(), "tangents": self.tangents,
            "morphs": morphs,
        }))?;
        head.resize(head.len().next_multiple_of(4), b' ');
        let mut b = Vec::with_capacity(self.vertices.len() * 60 + self.indices.len() * 6 + head.len());
        b.write_all(b"SKRW")?;
        b.write_all(&(head.len() as u32).to_le_bytes())?;
        b.write_all(&head)?;
        let mut f = |v: &[f32]| v.iter().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
        self.vertices.iter().for_each(|v| f(&v.pos));
        self.vertices.iter().for_each(|v| f(&unpack_normal(v.normal).to_array()));
        self.vertices.iter().for_each(|v| f(&v.uv));
        self.vertices.iter().for_each(|v| b.extend_from_slice(&v.color));
        self.skin.iter().for_each(|s| b.extend_from_slice(&s.joints));
        self.skin.iter().for_each(|s| b.extend_from_slice(&s.weights));
        self.indices.iter().chain(&self.tri_material).for_each(|i| b.extend_from_slice(&i.to_le_bytes()));
        if self.tangents {
            for v in &self.vertices {
                let t = unpack_normal(v.tangent & !1).extend(if v.tangent & 1 == 1 { -1.0 } else { 1.0 });
                t.to_array().iter().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
            }
        }
        if !self.morphs.targets.is_empty() {
            self.morphs.of.iter().for_each(|i| b.extend_from_slice(&i.to_le_bytes()));
        }
        for t in &self.morphs.targets {
            t.slots.iter().for_each(|i| b.extend_from_slice(&i.to_le_bytes()));
            t.pos.iter().chain(&t.normal).flatten().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
        }
        put(path, &b)
    }

    pub fn material(&mut self, name: &str) -> u32 {
        self.materials.iter().position(|m| m == name).unwrap_or_else(|| {
            self.materials.push(name.into());
            self.materials.len() - 1
        }) as u32
    }
    /// Weiche Normalen ab Ecke `from`. Ecken am selben Ort zählen als eine, dadurch sieht man keine Naht.
    pub fn smooth(&mut self, from: usize) {
        let key = |p: [f32; 3]| p.map(|x| (x * 1e4).round() as i32);
        let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new();
        for t in self.indices.chunks_exact(3).filter(|t| t[0] as usize >= from) {
            let p = [0, 1, 2].map(|k| self.vertices[t[k] as usize].pos);
            let v = p.map(Vec3::from);
            let n = (v[1] - v[0]).cross(v[2] - v[0]);
            p.iter().for_each(|p| *sum.entry(key(*p)).or_default() += n);
        }
        for v in &mut self.vertices[from..] {
            v.normal = pack_normal(sum.get(&key(v.pos)).copied().unwrap_or_default().normalize_or(Vec3::Y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Bone, RawMorph, STILL, Skin, Vertex, pack_tangent};

    #[test]
    fn raw_mesh_survives_saving() {
        let mut m = RawMesh { tangents: true, ..Default::default() };
        let mat = m.material("a");
        for (p, w) in [([0.0, 0.0, 0.0], 1.0), ([1.0, 0.0, 0.0], 1.0), ([0.0, 1.0, 0.0], -1.0)] {
            m.vertices.push(Vertex {
                pos: p,
                normal: pack_normal(Vec3::Z),
                tangent: pack_tangent(Vec3::X, w),
                uv: [p[0], p[1]],
                color: [1, 2, 3, 4],
            });
            m.skin.push(Skin { joints: [0; 4], weights: [255, 0, 0, 0] });
        }
        m.indices = vec![0, 1, 2];
        m.tri_material = vec![mat];
        m.bones = vec![Bone { name: "wurzel".into(), parent: -1, pos: Vec3::ZERO, rot: glam::Quat::IDENTITY }];
        m.morphs.of = vec![0, STILL, 1];
        let (slots, pos, normal) = (vec![0, 1], vec![[0.1; 3], [0.2; 3]], vec![[0.0; 3]; 2]);
        m.morphs.targets = vec![RawMorph { name: "jawOpen".into(), slots, pos, normal }];
        let p = std::env::temp_dir().join(format!("skald_raw_{}.skraw", std::process::id()));
        m.save(&p).unwrap();
        let k = RawMesh::load(&p).unwrap();
        assert_eq!(
            (k.vertices, k.indices, k.materials, k.skin.len(), k.bones.len(), k.tangents),
            (m.vertices, m.indices, m.materials, 3, 1, true)
        );
        assert_eq!(k.morphs, m.morphs);
        // Abgeschnittene Dateien sind ein Fehler, kein Absturz
        let b = std::fs::read(&p).unwrap();
        for n in [0, 6, 9, 40, b.len() - 1] {
            std::fs::write(&p, &b[..n]).unwrap();
            assert!(RawMesh::load(&p).is_err(), "{n} bytes");
        }
        std::fs::remove_file(p).ok();
    }
}
