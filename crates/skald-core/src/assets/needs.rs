use super::{Assets, Load};
use crate::world::CharDesc;
use anyhow::{Context, Result, ensure};
use skald_render::MaterialDesc;
use skald_scene::SceneDesc;
use skald_work::{alone, rest, through};
use std::collections::BTreeSet;

const MANY: usize = 64;
const ONCE: usize = 1024;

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
pub(super) struct Named {
    pub models: BTreeSet<String>,
    pub used: BTreeSet<String>,
    pub bare: BTreeSet<String>,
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
    pub(super) fn models_of(&self, character: &str) -> Result<Vec<String>> {
        Ok(self.character(character)?.models().collect())
    }
    pub fn all_models(&self) -> Result<BTreeSet<String>> {
        through(self.find_all_models())
    }
    async fn find_all_models(&self) -> Result<BTreeSet<String>> {
        if crate::FLAT {
            return Ok(BTreeSet::new());
        }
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
        if crate::FLAT {
            return Ok(BTreeSet::new());
        }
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

    pub fn needs(&self, scene: Option<&str>) -> Result<Needs> {
        through(self.find_needs(scene, &[]))
    }
    pub fn needs_for(&self, scene: &str, more: &[String]) -> Result<Needs> {
        through(self.find_needs(Some(scene), more))
    }
    pub fn needs_with(&self, scene: &str, more: &[String], mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        through(self.find_needs_with(Some(scene), more, mats))
    }
    pub fn needs_of(&self, scene: &str) -> Result<Needs> {
        through(self.find_needs_of(scene))
    }
    pub(crate) async fn find_needs(&self, scene: Option<&str>, more: &[String]) -> Result<Needs> {
        let mats = self.materials()?;
        rest().await;
        self.find_needs_with(scene, more, &mats).await
    }
    pub(crate) async fn find_needs_of(&self, scene: &str) -> Result<Needs> {
        let mats = self.materials()?;
        rest().await;
        self.of_scene(scene, &[], &mats).await
    }
    async fn find_needs_with(
        &self,
        scene: Option<&str>,
        more: &[String],
        mats: &[(String, MaterialDesc)],
    ) -> Result<Needs> {
        if crate::FLAT {
            return Ok(Needs::default());
        }
        if let Some(scene) = scene.filter(|_| self.info.load == Load::Scene) {
            return self.of_scene(scene, more, mats).await;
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
        match scene {
            None => models.extend(self.told_models()?),
            Some(s) if !more.is_empty() => {
                let own = self.of_scene(s, more, mats).await?;
                sets.extend(own.sets);
                models.extend(own.models);
            }
            _ => {}
        }
        let example = scene.filter(|s| self.packs.is_example(s));
        if let Some(s) = example {
            let own = self.of_scene(s, more, mats).await?;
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
    async fn of_scene(&self, scene: &str, more: &[String], mats: &[(String, MaterialDesc)]) -> Result<Needs> {
        if crate::FLAT {
            return Ok(Needs::default());
        }
        let flat = SceneDesc::head(self, scene)?.is_flat();
        let mut sets = base_sets(mats, flat);
        if !flat {
            sets.extend(self.shader_sets(Some(scene))?);
        }
        rest().await;
        let Named { models, mut used, .. } = self.named(&self.scene_with(scene, more)?, mats).await?;
        rest().await;
        used.extend(self.wear(&models).await?.into_iter().flat_map(|m| m.1));
        rest().await;
        let shelf = self.shelf_for(mats);
        sets.extend(mats.iter().filter(|m| used.contains(&m.0)).flat_map(|(_, m)| m.every_set(&shelf)).cloned());
        Ok(Needs { models, sets })
    }
    pub(super) async fn named(&self, d: &SceneDesc, mats: &[(String, MaterialDesc)]) -> Result<Named> {
        rest().await;
        let mut bare = crate::sim::sim_models(d, self)?.into_iter().collect::<BTreeSet<String>>();
        let mut used: BTreeSet<String> = d.paints().cloned().collect();
        used.extend(d.fleet.values().flat_map(|c| c.desc.paint.values().cloned()));
        used.extend(d.traffic.iter().flat_map(|t| t.car.iter().flat_map(|c| c.paint.values().flatten().cloned())));
        used.extend(crate::sim::sim_materials(d, self, mats)?);
        let chars = self.characters()?;
        let more = self.unfold(d.preload.iter().chain(&self.info.preload))?;
        let named: Vec<&String> = d.descs().filter_map(|e| e.character.as_ref()).chain(&more).collect();
        for n in named {
            if chars.contains(n) {
                bare.extend(self.character(n)?.models());
            } else if self.cook.has_mesh(n) {
                bare.insert(n.clone());
            } else if !d.prefabs.contains_key(n) && !d.fleet.contains_key(n) && !self.shelf.has(n) {
                ensure!(
                    mats.iter().any(|m| m.0 == *n),
                    "preload: '{n}' is neither a character nor a model nor a car nor a prefab nor a material"
                );
                used.insert(n.clone());
            }
            rest().await;
        }
        bare.extend(self.thrown_models()?);
        let mut models: BTreeSet<String> = d.models().chain(&bare).cloned().collect();
        self.add_shards(&mut models)?;
        Ok(Named { models, used, bare })
    }
    pub(super) async fn wear<'a>(&self, models: &'a BTreeSet<String>) -> Result<Vec<(&'a String, Vec<String>)>> {
        let (known, new): (Vec<&String>, Vec<_>) = models.iter().partition(|m| self.models.contains_key(*m));
        let mut out = vec![];
        for m in known {
            out.push((m, self.models[m].materials.clone()));
            rest().await;
        }
        for some in new.chunks(if alone() || new.len() < MANY { 1 } else { ONCE }) {
            out.extend(some.iter().copied().zip(self.heads(some)?.into_iter().map(|i| i.materials)));
            rest().await;
        }
        Ok(out)
    }
}
