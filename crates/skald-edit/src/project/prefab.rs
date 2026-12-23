//! Prefabs: aus einer Auswahl machen, einzelne Exemplare abändern, wieder auflösen.
use super::{
    Project,
    carry::{Spot, short, vec3},
    query::text,
};
use crate::{Item, ThingId, ThingKind, Value, json, text::key};
use anyhow::{Context, Result, ensure};
use glam::DVec3;

impl Project {
    /// Aus Dingen einer Szene das Prefab `name` machen (`prefabs/<name>.toml`) und an ihre Stelle ein `[[prefab]]` setzen.
    /// `pivot` ist sein Nullpunkt in der Welt, ohne Angabe die Mitte der Dinge auf Höhe des untersten.
    /// Namen bleiben gültig: Das Exemplar bekommt selbst keinen.
    pub fn make_prefab(&mut self, ids: &[ThingId], name: &str, pivot: Option<[f64; 3]>) -> Result<ThingId> {
        let file = format!("prefabs/{name}.toml");
        let first = *ids.first().context("select something first")?;
        self.edit(&format!("Make prefab {name}"), |p| {
            for id in ids {
                let k = p.block(*id).map(|b| b.key.clone()).context("the thing does not exist any more")?;
                ensure!(ThingKind::from_key(&k).is_some_and(|k| k != ThingKind::Zone), "[{k}] cannot be in a prefab");
            }
            p.create(&file)?;
            let mid = pivot.map_or_else(|| p.middle(ids), DVec3::from_array);
            let (scene, at) = p.need(first)?;
            let before = p.files[&scene].blocks[..at].iter().rev().find(|b| b.is_thing() && !ids.contains(&b.id));
            let before = before.map(|b| b.id).or_else(|| p.root(&scene));
            let to = Spot::new(-mid, [0.0; 3], 1.0);
            ids.iter().try_for_each(|id| p.carry(*id, &to))?;
            p.move_to(ids, &file, None)?;
            p.add(&scene, ThingKind::Prefab, json!({"prefab": name, "pos": short(mid)}), before)
        })
    }
    /// Ein `[[prefab]]` durch seine Dinge ersetzen. Eigene Abweichungen (`set`, `without`) gelten dabei weiter.
    pub fn unpack(&mut self, instance: ThingId) -> Result<Vec<ThingId>> {
        self.edit("Unpack prefab", |p| {
            let b = p.block(instance).context("the thing does not exist any more")?;
            ensure!(b.key == "prefab" && b.list, "only a [[prefab]] can be unpacked");
            let (file, own) = (format!("prefabs/{}.toml", text(b, "prefab")), text(b, "name").to_string());
            let v = b.values().clone();
            ensure!(v.get("ground") != Some(&json!(true)), "a prefab with ground = true cannot be unpacked");
            let s = Spot::of(|k| v.get(k).cloned());
            p.open(&file)?;
            let gone: Vec<&str> = v["without"].as_array().into_iter().flatten().filter_map(|n| n.as_str()).collect();
            let (scene, _) = p.need(instance)?;
            let (mut after, mut out) = (instance, vec![]);
            for id in p.things(&file) {
                let b = p.block(id).unwrap();
                let name = text(b, "name").to_string();
                if b.key.is_empty() || (!name.is_empty() && gone.contains(&name.as_str())) {
                    continue;
                }
                after = p.insert(&scene, Some(after), &b.to_text())?;
                out.push(after);
                for (k, w) in v["set"].get(&name).and_then(|s| s.as_object()).into_iter().flatten() {
                    p.lay(after, &key(k), w)?;
                }
                p.carry(after, &s)?;
                if !own.is_empty() && !name.is_empty() {
                    p.set(after, "name", json!(format!("{own}/{name}")))?;
                }
            }
            p.delete(&[instance.into()])?;
            Ok(out)
        })
    }
    /// Einen Wert nur an diesem Exemplar ändern. `part` ist der Name des Teils im Prefab, siehe [`Self::part_name`].
    pub fn set_part(&mut self, instance: ThingId, part: &str, path: &str, v: Value) -> Result<()> {
        ensure!(!part.is_empty(), "a part needs a name before one instance can differ from the others");
        self.set(instance, &format!("set.{}.{path}", key(part)), v)
    }
    /// Abweichung dieses Exemplars, `None`: Es gilt, was im Prefab steht
    pub fn part(&self, instance: ThingId, part: &str, path: &str) -> Option<Value> {
        self.get(instance, &format!("set.{}.{path}", key(part)))
    }
    /// Zurück zu dem, was im Prefab steht. Ohne `path` alle Abweichungen des Teils
    pub fn reset_part(&mut self, instance: ThingId, part: &str, path: Option<&str>) -> Result<()> {
        self.edit("Reset part", |p| {
            let whole = format!("set.{}", key(part));
            p.unset(instance, &path.map_or(whole.clone(), |x| format!("{whole}.{x}")))?;
            for k in [whole.as_str(), "set"] {
                if p.get(instance, k).is_some_and(|v| v.as_object().is_some_and(|o| o.is_empty())) {
                    p.unset(instance, k)?;
                }
            }
            Ok(())
        })
    }
    /// Name eines Teils in der Datei seines Prefabs. Hat es noch keinen, bekommt es dort einen.
    pub fn part_name(&mut self, part: ThingId) -> Result<String> {
        let i = self.info(part).context("the thing does not exist any more")?;
        if !i.name.is_empty() {
            return Ok(i.name);
        }
        let used: Vec<String> = self.list(&i.file).into_iter().map(|i| i.name).collect();
        let more = (2..).map(|n| format!("{}_{n}", i.label));
        let name = std::iter::once(i.label.clone()).chain(more).find(|n| !used.contains(n)).unwrap();
        self.set(part, "name", json!(name))?;
        Ok(name)
    }
    /// Tabelle Schlüssel für Schlüssel darüberlegen
    fn lay(&mut self, id: ThingId, path: &str, v: &Value) -> Result<()> {
        match v.as_object().filter(|_| self.get(id, path).is_some_and(|o| o.is_object())) {
            Some(o) => o.iter().try_for_each(|(k, v)| self.lay(id, &format!("{path}.{}", key(k)), v)),
            None => self.set(id, path, v.clone()),
        }
    }
    /// Mitte in der Ebene, unterster Punkt in der Höhe
    fn middle(&self, ids: &[ThingId]) -> DVec3 {
        let mut all: Vec<DVec3> = vec![];
        for id in ids {
            let rows = self.rows(*id);
            all.extend(rows.iter().filter_map(|r| vec3(&self.get(Item::row(*id, *r), "pos")?)));
            all.extend(self.get(*id, "pos").as_ref().and_then(vec3));
        }
        if all.is_empty() {
            return DVec3::ZERO;
        }
        let (a, b) = all.iter().fold((all[0], all[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        DVec3::new((a.x + b.x) / 2.0, a.y, (a.z + b.z) / 2.0)
    }
}
