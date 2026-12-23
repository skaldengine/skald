//! Fertige Netze (`.skm`) schreiben und lesen.
use super::{MESH_VERSION, Mesh, MeshInfo, Vertex};
use crate::packed;
use anyhow::{Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::{io::Read, path::Path};

impl Mesh {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut info = self.info.clone();
        let parts: [&[u8]; 7] = [
            bytemuck::cast_slice(&self.vertices),
            bytemuck::cast_slice(&self.skin),
            bytemuck::cast_slice(&self.clusters),
            bytemuck::cast_slice(&self.cluster_verts),
            bytemuck::cast_slice(&self.cluster_tris),
            bytemuck::cast_slice(&self.rt_indices),
            bytemuck::cast_slice(&self.rt_materials),
        ];
        info.lens = parts.map(|p| p.len());
        let morph: [&[u8]; 2] = [bytemuck::cast_slice(&self.morph_of), bytemuck::cast_slice(&self.morphs)];
        let Some(m) = &mut info.morph else { return packed::save(path, 3, &info, &parts) };
        m.lens = morph.map(|p| p.len());
        packed::save(path, 3, &info, &[&parts[..], &morph[..]].concat())
    }
    /// Nur die Kopfdaten: Maße, Materialien, Knochen
    pub fn info(path: &Path) -> Result<MeshInfo> {
        Ok(open(path)?.1)
    }
    pub fn load(path: &Path) -> Result<Self> {
        let (mut z, info) = open(path)?;
        let l = info.lens;
        let m = info.morph.as_ref().map_or([0; 2], |m| m.lens);
        Ok(Self {
            vertices: field(&mut z, l[0])?,
            skin: field(&mut z, l[1])?,
            clusters: field(&mut z, l[2])?,
            cluster_verts: field(&mut z, l[3])?,
            cluster_tris: field(&mut z, l[4])?,
            rt_indices: field(&mut z, l[5])?,
            rt_materials: field(&mut z, l[6])?,
            morph_of: field(&mut z, m[0])?,
            morphs: field(&mut z, m[1])?,
            info,
        })
    }
}

impl Mesh {
    /// Nur die groben Dreiecke aus der Datei, ohne den Rest im Speicher zu halten
    pub fn faces(path: &Path) -> Result<Vec<[Vec3; 3]>> {
        let (mut z, info) = open(path)?;
        let l = info.lens;
        let points: Vec<Vec3> = field::<Vertex>(&mut z, l[0])?.iter().map(|v| v.pos.into()).collect();
        let between = l[1..5].iter().sum::<usize>() as u64;
        ensure!(
            std::io::copy(&mut z.by_ref().take(between), &mut std::io::sink())? == between,
            "the file is incomplete"
        );
        Ok(triples(&field(&mut z, l[5])?, |i| points[i]))
    }
    /// Dieselben aus einem ganzen Netz
    pub fn coarse(self) -> Vec<[Vec3; 3]> {
        triples(&self.rt_indices, |i| self.vertices[i].pos.into())
    }
}
fn triples(i: &[u32], at: impl Fn(usize) -> Vec3) -> Vec<[Vec3; 3]> {
    i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| at(t[k] as usize))).collect()
}

/// Kopf lesen und prüfen, ob das Format noch gilt
fn open(path: &Path) -> Result<(impl Read + use<>, MeshInfo)> {
    let (z, head) = packed::open(path)?;
    let info: MeshInfo = serde_json::from_slice(&head)?;
    ensure!(
        info.version == MESH_VERSION,
        "{}: outdated format, version {} instead of {MESH_VERSION}",
        path.display(),
        info.version
    );
    Ok((z, info))
}

fn field<T: Pod + Zeroable>(z: &mut impl Read, bytes: usize) -> Result<Vec<T>> {
    let mut v = vec![T::zeroed(); bytes / size_of::<T>()];
    z.read_exact(bytemuck::cast_slice_mut(&mut v))?;
    Ok(v)
}
