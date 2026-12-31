use super::{Assets, needs::Named};
use crate::{files, scene::SceneDesc};
use anyhow::{Result, ensure};
use skald_render::{MaterialDesc, Worn};
use skald_work::{rest, through};
use std::collections::{BTreeMap, BTreeSet};

type Painted<'a> = BTreeMap<&'a String, BTreeSet<&'a String>>;

fn painted<'a>(d: &'a SceneDesc, bare: &BTreeSet<String>) -> Painted<'a> {
    let one = d.entity.iter().map(|e| (&e.model, &e.paint));
    let rows = d.place.iter().flat_map(|p| p.models.iter().map(|m| (m, &p.base.paint)));
    let (mut out, mut uses) = (Painted::new(), BTreeMap::<&String, i32>::new());
    for (m, paint) in one.chain(rows) {
        out.entry(m).and_modify(|all| all.retain(|k| paint.contains_key(*k))).or_insert_with(|| paint.keys().collect());
        *uses.entry(m).or_default() -= 1;
    }
    d.models().for_each(|m| *uses.entry(m).or_default() += 1);
    out.retain(|m, all| !all.is_empty() && uses[*m] <= 0 && !bare.contains(*m));
    out
}

impl Assets {
    pub fn solid_scenes(&self) -> Vec<String> {
        let solid = |s: &String| SceneDesc::head(self, s).is_ok_and(|d| !d.is_flat());
        self.list("scenes", "toml").into_iter().filter(solid).collect()
    }
    pub fn worn_by(&self, scene: &str, more: &[String]) -> Result<Worn> {
        through(self.find_worn(scene, more, false))
    }
    pub fn worn_if_cooked(&self, scene: &str) -> Result<Worn> {
        through(self.find_worn(scene, &[], !files::finished()))
    }
    async fn find_worn(&self, scene: &str, more: &[String], cooked: bool) -> Result<Worn> {
        let (mats, mut out) = (self.materials()?, Worn::default());
        if crate::FLAT || !mats.iter().any(|m| m.1.shader.is_some()) {
            return Ok(out);
        }
        let (mut next, mut seen) = (vec![scene.to_string()], BTreeSet::from([scene.to_string()]));
        while let Some(s) = next.pop() {
            let d = self.scene_with(&s, if s == scene { more } else { &[] })?;
            for (shader, ground) in self.shaders_in(&d, &mats, cooked).await? {
                let all = if ground { &mut out.grounds } else { &mut out.shaders };
                all.insert(shader);
            }
            next.extend(d.zone.iter().map(|z| z.scene.clone()).filter(|z| seen.insert(z.clone())));
        }
        out.alone = self.solid_scenes().iter().all(|s| seen.contains(s));
        Ok(out)
    }
    async fn shaders_in(
        &self,
        d: &SceneDesc,
        mats: &[(String, MaterialDesc)],
        cooked: bool,
    ) -> Result<BTreeSet<(String, bool)>> {
        let Named { models, mut used, bare } = self.named(d, mats).await?;
        if cooked {
            let new = models.iter().find(|m| !self.models.contains_key(*m) && !self.cook.mesh_files(m).1.exists());
            ensure!(new.is_none(), "the model '{}' is not prepared yet", new.unwrap());
        }
        let over = painted(d, &bare);
        for (m, all) in self.wear(&models).await? {
            let hidden = over.get(m);
            used.extend(all.into_iter().filter(|n| !hidden.is_some_and(|h| h.contains(n))));
        }
        rest().await;
        let used = mats.iter().filter(|m| used.contains(&m.0));
        Ok(used.filter_map(|m| Some((m.1.shader.clone()?, m.1.ground))).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{EntityDesc, ScatterDesc};

    #[test]
    fn a_material_that_is_painted_over_everywhere_is_not_there() {
        let thing = |paint: &[&str]| {
            let paint = paint.iter().map(|k| (k.to_string(), "mud".to_string())).collect();
            EntityDesc { model: "floor".into(), paint, ..Default::default() }
        };
        let of = |d: &SceneDesc, bare: &[&str]| -> Vec<String> {
            let bare = bare.iter().map(|b| b.to_string()).collect();
            painted(d, &bare).into_values().flatten().cloned().collect()
        };
        let all = |entity: Vec<EntityDesc>| {
            let mut d = SceneDesc::default();
            d.entity = entity;
            d
        };
        let both = || thing(&["dust", "sand"]);
        assert_eq!(of(&all(vec![both()]), &[]), ["dust", "sand"]);
        assert_eq!(of(&all(vec![both(), thing(&["dust"])]), &[]), ["dust"]);
        assert!(of(&all(vec![both(), thing(&[])]), &[]).is_empty());
        assert!(of(&all(vec![both()]), &["floor"]).is_empty(), "a script puts it somewhere as it is");
        let mut d = all(vec![both()]);
        d.scatter.push(ScatterDesc { models: vec!["floor".into()], ..Default::default() });
        assert!(of(&d, &[]).is_empty());
    }
}
