//! Rechennetze für Stoffe aufbereiten, `modell.weave` liegt neben dem aufbereiteten Modell.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Context, Result};
use skald_asset::{
    MESH_VERSION, RawMesh,
    weave::{FabricDesc, WEAVE_VERSION, Weave},
};
use std::{collections::BTreeMap, path::Path};

/// Aus `fabrics.toml` und allen Dateien in `fabrics/`
pub(in crate::assets) fn fabrics(game: &Path) -> Result<BTreeMap<String, FabricDesc>> {
    let mut all = BTreeMap::new();
    let one = Some(game.join("fabrics.toml")).filter(|f| files::exists(f));
    let more = files::list(game.join("fabrics")).into_iter().filter(|f| f.extension().is_some_and(|e| e == "toml"));
    for f in one.into_iter().chain(more) {
        let name = || f.display().to_string();
        let t: BTreeMap<String, FabricDesc> = toml::from_str(&files::read_to_string(&f)?).with_context(name)?;
        for (n, d) in t {
            d.check(&n).with_context(name)?;
            anyhow::ensure!(all.insert(n.clone(), d).is_none(), "{}: '{n}' already exists in another file", name());
        }
    }
    Ok(all)
}

impl Cooker {
    /// Steht das Modell als Stoff in `fabrics.toml`? Fehler darin meldet erst das Laden der Szene.
    pub(super) fn cloth(&self, name: &str) -> Option<FabricDesc> {
        fabrics(&self.game).ok()?.remove(name)
    }
    pub fn weave(&self, name: &str, d: &FabricDesc) -> Result<Weave> {
        let out = self.beside(name, "weave");
        let Some(st) = stamp(&self.mesh_files(name).0) else {
            return Weave::load(&out).with_context(|| format!("model '{name}' has no cloth, run skald build again"));
        };
        let key = format!("{MESH_VERSION}-{WEAVE_VERSION}-{st}-{}", serde_json::to_string(d)?);
        let mark = self.beside(name, "weave.key");
        if out.exists() && std::fs::read_to_string(&mark).is_ok_and(|k| k == key) {
            return Weave::load(&out);
        }
        let mut raw = RawMesh::load(&self.mesh_files(name).0)?;
        raw.soften(d);
        let w = Weave::new(&raw, &self.mesh(name)?, d).with_context(|| format!("fabrics.toml, '{name}'"))?;
        w.save(&out)?;
        self.replace(&mark, key.as_bytes())?;
        log::info!("Cloth {name}: {} points, {} triangles, {} vertices", w.knots.len(), w.tris.len(), w.threads.len());
        Ok(w)
    }
}
