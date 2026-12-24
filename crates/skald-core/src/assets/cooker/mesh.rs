//! Modelle aufbereiten: aus dem Rohnetz werden Cluster und Dreiecke für Strahlen.
use super::{Cooker, alone::Alone, shards::whole, stamp};
use crate::files;
use anyhow::{Context, Result, ensure};
use skald_asset::{MESH_VERSION, MeshInfo, Model, RawMesh, with_room};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::Instant,
};

/// Materialien des Spiels und seiner Pakete mit einem Schalter, der beim Aufbereiten zählt. `cutout`: die Textur
/// schneidet sie aus, `fur`: Haare, `grain`: Holz mit Faserrichtung in den UV, `uv`: Texturen liegen nach den UV
#[derive(Default)]
pub struct Marked {
    /// Stand der Dateien, aus denen das kommt
    stand: Vec<(PathBuf, Option<String>)>,
    names: [Vec<String>; 4],
}
/// Für jedes Modell gefragt, aber nur gelesen, wenn sich eine Datei geändert hat. Der letzte Ordner geht vor
fn marked<'a>(dirs: impl Iterator<Item = &'a Path>, last: &Mutex<Marked>) -> [Vec<String>; 4] {
    let of = |d: &Path| files::list(d.join("materials")).into_iter().chain([d.join("materials.toml")]);
    let stand: Vec<_> = dirs.flat_map(of).map(|f| (f.clone(), stamp(&f))).collect();
    let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
    if last.stand != stand {
        let mut t = toml::Table::new();
        for (f, _) in &stand {
            t.extend(files::read_to_string(f).ok().and_then(|s| s.parse::<toml::Table>().ok()).unwrap_or_default());
        }
        let on = |m: &toml::Value, key: &str| m.get(key).and_then(|c| c.as_bool()) == Some(true);
        let uv = |m: &toml::Value| m.get("a").is_some_and(|a| on(a, "uv"));
        let is = |m: &toml::Value, k: &str| if k == "uv" { uv(m) } else { on(m, k) };
        let names = ["cutout", "fur", "grain", "uv"]
            .map(|k| t.iter().filter(|(_, m)| is(m, k)).map(|(n, _)| n.clone()).collect());
        *last = Marked { stand, names };
    }
    last.names.clone()
}

impl Cooker {
    pub fn mesh(&self, name: &str) -> Result<Model> {
        if whole(name).is_some() {
            return self.shard(name);
        }
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "Model '{name}' does not exist. Expected: {}", raw.display());
            return Model::open(&out).with_context(|| format!("model '{name}'"));
        };
        let mut key = format!("{MESH_VERSION}-{st}");
        let (mats, bones) = RawMesh::head(&raw).unwrap_or_default();
        let dirs = self.packs.dirs().chain([self.game.as_path()]);
        let [cut, fur, wood, mapped] =
            marked(dirs, &self.marked).map(|all| mats.iter().filter(|m| all.contains(m)).cloned().collect::<Vec<_>>());
        if !cut.is_empty() {
            // grow: Blätter wachsen stufenlos. Ältere Dateien bleiben lesbar, nur Pflanzen lohnen das neue Aufbereiten
            key += &format!("-{}-grow", cut.join(","));
        }
        // Stoff, der bisher starr war, bekommt einen Knochen
        let soft = self.cloth(name);
        if let Some(d) = &soft {
            key += &format!("-{}-cloth", d.materials.join(","));
        }
        if !fur.is_empty() {
            key += &format!("-fur3-{}", fur.join(","));
        }
        if !bones && soft.is_none() {
            // keep: Dünnes behält beim Vergröbern sein Gewicht, Fasern und Nähte der Textur zählen als Fehler. Ohne neue
            // MESH_VERSION, denn das Format ist gleich: Was nur fertig vorliegt, bleibt lesbar
            key += &format!("-keep-{}-{}", wood.join(","), mapped.join(","));
        }
        let track = self.track_file(name).filter(|f| *f == raw);
        if let Some(f) = &track {
            key += &self.track_key(f);
        }
        if self.fresh(&out, &key) {
            return Model::open(&out);
        }
        let _alone = Alone::with(&out);
        // Ein anderer kann es inzwischen aufbereitet haben
        if self.fresh(&out, &key) {
            return Model::open(&out);
        }
        std::fs::create_dir_all(out.parent().unwrap())?;
        let need = std::fs::metadata(&raw).map_or(0, |d| d.len() * 8);
        let (m, tris, clusters, t) = with_room(need, || -> Result<_> {
            // Ohne das Warten auf Platz
            let t = Instant::now();
            let mut r = track.as_ref().map_or_else(|| RawMesh::load(&raw), |f| self.raw_track(f))?;
            (r.wood, r.mapped) = (wood, mapped);
            if let Some(d) = &soft {
                r.soften(d);
            }
            let m = r.cook(&cut, &fur).with_context(|| format!("model '{name}'"))?;
            let (tris, clusters) = (m.info.source_tris, m.clusters.len());
            Ok((m.save(&out)?, tris, clusters, t))
        })?;
        self.done(&out, &key)?;
        log::info!(
            "Model {name}: {tris} triangles, {clusters} clusters, {} pages, ray tracing {} (±{:.1} mm), {:.1} s",
            m.pages.len(),
            m.levels.first().map_or(m.figure.rt_indices.len() / 3, |l| l.tris as usize),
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
                k.starts_with(&format!("{MESH_VERSION}-{st}")) && k.contains("-cloth") == self.cloth(name).is_some()
            })
        });
        if old { Ok(self.mesh(name)?.info) } else { Model::info(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }
}
