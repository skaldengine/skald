use super::{Bone, RawMorph, RawMorphs, Skin, Vertex, pack_normal, pack_tangent};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use serde::Deserialize;
use std::{io::Read, path::Path};

#[derive(Deserialize)]
struct RawHead {
    verts: usize,
    tris: usize,
    materials: Vec<String>,
    #[serde(default)]
    bones: Vec<Bone>,
    #[serde(default)]
    skinned: bool,
    #[serde(default)]
    tangents: bool,
    #[serde(default)]
    morphs: Vec<MorphHead>,
}

#[derive(Deserialize)]
struct MorphHead {
    name: String,
    count: usize,
}

#[derive(Default, Clone)]
pub struct RawMesh {
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub indices: Vec<u32>,
    pub tri_material: Vec<u32>,
    pub materials: Vec<String>,
    pub bones: Vec<Bone>,
    pub tangents: bool,
    pub cloth: Vec<String>,
    pub morphs: RawMorphs,
}

struct Fields<'a> {
    bytes: &'a [u8],
    at: usize,
    path: &'a Path,
}
impl<'a> Fields<'a> {
    fn rows(&mut self, n: usize, size: usize) -> Result<&'a [u8]> {
        let end = n.checked_mul(size).and_then(|n| self.at.checked_add(n));
        let b = end.and_then(|end| self.bytes.get(self.at..end));
        let b = b.with_context(|| format!("{}: the file is incomplete", self.path.display()))?;
        self.at += b.len();
        Ok(b)
    }
    fn quads(&mut self, n: usize) -> Result<Vec<[u8; 4]>> {
        Ok(self.rows(n, 4)?.chunks_exact(4).map(|c| c.try_into().unwrap()).collect())
    }
    fn uints(&mut self, n: usize) -> Result<Vec<u32>> {
        Ok(self.quads(n)?.into_iter().map(u32::from_le_bytes).collect())
    }
    fn floats<const N: usize>(&mut self, n: usize) -> Result<Vec<[f32; N]>> {
        let b = self.rows(n, N * 4)?;
        let one = |c: &[u8]| std::array::from_fn(|k| f32::from_le_bytes(c[k * 4..k * 4 + 4].try_into().unwrap()));
        Ok(b.chunks_exact(N * 4).map(one).collect())
    }
}

impl RawMesh {
    pub fn load(path: &Path) -> Result<Self> {
        let b = std::fs::read(path).with_context(|| format!("{} is missing", path.display()))?;
        ensure!(b.len() > 8 && &b[..4] == b"SKRW", "{}: not a .skraw file", path.display());
        let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
        let h: RawHead = serde_json::from_slice(
            b.get(8..8 + n).with_context(|| format!("{}: the file is incomplete", path.display()))?,
        )
        .with_context(|| format!("{}: the header cannot be read", path.display()))?;
        let mut f = Fields { bytes: &b, at: 8 + n, path };
        let pos = f.floats::<3>(h.verts)?;
        let nrm = f.floats::<3>(h.verts)?;
        let uv = f.floats::<2>(h.verts)?;
        let color = f.quads(h.verts)?;
        let skin = if h.skinned {
            let (joints, weights) = (f.quads(h.verts)?, f.quads(h.verts)?);
            joints.into_iter().zip(weights).map(|(joints, weights)| Skin { joints, weights }).collect()
        } else {
            vec![]
        };
        let indices = f.uints(h.tris.saturating_mul(3))?;
        let tri_material = f.uints(h.tris)?;
        check(path, &h, &pos, &indices, &tri_material)?;
        let mut vertices: Vec<Vertex> = (0..h.verts)
            .map(|i| Vertex { pos: pos[i], normal: pack_normal(nrm[i].into()), tangent: 0, uv: uv[i], color: color[i] })
            .collect();
        if h.tangents {
            let t = f.floats::<4>(h.verts)?;
            vertices.iter_mut().zip(t).for_each(|(v, t)| v.tangent = pack_tangent(Vec3::new(t[0], t[1], t[2]), t[3]));
        }
        let mut morphs = RawMorphs::default();
        if !h.morphs.is_empty() {
            morphs.of = f.uints(h.verts)?;
            for m in h.morphs {
                let (slots, pos) = (f.uints(m.count)?, f.floats::<3>(m.count)?);
                morphs.targets.push(RawMorph { name: m.name, slots, pos, normal: f.floats::<3>(m.count)? });
            }
            morphs.check(h.verts).with_context(|| path.display().to_string())?;
        }
        let (materials, bones, tangents) = (h.materials, h.bones, h.tangents);
        Ok(Self { vertices, skin, indices, tri_material, materials, bones, tangents, morphs, cloth: vec![] })
    }

