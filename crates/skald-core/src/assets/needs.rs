use super::{Assets, Load};
use crate::{files, world::CharDesc};
use anyhow::{Context, Result, bail, ensure};
use skald_render::MaterialDesc;
use skald_scene::SceneDesc;
use skald_work::{rest, through};
use std::collections::{BTreeMap, BTreeSet};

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
pub(super) fn base_sets(mats: &[(String, MaterialDesc)], flat: bool) -> BTreeSet<String> {
    if flat {
        return BTreeSet::new();
    }
    let moss = mats.iter().any(|(_, m)| m.moss > 0.0).then_some("moss");
    ["snow_fresh", "snow_packed"].into_iter().chain(moss).map(String::from).collect()
}

impl CharDesc {
    fn models(self) -> impl Iterator<Item = String> {
        std::iter::once(self.model).chain(self.weapon.map(|w| w.model).filter(|w| !w.is_empty()))
    }
}

impl Assets {
    fn character(&self, name: &str) -> Result<CharDesc> {
        self.toml(&format!("characters/{name}.toml"))
    }
    pub fn all_models(&self) -> Result<BTreeSet<String>> {
        through(self.find_all_models())
    }
    async fn find_all_models(&self) -> Result<BTreeSet<String>> {
        let mut m = self.unfold(self.info.preload.iter())?;
        for s in self.list("scenes", "toml") {
            self.models_in(&s, &mut m)?;
            rest().await;
        }
        for c in self.characters()? {
            m.extend(self.character(&c)?.models());
            rest().await;
        }
        m.extend(self.thrown_models()?);
        self.add_shards(&mut m)?;
        Ok(m)
    }
    fn models_in(&self, scene: &str, m: &mut BTreeSet<String>) -> Result<SceneDesc> {
        let d = SceneDesc::load(self, scene)?;
        m.extend(d.models().cloned());
        if let Some(n) = &d.land {
            m.extend(self.land_models(n).with_context(|| format!("scenes/{scene}.toml, land"))?);
        }
        m.extend(crate::sim::sim_models(&d, self)?);
        m.extend(self.unfold(d.preload.iter())?.into_iter().filter(|n| self.cook.has_mesh(n)));
        Ok(d)
    }
    pub fn example_models(&self, scene: &str) -> Result<BTreeSet<String>> {
        let mut m = BTreeSet::new();
        if self.packs.is_example(scene) {
            let zones = self.models_in(scene, &mut m)?.zone;
            for z in zones.iter().filter(|z| self.packs.is_example(&z.scene)) {
                self.models_in(&z.scene, &mut m)?;
            }
            self.add_shards(&mut m)?;
        }
        Ok(m)
    }
    pub fn models_for(&self, scene: &str) -> Result<BTreeSet<String>> {
        let mut m = self.all_models()?;
        m.extend(self.example_models(scene)?);
        Ok(m)
    }

