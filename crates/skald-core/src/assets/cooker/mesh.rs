//! Modelle aufbereiten: aus dem Rohnetz werden Cluster und Dreiecke für Strahlen.
use super::{Cooker, shards::whole, stamp};
use crate::files;
use anyhow::{Context, Result, ensure};
use skald_asset::{MESH_VERSION, Mesh, MeshInfo, RawMesh};
use std::{path::Path, time::Instant};

/// Welche Materialien des Spiels schneidet ihre Textur aus?
fn cutouts(game: &Path) -> Vec<String> {
    let mut t = toml::Table::new();
    for f in files::list(game.join("materials")).into_iter().chain([game.join("materials.toml")]) {
        t.extend(files::read_to_string(f).ok().and_then(|s| s.parse::<toml::Table>().ok()).unwrap_or_default());
    }
    t.iter().filter(|(_, m)| m.get("cutout").and_then(|c| c.as_bool()) == Some(true)).map(|(n, _)| n.clone()).collect()
}

impl Cooker {
    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        if whole(name).is_some() {
            return self.shard(name);
        }
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "Model '{name}' does not exist. Expected: {}", raw.display());
            return Mesh::load(&out).with_context(|| format!("model '{name}'"));
        };
        let mut key = format!("{MESH_VERSION}-{st}");
        let all = cutouts(&self.game);
        let cut: Vec<String> =
            RawMesh::materials(&raw).unwrap_or_default().into_iter().filter(|m| all.contains(m)).collect();
        if !cut.is_empty() {
            key += &format!("-{}", cut.join(","));
        }
        // Stoff, der bisher starr war, bekommt einen Knochen
        let soft = self.cloth(name);
        if let Some(d) = &soft {
            key += &format!("-{}-cloth", d.materials.join(","));
        }
        if self.fresh(&out, &key) {
            return Mesh::load(&out);
        }
        let t = Instant::now();
        std::fs::create_dir_all(out.parent().unwrap())?;
        let mut r = RawMesh::load(&raw)?;
        if let Some(d) = &soft {
            r.soften(d);
        }
        let m = r.cook(&cut).with_context(|| format!("model '{name}'"))?;
        m.save(&out)?;
        self.done(&out, &key)?;
        log::info!(
            "Model {name}: {} triangles, {} clusters, ray tracing {} (±{:.1} mm), {:.1} s",
            m.info.source_tris,
            m.clusters.len(),
            m.rt_indices.len() / 3,
            m.info.rt_error * 1000.0,
            t.elapsed().as_secs_f32()
        );
        Ok(m)
    }
    /// Kopfdaten eines Modells. Liegt es noch nicht aufbereitet vor, wird es das jetzt
    pub fn mesh_info(&self, name: &str) -> Result<MeshInfo> {
        if whole(name).is_some() {
            return self.shard_info(name);
        }
        let (raw, out) = self.mesh_files(name);
        let old = stamp(&raw).is_some_and(|st| {
            !std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| {
                k.starts_with(&format!("{MESH_VERSION}-{st}")) && k.ends_with("-cloth") == self.cloth(name).is_some()
            })
        });
        if old { Ok(self.mesh(name)?.info) } else { Mesh::info(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }
}
