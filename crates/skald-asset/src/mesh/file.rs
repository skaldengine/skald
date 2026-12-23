//! Fertige Netze (`.skm`) schreiben und lesen.
use super::{MESH_VERSION, Mesh, MeshInfo};
use crate::packed;
use anyhow::{Result, ensure};
use bytemuck::{Pod, Zeroable};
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