    pub fn ready(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.lacks(models)?;
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    pub fn ready_unseen(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.no_models(models);
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    fn no_models(&self, models: &BTreeSet<String>) -> Vec<String> {
        models.iter().filter(|m| !self.cook.has_mesh(m)).map(|m| format!("model '{m}'")).collect()
    }
    pub fn lacks(&self, models: &BTreeSet<String>) -> Result<Vec<String>> {
        let mats = self.materials()?;
        let mut miss = self.no_models(models);
        let all = !(files::finished() && self.info.load == Load::Scene);
        let used = mats.iter().filter(|_| all);
        let shelf = self.shelf_for(&mats);
        let sets: BTreeMap<_, _> = used.flat_map(|(n, m)| m.every_set(&shelf).map(move |s| (s, n))).collect();
        miss.extend(
            sets.into_iter()
                .filter(|(s, _)| !self.cook.has_set(s))
                .map(|(s, m)| format!("texture set '{s}' (material '{m}')")),
        );
        let more = self.shader_sets(None)?.into_iter().filter(|s| !self.cook.has_set(s));
        miss.extend(more.map(|s| format!("texture set '{s}' (a shader in effects/ or scenes/)")));
        Ok(miss)
    }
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

    pub fn needs(&self, scene: Option<&str>) -> Result<Needs> {
        through(self.find_needs(scene))
    }
    pub fn needs_with(&self, scene: Option<&str>, mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        through(self.find_needs_with(scene, mats))
    }
    pub fn needs_of(&self, scene: &str) -> Result<Needs> {
        through(self.find_needs_of(scene))
    }
    pub(crate) async fn find_needs(&self, scene: Option<&str>) -> Result<Needs> {
        let mats = self.materials()?;
        rest().await;
        self.find_needs_with(scene, &mats).await
    }
    pub(crate) async fn find_needs_of(&self, scene: &str) -> Result<Needs> {
        let mats = self.materials()?;
        rest().await;
        self.of_scene(scene, &mats).await
    }
    async fn find_needs_with(&self, scene: Option<&str>, mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        if let Some(scene) = scene.filter(|_| self.info.load == Load::Scene) {
            return self.of_scene(scene, mats).await;
        }
        let mut sets = base_sets(mats, self.is_flat_game());
        {
            let shelf = self.shelf_for(mats);
            sets.extend(mats.iter().flat_map(|(_, m)| m.every_set(&shelf)).cloned());
        }
        rest().await;
        sets.extend(self.shader_sets(None)?);
        rest().await;
        let mut models = self.find_all_models().await?;
        let example = scene.filter(|s| self.packs.is_example(s));
        if let Some(s) = example {
            let own = self.of_scene(s, mats).await?;
            sets.extend(own.sets);
            models.extend(own.models);
            models.extend(self.example_models(s)?);
        }
        for s in self.list("scenes", "toml").into_iter().chain(example.map(String::from)) {
            if let Some(n) = SceneDesc::head(self, &s)?.land {
                models.extend(self.land(&n)?.parts.iter().map(|p| p.model.clone()));
            }
            rest().await;
        }
        Ok(Needs { models, sets })
    }
    async fn of_scene(&self, scene: &str, mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        let flat = SceneDesc::head(self, scene)?.is_flat();
        let mut sets = base_sets(mats, flat);
        if !flat {
            sets.extend(self.shader_sets(Some(scene))?);
        }
        rest().await;
        let (models, used) = self.scene_needs(scene, mats).await?;
        rest().await;
        let shelf = self.shelf_for(mats);
        sets.extend(mats.iter().filter(|m| used.contains(&m.0)).flat_map(|(_, m)| m.every_set(&shelf)).cloned());
        Ok(Needs { models, sets })
    }
    async fn scene_needs(
        &self,
        scene: &str,
        mats: &[(String, MaterialDesc)],
    ) -> Result<(BTreeSet<String>, BTreeSet<String>)> {
        let d = self.scene(scene)?;
        rest().await;
        let mut models: BTreeSet<String> = d.models().cloned().collect();
        models.extend(crate::sim::sim_models(&d, self)?);
        let mut used: BTreeSet<String> = d.paints().cloned().collect();
        used.extend(d.fleet.values().flat_map(|c| c.desc.paint.values().cloned()));
        used.extend(d.traffic.iter().flat_map(|t| t.car.iter().flat_map(|c| c.paint.values().flatten().cloned())));
        used.extend(crate::sim::sim_materials(&d, self, mats)?);
        let chars = self.characters()?;
        let more = self.unfold(d.preload.iter().chain(&self.info.preload))?;
        let named: Vec<&String> = d.descs().filter_map(|e| e.character.as_ref()).chain(&more).collect();
        for n in named {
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
            rest().await;
        }
        models.extend(self.thrown_models()?);
        self.add_shards(&mut models)?;
        rest().await;
        for m in &models {
            match self.models.get(m) {
                Some(i) => used.extend(i.materials.iter().cloned()),
                None => used.extend(self.cook.mesh_info(m)?.materials),
            }
            rest().await;
        }
        Ok((models, used))
    }
}
