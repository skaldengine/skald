use super::{
    Layer, Outline, Stage,
    differs::{Differs, What, same_as_prefab},
    outline::{join, parent},
    relocate::Moved,
};
use crate::{Value, project::Project};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

impl Project {
    pub(crate) fn apply(
        &mut self,
        stage: &Stage,
        what: &str,
        key: Option<&str>,
        to: Option<&str>,
    ) -> Result<(usize, Moved)> {
        let outline = self.outline(stage);
        let i = outline.one(self, what)?;
        let shown = outline.all[i].shown();
        let (instance, all) = self.chosen(&outline, i, key)?;
        ensure!(!all.is_empty(), "{}", same_as_prefab(&format!("'{shown}'"), key));
        let id = outline.all[instance].own().context("the object does not exist any more")?;
        self.call(&match key {
            Some(key) => format!("Apply {key} of {shown}"),
            None => format!("Apply {shown} to its prefab"),
        });
        let mut out = Moved::default();
        let mut prefab = outline.all[instance].prefab.clone().unwrap_or_default();
        let (values, rest): (Vec<Differs>, Vec<Differs>) =
            all.into_iter().partition(|d| matches!(d.what, What::Value { .. }));
        for Differs { path, part, what } in values {
            let What::Value { way, own, .. } = what else { continue };
            let (name, target) = self.origin_of(&outline, instance, &part, to)?;
            let aim = Stage::Prefab(name.clone());
            let inside = self.outline(&aim);
            let entry = &inside.all[inside.one(self, &format!("/{target}"))?];
            self.set_key(&aim, entry, &spoken(&way), own, true)?;
            self.drop_if_same(stage, &path, &Layer { id, part }, &way)?;
            prefab = name;
        }
        for Differs { path, part, what } in rest {
            let added = what == What::Added;
            let above = if added { parent(&part) } else { &part };
            let (name, target) = self.origin_of(&outline, instance, above, to)?;
            let aim = Stage::Prefab(name.clone());
            if added {
                let target = join(&target, path.rsplit('/').next().unwrap_or_default());
                let inside = self.outline(&aim);
                ensure!(inside.at(&target).is_none(), "the prefab '{name}' already has an object '{target}'");
                self.adopt(&outline, &path, &aim, &target)?;
                let old = super::names::paths(&outline);
                out.warnings.extend(self.settle_names(&aim, &old, &outline.all[instance].path, &target)?);
            } else {
                let inside = self.outline(&aim);
                let hit = inside.one(self, &format!("/{target}"))?;
                let gone = self.drop_objects(&inside, &[hit])?;
                out.references.extend(gone.references);
            }
            prefab = name;
        }
        Ok((self.copies(&prefab)?, out))
    }
    fn origin_of(&self, outline: &Outline, instance: usize, part: &str, to: Option<&str>) -> Result<(String, String)> {
        let shown = join(&outline.all[instance].path, part);
        let mut name = outline.all[instance].prefab.clone().unwrap_or_default();
        let (mut path, mut seen) = (part.to_string(), vec![]);
        loop {
            if to.is_none_or(|to| to == name) {
                return Ok((name, path));
            }
            seen.push(name.clone());
            let inside = self.outline(&Stage::Prefab(name));
            let next = inside.at(&path).and_then(|i| self.instance(&inside, i).ok()).map(|i| &inside.all[i]);
            let Some(next) = next else {
                bail!("'{shown}' does not come from '{}', only from {}", to.unwrap_or_default(), seen.join(", "));
            };
            path = path[next.path.len()..].trim_start_matches('/').to_string();
            name = next.prefab.clone().unwrap_or_default();
        }
    }
    fn copies(&mut self, prefab: &str) -> Result<usize> {
        let of = Stage::Prefab(prefab.into());
        let users = self.users(std::slice::from_ref(&of));
        for stage in &users {
            self.stage_files(stage).iter().try_for_each(|f| self.open(f))?;
        }
        let mut inside: BTreeMap<String, usize> = BTreeMap::from([(prefab.to_string(), 1)]);
        let (prefabs, scenes): (Vec<&Stage>, Vec<&Stage>) = users.iter().partition(|s| s.is_prefab());
        let count = |p: &Self, stage: &Stage, inside: &BTreeMap<String, usize>| -> usize {
            let files = p.stage_files(stage);
            let blocks = files.iter().filter_map(|f| p.files.get(f)).flat_map(|f| &f.blocks).filter(|b| b.may_copy());
            let one = |b: &std::sync::Arc<crate::text::Block>| {
                let name = b.values().get("prefab").and_then(Value::as_str)?;
                Some(inside.get(name).copied().unwrap_or(0) * b.rows().map_or(1, |r| r.count()))
            };
            blocks.filter_map(one).sum()
        };
        for _ in 0..prefabs.len() {
            for stage in &prefabs {
                if let Stage::Prefab(name) = stage {
                    let n = count(self, stage, &inside);
                    inside.insert(name.clone(), n);
                }
            }
        }
        Ok(scenes.into_iter().map(|s| count(self, s, &inside)).sum())
    }
}
pub(super) fn spoken(way: &[String]) -> String {
    way.iter().map(|w| crate::text::key(w)).collect::<Vec<_>>().join(".")
}
