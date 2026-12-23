//! Prefabs: aus einer Auswahl machen, einzelne Exemplare abändern, wieder auflösen.
use super::{Project, query::text};
use crate::{Item, ThingId, ThingKind, Value, json, text::key};
use anyhow::{Context, Result, ensure};
use glam::{DQuat, DVec3, EulerRot};

/// Lage eines Exemplars
struct Spot {
    pos: DVec3,
    rot: DQuat,
    deg: [f64; 3],
    scale: f64,
}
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
            let to = Spot { pos: -mid, rot: DQuat::IDENTITY, deg: [0.0; 3], scale: 1.0 };
            ids.iter().try_for_each(|id| p.transform(*id, &to))?;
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
            let num = |k: &str, i: usize, or: f64| v.get(k).and_then(|v| v.get(i)?.as_f64()).unwrap_or(or);
            let deg = v.get("rot").and_then(angles).unwrap_or_default().to_array();
            let pos = DVec3::from_array([0, 1, 2].map(|i| num("pos", i, 0.0)));
            let scale = v.get("scale").and_then(|s| s.as_f64()).unwrap_or(1.0);
            let s = Spot { pos, rot: turn(deg), deg, scale };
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
                p.transform(after, &s)?;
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
    /// Lage eines Dings in ein anderes Koordinatensystem bringen
    fn transform(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        let k = self.block(id).map(|b| b.key.clone()).unwrap_or_default();
        let still = s.rot == DQuat::IDENTITY && s.scale == 1.0;
        let items: Vec<Item> = match k.as_str() {
            "place" => self.rows(id).into_iter().map(|r| Item::row(id, r)).collect(),
            _ => vec![id.into()],
        };
        let river = self.get(id, "path").is_some() && k == "water";
        for i in items.into_iter().filter(|_| k != "scatter" && !river) {
            let p = self.value(i, "pos").as_ref().and_then(vec3).unwrap_or_default();
            self.set(i, "pos", short(s.pos + s.rot * (p * s.scale)))?;
            if still {
                continue;
            }
            if ["entity", "place", "prefab"].contains(&k.as_str()) {
                let r = self.value(i, "rot").as_ref().and_then(angles).unwrap_or_default().to_array();
                self.set(i, "rot", s.degrees(r))?;
            }
            let size = if ["mist", "water", "indoor"].contains(&k.as_str()) { "size" } else { "scale" };
            if s.scale != 1.0 && k != "light" {
                let v = self.value(i, size).unwrap_or(json!(1));
                self.set(i, size, times(&v, s.scale))?;
            }
        }
        if river {
            let v = self.get(id, "path").unwrap();
            self.set(id, "path", v.as_array().into_iter().flatten().filter_map(|q| s.river(q)).collect())?;
        }
        if k == "scatter" { self.transform_scatter(id, s) } else { Ok(()) }
    }
    fn transform_scatter(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        let on = self.get(id, "on").is_some_and(|v| v.as_array().is_some_and(|a| !a.is_empty()));
        let c = self.value(id, "center").unwrap_or_default();
        if !on || self.get(id, "center").is_some() {
            self.set(id, "center", s.flat(&c))?;
        }
        for k in ["along", "areas", "path", "paths", "avoid"] {
            if let Some(v) = self.get(id, k) {
                self.set(id, k, s.flat(&v))?;
            }
        }
        if s.scale != 1.0 {
            for k in ["radius", "scale", "path_width", "row", "margin"] {
                let v = self.value(id, k).unwrap_or(json!(0));
                self.set(id, k, times(&v, s.scale))?;
            }
        }
        Ok(())
    }
}
impl Spot {
    fn degrees(&self, r: [f64; 3]) -> Value {
        if self.deg[1] == 0.0 && self.deg[2] == 0.0 {
            return json!([round(r[0] + self.deg[0]), r[1], r[2]]);
        }
        let (y, x, z) = (self.rot * turn(r)).to_euler(EulerRot::YXZ);
        json!([y, x, z].map(|a| round(a.to_degrees())))
    }
    /// `[x, z]` oder `[x, z, radius]`, auch in Listen
    fn flat(&self, v: &Value) -> Value {
        let Some(a) = v.as_array() else { return v.clone() };
        if a.iter().any(|x| x.is_array()) || a.len() < 2 {
            return a.iter().map(|x| self.flat(x)).collect();
        }
        let n = |i: usize| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let q = self.pos + DQuat::from_rotation_y(self.deg[0].to_radians()) * DVec3::new(n(0), 0.0, n(1)) * self.scale;
        let mut out = vec![json!(round(q.x)), json!(round(q.z))];
        out.extend(a.get(2).map(|_| json!(round(n(2) * self.scale))));
        out.into()
    }
    fn river(&self, q: &Value) -> Option<Value> {
        let p = self.pos + self.rot * (vec3(q)? * self.scale);
        Some(json!([round(p.x), round(p.y), round(p.z), round(q.get(3)?.as_f64()? * self.scale)]))
    }
}
fn turn(r: [f64; 3]) -> DQuat {
    let [y, x, z] = r.map(f64::to_radians);
    DQuat::from_euler(EulerRot::YXZ, y, x, z)
}
/// Ein Ort. In 2D stehen dort nur zwei Zahlen
fn vec3(v: &Value) -> Option<DVec3> {
    let n = |i: usize| v.get(i)?.as_f64();
    Some(DVec3::new(n(0)?, n(1)?, n(2).unwrap_or(0.0)))
}
/// Drei Winkel, oder wie in 2D eine Zahl allein: um z
fn angles(v: &Value) -> Option<DVec3> {
    v.as_f64().map(|z| DVec3::new(0.0, 0.0, z)).or_else(|| vec3(v))
}
fn round(v: f64) -> f64 {
    (v * 1e4).round() / 1e4
}
fn short(v: DVec3) -> Value {
    json!(v.to_array().map(round))
}
fn times(v: &Value, s: f64) -> Value {
    match v {
        Value::Array(a) => a.iter().map(|x| times(x, s)).collect(),
        v => json!(round(v.as_f64().unwrap_or(1.0) * s)),
    }
}
