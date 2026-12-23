//! Modelle aufbereiten: aus dem Rohnetz werden Cluster und Dreiecke für Strahlen.
use super::{Cooker, shards::whole, stamp};
use crate::files;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_asset::{MESH_VERSION, Mesh, MeshInfo, RawMesh, room};
use std::{
    path::Path,
    sync::{Mutex, PoisonError},
    time::Instant,
};

/// Materialien des Spiels mit einem Schalter, der beim Aufbereiten zählt. `cutout`: die Textur schneidet sie aus,
/// `fur`: Haare
#[derive(Default)]
pub struct Marked {
    /// Stand der Dateien, aus denen das kommt
    stand: Vec<Option<String>>,
    names: [Vec<String>; 2],
}
/// Für jedes Modell gefragt, aber nur gelesen, wenn sich eine Datei geändert hat
fn marked(game: &Path, last: &Mutex<Marked>) -> [Vec<String>; 2] {
    let all: Vec<_> = files::list(game.join("materials")).into_iter().chain([game.join("materials.toml")]).collect();
    let stand: Vec<_> = all.iter().map(|f| stamp(f)).collect();
    let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
    if last.stand != stand {
        let mut t = toml::Table::new();
        for f in all {
            t.extend(files::read_to_string(f).ok().and_then(|s| s.parse::<toml::Table>().ok()).unwrap_or_default());
        }
        let on = |m: &toml::Value, key| m.get(key).and_then(|c| c.as_bool()) == Some(true);
        let names = ["cutout", "fur"].map(|k| t.iter().filter(|(_, m)| on(m, k)).map(|(n, _)| n.clone()).collect());
        *last = Marked { stand, names };
    }
    last.names.clone()
}

impl Cooker {
    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        if whole(name).is_some() {
            return self.shard(name);
        }
        self.load(name, Mesh::load, |m| m)
    }
    /// Nur die groben Dreiecke. Der Rest eines Netzes ist zehnmal so groß
    pub fn faces(&self, name: &str) -> Result<Vec<[Vec3; 3]>> {
        if whole(name).is_some() {
            return Ok(self.shard(name)?.coarse());
        }
        self.load(name, Mesh::faces, |m| m.coarse())
    }
    /// Aus der aufbereiteten Datei lesen. Fehlt sie oder ist sie alt, entsteht sie neu, dann gilt `take`
    fn load<T>(&self, name: &str, read: fn(&Path) -> Result<T>, take: fn(Mesh) -> T) -> Result<T> {
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "Model '{name}' does not exist. Expected: {}", raw.display());
            return read(&out).with_context(|| format!("model '{name}'"));
        };
        let mut key = format!("{MESH_VERSION}-{st}");
        let mats = RawMesh::materials(&raw).unwrap_or_default();
        let [cut, fur] = marked(&self.game, &self.marked)
            .map(|all| mats.iter().filter(|m| all.contains(m)).cloned().collect::<Vec<_>>());
        if !cut.is_empty() {
            key += &format!("-{}", cut.join(","));
        }
        // Stoff, der bisher starr war, bekommt einen Knochen
        let soft = self.cloth(name);
        if let Some(d) = &soft {
            key += &format!("-{}-cloth", d.materials.join(","));
        }
        if !fur.is_empty() {
            key += &format!("-fur3-{}", fur.join(","));
        }
        if self.fresh(&out, &key) {
            return read(&out);
        }
        let t = Instant::now();
        std::fs::create_dir_all(out.parent().unwrap())?;
        let _room = room(std::fs::metadata(&raw)?.len() * 8);
        let mut r = RawMesh::load(&raw)?;
        if let Some(d) = &soft {
            r.soften(d);
        }
        let m = r.cook(&cut, &fur).with_context(|| format!("model '{name}'"))?;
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
        Ok(take(m))
    }
    /// Kopfdaten eines Modells. Liegt es noch nicht aufbereitet vor, wird es das jetzt
    pub fn mesh_info(&self, name: &str) -> Result<MeshInfo> {
        if whole(name).is_some() {
            return self.shard_info(name);
        }
        let (raw, out) = self.mesh_files(name);
        let old = stamp(&raw).is_some_and(|st| {
            !std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| {
                k.starts_with(&format!("{MESH_VERSION}-{st}")) && k.contains("-cloth") == self.cloth(name).is_some()
            })
        });
        if old { Ok(self.mesh(name)?.info) } else { Mesh::info(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }
}
