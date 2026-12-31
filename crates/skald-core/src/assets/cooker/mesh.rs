use super::{Cooker, alone::Alone, shards::whole, stamp};
use crate::files;
use anyhow::{Context, Result, ensure};
use skald_asset::{MESH_VERSION, MeshInfo, Model, RawMesh, with_room};
use skald_work::Instant;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

const SOLID: &str = "-fill-leaves";
const FACING: &str = "-fill-facing";

#[derive(Default)]
pub struct Marked {
    stand: Vec<(PathBuf, Option<String>)>,
    names: [Vec<String>; 3],
}
fn marked<'a>(dirs: impl Iterator<Item = &'a Path>, last: &Mutex<Marked>) -> [Vec<String>; 3] {
    let of = |d: &Path| files::list(d.join("materials")).into_iter().chain([d.join("materials.toml")]);
    let stand: Vec<_> = dirs.flat_map(of).map(|f| (f.clone(), stamp(&f))).collect();
    let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
    if last.stand != stand {
        let mut t = toml::Table::new();
        for (f, _) in &stand {
            t.extend(files::read_to_string(f).ok().and_then(|s| s.parse::<toml::Table>().ok()).unwrap_or_default());
        }
        let on = |m: &toml::Value, key| m.get(key).and_then(|c| c.as_bool()) == Some(true);
        let names =
            ["cutout", "fur", "sticker"].map(|k| t.iter().filter(|(_, m)| on(m, k)).map(|(n, _)| n.clone()).collect());
        *last = Marked { stand, names };
    }
    last.names.clone()
}

impl Cooker {
    pub fn mesh(&self, name: &str) -> Result<Model> {
        ensure!(!crate::FLAT, "the model '{name}' is 3D, and this program plays 2D scenes only");
        if whole(name).is_some() {
            return self.shard(name);
        }
        self.packs.allows(&format!("models/{name}.skraw"))?;
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(
                files::exists(&out),
                "Model '{name}' does not exist. Expected: {}{}",
                raw.display(),
                self.deeper(name)
            );
            return Model::open(&out).with_context(|| format!("model '{name}'"));
        };
        self.known.read(format!("models/{name}"), &st);
        let mut key = format!("{MESH_VERSION}-{st}");
        let (mats, figure) = RawMesh::head(&raw).unwrap_or_default();
        let dirs = self.packs.dirs().chain([self.game.as_path()]);
        let [cut, fur, stickers] =
            marked(dirs, &self.marked).map(|all| mats.iter().filter(|m| all.contains(m)).cloned().collect::<Vec<_>>());
        if !cut.is_empty() {
            key += &format!("-{}-grow-wood-fray", cut.join(","));
        }
        if cut.is_empty() && !figure {
            key += SOLID;
        }
        if figure {
            key += "-strands-close";
        }
        let soft = self.cloth(name);
        if let Some(d) = &soft {
            key += &format!("-{}-cloth", d.materials.join(","));
        }
        if !fur.is_empty() {
            key += &format!("-fur3-{}", fur.join(","));
        }
        if !stickers.is_empty() {
            key += &format!("-stickers-{}", stickers.join(","));
        }
        let track = self.track_file(name).filter(|f| *f == raw);
        if let Some(f) = &track {
            key += &self.track_key(f);
        }
        let kept = || -> Result<Option<Model>> {
            let m = if self.fresh(&out, &key) { Some(Model::open(&out)?) } else { None };
            Ok(m.filter(|m| m.info.rt_error <= m.info.radius * 2.0))
        };
        if let Some(m) = kept()? {
            return Ok(m);
        }
        let _alone = Alone::with(&out);
        if let Some(m) = kept()? {
            return Ok(m);
        }
        std::fs::create_dir_all(out.parent().unwrap())?;
        let need = std::fs::metadata(&raw).map_or(0, |d| d.len() * 8);
        if key.contains(SOLID)
            && track.is_none()
            && self.fresh(&out, &key.replace(SOLID, FACING))
            && !with_room(need / 2, || RawMesh::load(&raw))?.has_leaves()
        {
            self.done(&out, &key)?;
            if let Some(m) = kept()? {
                return Ok(m);
            }
        }
        let (m, tris, clusters, t) = with_room(need, || -> Result<_> {
            let t = Instant::now();
            let mut r = track.as_ref().map_or_else(|| RawMesh::load(&raw), |f| self.raw_track(f))?;
            if let Some(d) = &soft {
                r.soften(d);
            }
            let m = r.cook_with(&cut, &fur, &stickers).with_context(|| format!("model '{name}'"))?;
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
    pub fn mesh_info(&self, name: &str) -> Result<MeshInfo> {
        ensure!(!crate::FLAT, "the model '{name}' is 3D, and this program plays 2D scenes only");
        if whole(name).is_some() {
            return self.shard_info(name);
        }
        let (raw, out) = self.mesh_files(name);
        let old = stamp(&raw).is_some_and(|st| {
            self.known.read(format!("models/{name}"), &st);
            !std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| {
                k.starts_with(&format!("{MESH_VERSION}-{st}")) && k.contains("-cloth") == self.cloth(name).is_some()
            })
        });
        if old { Ok(self.mesh(name)?.info) } else { self.head(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }
}
