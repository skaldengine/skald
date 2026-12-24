//! Was das Spiel oder eine Szene braucht, und ob alles da ist.
use super::{Assets, Load};
use crate::{files, world::CharDesc};
use anyhow::{Context, Result, bail, ensure};
use skald_render::MaterialDesc;
use skald_scene::SceneDesc;
use std::collections::{BTreeMap, BTreeSet};

/// Was auf der Grafikkarte liegen muss
#[derive(Default, Debug, PartialEq, Clone)]
pub struct Needs {
    pub models: BTreeSet<String>,
    pub sets: BTreeSet<String>,
}

impl Needs {
    pub fn add(&mut self, n: &Self) {
        self.models.extend(n.models.iter().cloned());
        self.sets.extend(n.sets.iter().cloned());
    }
}
/// Textursätze, die ein Material benutzt. Glattes Glas hat keinen
pub(super) fn layers(m: &MaterialDesc) -> impl Iterator<Item = &String> {
    m.every_set()
}
/// Textursätze, die auch ohne Material gebraucht werden
pub(super) fn base_sets(mats: &[(String, MaterialDesc)], flat: bool) -> BTreeSet<String> {
    if flat {
        return BTreeSet::new();
    }
    let moss = mats.iter().any(|(_, m)| m.moss > 0.0).then_some("moss");
    ["snow_fresh", "snow_packed"].into_iter().chain(moss).map(String::from).collect()
}

impl CharDesc {
    /// Modell der Figur und ihrer Waffe
    fn models(self) -> impl Iterator<Item = String> {
        std::iter::once(self.model).chain(self.weapon.map(|w| w.model).filter(|w| !w.is_empty()))
    }
}

impl Assets {
    fn character(&self, name: &str) -> Result<CharDesc> {
        self.toml(&format!("characters/{name}.toml"))
    }
    /// Alle Modelle, die das Spiel irgendwo benutzt: Szenen, Figuren, Waffen, preload. Ohne die Straßen und Höhlen der
    /// Länder: Dafür müsste man sie alle rechnen, auch wenn nur eine Szene beginnt, die keines hat
    pub fn all_models(&self) -> Result<BTreeSet<String>> {
        let mut m = self.unfold(self.info.preload.iter())?;
        for s in self.list("scenes", "toml") {
            let d = SceneDesc::load(self, &s)?;
            m.extend(d.models().cloned());
            if let Some(n) = &d.land {
                m.extend(self.land_models(n).with_context(|| format!("scenes/{s}.toml, land"))?);
            }
            m.extend(crate::sim::sim_models(&d, self)?);
            // Figuren kommen unten dazu, Materialien sind keine Modelle
            m.extend(self.unfold(d.preload.iter())?.into_iter().filter(|n| self.cook.has_mesh(n)));
        }
        for c in self.characters()? {
            m.extend(self.character(&c)?.models());
        }
        m.extend(self.thrown_models()?);
        self.add_shards(&mut m)?;
        Ok(m)
    }

