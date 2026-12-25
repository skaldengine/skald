//! Bruchstücke eines Modells aufbereiten. Jedes Stück ist ein eigenes Modell mit dem Namen `modell#nummer`, daneben
//! liegt in `modell.shards`, wie die Stücke zusammenhängen.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Context, Result};
use skald_asset::{
    MESH_VERSION, MeshInfo, Model, RawMesh,
    shatter::{BreakDesc, SHATTER_VERSION, Shards},
};
use skald_work::Instant;
use std::path::PathBuf;

/// Name des ganzen Modells zu dem eines Bruchstücks
pub(in crate::assets) fn whole(name: &str) -> Option<&str> {
    name.split_once('#').map(|n| n.0)
}
/// Name eines Bruchstücks
pub fn shard_name(model: &str, k: usize) -> String {
    format!("{model}#{k}")
}
/// Namen vieler Bruchstücke nacheinander, ohne für jeden neuen Speicher zu holen
pub struct ShardNames(String, usize);
impl ShardNames {
    pub fn new(model: &str) -> Self {
        Self(format!("{model}#"), model.len() + 1)
    }
    pub fn of(&mut self, k: usize) -> &str {
        use std::fmt::Write;
        self.0.truncate(self.1);
        let _ = write!(self.0, "{k}");
        &self.0
    }
}

impl Cooker {
    /// Bruchstücke von `name`. Entstehen, wenn das Modell oder seine Beschreibung sich geändert hat.
    pub fn shards(&self, name: &str, d: &BreakDesc) -> Result<Shards> {
        let out = self.beside(name, "shards");
        let read = || -> Result<Shards> { Ok(serde_json::from_str(&files::read_to_string(&out)?)?) };
        let Some(st) = stamp(&self.mesh_files(name).0) else {
            return read().with_context(|| format!("model '{name}' has no pieces, run skald build again"));
        };
        let key = format!("{MESH_VERSION}-{SHATTER_VERSION}-{st}-{}", serde_json::to_string(d)?);
        let mark = self.beside(name, "shards.key");
        if out.exists() && std::fs::read_to_string(&mark).is_ok_and(|k| k == key) {
            return read();
        }
        let t = Instant::now();
        std::fs::create_dir_all(out.parent().context("no folder")?)?;
        let what = || format!("breakables.toml, model '{name}'");
        let (meshes, info) = RawMesh::load(&self.mesh_files(name).0)?.shatter(d).with_context(what)?;
        let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        use rayon::prelude::*;
        meshes.into_par_iter().enumerate().try_for_each(|(k, m)| -> Result<()> {
            let to = self.mesh_files(&shard_name(name, k)).1;
            let tmp = to.with_extension(format!("{:?}.tmp", std::thread::current().id()));
            m.cook(&[], &[]).with_context(what)?.save(&tmp)?;
            Ok(std::fs::rename(tmp, to)?)
        })?;
        self.replace(&out, serde_json::to_string(&info)?.as_bytes())?;
        self.replace(&mark, key.as_bytes())?;
        log::info!(
            "Model {name}: {} pieces, {} bonds, {tris} triangles, {:.1} s",
            info.pieces.len(),
            info.bonds.len(),
            t.elapsed().as_secs_f32()
        );
        Ok(info)
    }
    /// Woraus die Bruchstücke von `name` entstanden, die gerade auf der Platte liegen. Leer im fertigen Spiel
    pub fn cut_from(&self, name: &str) -> String {
        std::fs::read_to_string(self.beside(name, "shards.key")).unwrap_or_default()
    }
    pub(super) fn shard(&self, name: &str) -> Result<Model> {
        Model::open(&self.mesh_files(name).1).with_context(|| format!("piece '{name}'"))
    }
    pub(super) fn shard_info(&self, name: &str) -> Result<MeshInfo> {
        Model::info(&self.mesh_files(name).1).with_context(|| format!("piece '{name}'"))
    }
    /// Was neben einem aufbereiteten Modell liegt und mit ins fertige Spiel muss
    pub fn beside_mesh(&self, name: &str) -> Vec<(PathBuf, String)> {
        let all = ["shards", "girth", "weave", "look"].map(|e| (self.beside(name, e), format!("{name}.{e}")));
        all.into_iter().filter(|f| f.0.exists()).collect()
    }
}