    pub fn head(path: &Path) -> Result<(Vec<String>, bool)> {
        let mut f = std::fs::File::open(path)?;
        let mut b = [0; 8];
        f.read_exact(&mut b)?;
        ensure!(&b[..4] == b"SKRW", "{}: not a .skraw file", path.display());
        let n = u32::from_le_bytes(b[4..].try_into()?);
        ensure!(8 + n as u64 <= f.metadata()?.len(), "{}: the file is incomplete", path.display());
        let mut h = vec![0; n as usize];
        f.read_exact(&mut h)?;
        let h: RawHead = serde_json::from_slice(&h)?;
        Ok((h.materials, h.skinned))
    }
}

const FAR: f32 = 1e6;

fn check(path: &Path, h: &RawHead, pos: &[[f32; 3]], indices: &[u32], tri_material: &[u32]) -> Result<()> {
    ensure!(pos.iter().flatten().all(|v| v.is_finite()), "{}: invalid positions (NaN)", path.display());
    if let Some(p) = pos.iter().find(|p| p.iter().any(|v| v.abs() > FAR)) {
        bail!(
            "{}: a point lies at {p:?}, more than 1000 km away. The program that made this model went wrong",
            path.display()
        );
    }
    ensure!(indices.iter().all(|i| (*i as usize) < h.verts), "{}: an index points outside the mesh", path.display());
    ensure!(
        tri_material.iter().all(|m| (*m as usize) < h.materials.len()),
        "{}: a triangle has an unknown material",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stray_point_is_named() {
        let h: RawHead =
            serde_json::from_str(r#"{"verts": 3, "tris": 1, "materials": ["a"], "bones": [], "skinned": false}"#)
                .unwrap();
        let one = |y| check(Path::new("a.skraw"), &h, &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, y, 0.0]], &[0, 1, 2], &[0]);
        assert!(one(1.0).is_ok());
        assert!(one(-1.6e14).unwrap_err().to_string().contains("1000 km"));
    }
    #[test]
    fn a_head_is_read_only_from_a_mesh_and_never_past_its_end() {
        let p = std::env::temp_dir().join(format!("skald_raw_head_{}.skraw", std::process::id()));
        let says = |b: &[u8]| {
            std::fs::write(&p, b).unwrap();
            let [head, all] = [RawMesh::head(&p).map(drop), RawMesh::load(&p).map(drop)];
            [head, all].map(|r| r.err().map(|e| format!("{e:#}")).unwrap_or_default())
        };
        assert!(says(b"name = \"ring\"\nwidth = 12\n").iter().all(|e| e.contains("not a .skraw file")));
        let file = |n: u32, head: &str| [&b"SKRW"[..], &n.to_le_bytes(), head.as_bytes()].concat();
        let head = r#"{"verts": 0, "tris": 0, "materials": ["a"], "skinned": true}"#;
        let n = head.len() as u32;
        assert_eq!(says(&file(n, head)), ["", ""]);
        assert_eq!(RawMesh::head(&p).unwrap(), (vec!["a".to_string()], true));
        for n in [n + 1, u32::MAX] {
            assert!(says(&file(n, head)).iter().all(|e| e.contains("the file is incomplete")), "{n}");
        }
        for (verts, tris) in [(1, 0), (0, 1), (usize::MAX, 0), (0, usize::MAX), (usize::MAX / 12 + 1, 0)] {
            let head = format!(r#"{{"verts": {verts}, "tris": {tris}, "materials": ["a"]}}"#);
            let [_, all] = says(&file(head.len() as u32, &head));
            assert!(all.contains("the file is incomplete"), "{verts} {tris}: {all}");
        }
        std::fs::remove_file(p).unwrap();
    }
}
