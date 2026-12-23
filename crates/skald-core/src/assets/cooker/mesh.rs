//! Modelle aufbereiten: aus dem Rohnetz werden Cluster und Dreiecke für Strahlen.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_asset::{MESH_VERSION, Mesh, MeshInfo, RawMesh};
use std::{path::Path, time::Instant};

/// Welche Materialien des Spiels setzen diesen Schalter? `cutout`: die Textur schneidet sie aus, `fur`: Haare
fn marked(game: &Path, key: &str) -> Vec<String> {
    let mut t = toml::Table::new();
    for f in files::list(game.join("materials")).into_iter().chain([game.join("materials.toml")]) {
        t.extend(files::read_to_string(f).ok().and_then(|s| s.parse::<toml::Table>().ok()).unwrap_or_default());
    }
    t.iter().filter(|(_, m)| m.get(key).and_then(|c| c.as_bool()) == Some(true)).map(|(n, _)| n.clone()).collect()
}

impl Cooker {
    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        self.load(name, Mesh::load, |m| m)
    }
    /// Nur die groben Dreiecke. Der Rest eines Netzes ist zehnmal so groß
    pub fn faces(&self, name: &str) -> Result<Vec<[Vec3; 3]>> {
        self.load(name, Mesh::faces, |m| m.coarse())
    }
    /// Aus der aufbereiteten Datei lesen. Fehlt sie oder ist sie alt, entsteht sie neu, dann gilt `cut`
    fn load<T>(&self, name: &str, read: fn(&Path) -> Result<T>, cut: fn(Mesh) -> T) -> Result<T> {
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "Model '{name}' does not exist. Expected: {}", raw.display());
            return read(&out).with_context(|| format!("model '{name}'"));
        };
        let mut key = format!("{MESH_VERSION}-{st}");
        let mats = RawMesh::materials(&raw).unwrap_or_default();
        let [cut, fur] = ["cutout", "fur"].map(|k| {
            let all = marked(&self.game, k);
            mats.iter().filter(|m| all.contains(m)).cloned().collect::<Vec<_>>()
        });
        if !cut.is_empty() {
            key += &format!("-{}", cut.join(","));
        }
        if !fur.is_empty() {
            key += &format!("-fur3-{}", fur.join(","));
        }
        if self.fresh(&out, &key) {
            return read(&out);
        }
        let t = Instant::now();
        std::fs::create_dir_all(out.parent().unwrap())?;
        let m = RawMesh::load(&raw)?.cook(&cut, &fur).with_context(|| format!("model '{name}'"))?;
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
        Ok(cut(m))
    }
    /// Kopfdaten eines Modells. Liegt es noch nicht aufbereitet vor, wird es das jetzt
    pub fn mesh_info(&self, name: &str) -> Result<MeshInfo> {
        let (raw, out) = self.mesh_files(name);
        let old = stamp(&raw).is_some_and(|st| {
            !std::fs::read_to_string(out.with_extension("key"))
                .is_ok_and(|k| k.starts_with(&format!("{MESH_VERSION}-{st}")))
        });
        if old { Ok(self.mesh(name)?.info) } else { Mesh::info(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }
}