    /// Was fehlt, bevor es ans Laden geht: eine Meldung statt vieler einzelner Fehler.
    pub fn ready(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.lacks(models)?;
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    /// Dasselbe für Läufe ohne Bild: Dort fehlen nur Modelle, denn an ihnen stößt man sich. Texturen sieht niemand, und
    /// in einem Server aus `skald build --server` gibt es keine
    pub fn ready_unseen(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.no_models(models);
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    fn no_models(&self, models: &BTreeSet<String>) -> Vec<String> {
        models.iter().filter(|m| !self.cook.has_mesh(m)).map(|m| format!("model '{m}'")).collect()
    }
    /// Alles, was davon fehlt, jedes für sich: `model 'x'`, `texture set 'y' (material 'z')`
    pub fn lacks(&self, models: &BTreeSet<String>) -> Result<Vec<String>> {
        let mats = self.materials()?;
        let mut miss = self.no_models(models);
        // Im fertigen Spiel fehlt mit Absicht, was keine Szene braucht, siehe [`Self::shipped_sets`]
        let all = !(files::finished() && self.info.load == Load::Scene);
        let used = mats.iter().filter(|_| all);
        let sets: BTreeMap<_, _> = used.flat_map(|(n, m)| layers(m).map(move |s| (s, n))).collect();
        miss.extend(
            sets.into_iter()
                .filter(|(s, _)| !self.cook.has_set(s))
                .map(|(s, m)| format!("texture set '{s}' (material '{m}')")),
        );
        let more = self.shader_sets(None)?.into_iter().filter(|s| !self.cook.has_set(s));
        miss.extend(more.map(|s| format!("texture set '{s}' (a shader in effects/ or scenes/)")));
        Ok(miss)
    }
    /// Gibt es in diesem Spiel nur 2D-Szenen?
    pub fn is_flat_game(&self) -> bool {
        let all = self.list("scenes", "toml");
        !all.is_empty() && all.iter().all(|s| SceneDesc::head(self, s).is_ok_and(|s| s.is_flat()))
    }
    fn missing(&self, miss: &[String]) -> String {
        let (n, name) = (miss.len(), self.game.file_name().unwrap_or_default().to_string_lossy());
        let [own, art] = [&self.game, &self.cook.art].map(|p| p.display().to_string());
        let mut t = format!(
            "The game '{name}' is missing {n} files: {}{}",
            miss[..n.min(5)].join(", "),
            if n > 5 { format!(" and {} more ('skald check --all' lists them)", n - 5) } else { String::new() }
        );
        t += &format!("\nSearched for models/ and textures/ in {own}, then in {art}.");
        if n > 5 && !self.cook.art.join("models").read_dir().is_ok_and(|mut d| d.next().is_some()) {
            t += "\nMany games keep their models and textures outside of the repository. The README of the game \
                  says where to get them.\n\
                  A game that needs nothing else:  skald new mygame";
        }
        t
    }

    /// Was diese Szene braucht. Ohne Szene, oder wenn das Spiel alles auf einmal lädt: das ganze Spiel.
    pub fn needs(&self, scene: Option<&str>) -> Result<Needs> {
        self.needs_with(scene, &self.materials()?)
    }
    /// Dasselbe mit anderen Materialien als denen aus der Datei
    pub fn needs_with(&self, scene: Option<&str>, mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        if let Some(scene) = scene.filter(|_| self.info.load == Load::Scene) {
            return self.of_scene(scene, mats);
        }
        let mut sets = base_sets(mats, self.is_flat_game());
        sets.extend(mats.iter().flat_map(|(_, m)| layers(m)).cloned());
        sets.extend(self.shader_sets(None)?);
        let mut models = self.all_models()?;
        for s in self.list("scenes", "toml") {
            if let Some(n) = SceneDesc::head(self, &s)?.land {
                models.extend(self.land(&n)?.parts.iter().map(|p| p.model.clone()));
            }
        }
        Ok(Needs { models, sets })
    }
    /// Nur diese Szene, auch wenn das Spiel alles auf einmal lädt
    pub fn needs_of(&self, scene: &str) -> Result<Needs> {
        self.of_scene(scene, &self.materials()?)
    }
    fn of_scene(&self, scene: &str, mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        let flat = SceneDesc::head(self, scene)?.is_flat();
        let mut sets = base_sets(mats, flat);
        if !flat {
            sets.extend(self.shader_sets(Some(scene))?);
        }
        let (models, used) = self.scene_needs(scene, mats)?;
        sets.extend(mats.iter().filter(|m| used.contains(&m.0)).flat_map(|(_, m)| layers(m)).cloned());
        Ok(Needs { models, sets })
    }
    /// Modelle und Materialien einer Szene
    fn scene_needs(
        &self,
        scene: &str,
        mats: &[(String, MaterialDesc)],
    ) -> Result<(BTreeSet<String>, BTreeSet<String>)> {
        let d = self.scene(scene)?;
        let mut models: BTreeSet<String> = d.models().cloned().collect();
        models.extend(crate::sim::sim_models(&d, self)?);
        let mut used: BTreeSet<String> = d.descs().flat_map(|e| e.paint.values().cloned()).collect();
        used.extend(d.fleet.values().flat_map(|c| c.desc.paint.values().cloned()));
        used.extend(d.traffic.iter().flat_map(|t| t.car.iter().flat_map(|c| c.paint.values().flatten().cloned())));
        used.extend(crate::sim::sim_materials(&d, self, mats)?);
        used.extend(d.decal.iter().map(|d| d.material.clone()));
        let chars = self.characters()?;
        let more = self.unfold(d.preload.iter().chain(&self.info.preload))?;
        for n in d.descs().filter_map(|e| e.character.as_ref()).chain(&more) {
            if chars.contains(n) {
                models.extend(self.character(n)?.models());
            } else if self.cook.has_mesh(n) {
                models.insert(n.clone());
            } else if !d.prefabs.contains_key(n) && !d.fleet.contains_key(n) && !self.shelf.has(n) {
                ensure!(
                    mats.iter().any(|m| m.0 == *n),
                    "preload: '{n}' is neither a character nor a model nor a car nor a prefab nor a material"
                );
                used.insert(n.clone());
            }
        }
        models.extend(self.thrown_models()?);
        self.add_shards(&mut models)?;
        for m in &models {
            match self.models.get(m) {
                Some(i) => used.extend(i.materials.iter().cloned()),
                None => used.extend(self.cook.mesh_info(m)?.materials),
            }
        }
        Ok((models, used))
    }
}
