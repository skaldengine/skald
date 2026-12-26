use super::Objects;
use crate::{ThingId, ThingKind, Value, actions::Args, json, project::Project};
use anyhow::{Context, Result};
use serde_json::Map;

const MOVES: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const WORDS: [&str; 5] = ["prefab", "model", "character", "sprite", "effect"];

impl Project {
    pub fn has_objects(&self, file: &str) -> bool {
        self.objects(file).is_some_and(|all| !all.is_old() && !(all.is_empty() && self.has_old_rows(&all)))
    }
    fn has_old_rows(&self, all: &Objects) -> bool {
        let files = self.stage_files(&all.outline.stage);
        let mut blocks = files.iter().filter_map(|f| self.files.get(f)).flat_map(|f| &f.blocks);
        blocks.any(|b| {
            let collider = &b.values()["collider"];
            let old = ["parts", "mass"].iter().any(|key| b.values().get(key).is_some());
            b.key == "place" && (old || MOVES.iter().any(|key| collider.get(key).is_some()))
        })
    }
    pub(in crate::project) fn add_as_object(
        &mut self,
        file: &str,
        kind: ThingKind,
        values: Map<String, Value>,
    ) -> Result<ThingId> {
        let mut with = in_new_words(kind, values);
        let main = self.objects(file).context("only a scene or a prefab has objects")?.file();
        let name = match with.remove("name").as_ref().and_then(Value::as_str) {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => self.free_object(&main, &stem(&with)),
        };
        let mut args = Args::from(json!({ "scene": main, "name": name }));
        args.0.extend(with.remove("prefab").map(|prefab| ("prefab".into(), prefab)));
        args.0.insert("with".into(), with.into());
        let answer = self.act("object.add", &args)?;
        let path = answer.more.get("path").and_then(Value::as_str).context("the new object has no name")?;
        let all = self.objects(&main).context("the scene is gone")?;
        let id = all.at(path).and_then(|i| all.own(i)).context("the new object cannot be found")?;
        if file != main {
            self.move_to(&[id], file, None)?;
        }
        Ok(id)
    }
    fn free_object(&self, file: &str, stem: &str) -> String {
        let all = self.objects(file);
        let taken = |name: &String| all.as_ref().is_some_and(|all| all.at(name).is_some());
        let mut names = std::iter::once(stem.to_string()).chain((2..).map(|n| format!("{stem}_{n}")));
        names.find(|name| !taken(name)).unwrap_or_else(|| stem.into())
    }
}

fn stem(with: &Map<String, Value>) -> String {
    let word = |key: &&str| {
        let value = with.get(*key)?;
        let name = value.as_str().or_else(|| value.get("name")?.as_str())?;
        name.rsplit('/').next().map(String::from)
    };
    let part = || ["light", "fire", "sound"].into_iter().find(|key| with.contains_key(*key)).map(String::from);
    WORDS.iter().find_map(word).or_else(part).unwrap_or_else(|| "object".into())
}

fn in_new_words(kind: ThingKind, mut old: Map<String, Value>) -> Map<String, Value> {
    if kind == ThingKind::Object {
        return old;
    }
    let mut new = Map::new();
    if kind == ThingKind::Light {
        let pos = old.remove("pos").unwrap_or_else(|| json!([0, 1, 0]));
        new.extend(old.remove("name").map(|name| ("name".into(), name)));
        new.insert("pos".into(), pos);
        new.insert("light".into(), old.into());
    } else {
        let mut body = Map::new();
        let mass = old.remove("mass").filter(|mass| mass.as_f64().is_some_and(|mass| mass > 0.0));
        if let Some(collider) = old.get_mut("collider").and_then(Value::as_object_mut) {
            body.extend(MOVES.iter().filter_map(|key| Some((key.to_string(), collider.remove(*key)?))));
        }
        if let Some(Value::Object(parts)) = old.remove("parts") {
            new.extend(parts);
        }
        new.extend(old.remove("body").map(|flat| ("body2d".into(), flat)));
        if let Some(mass) = mass {
            body.insert("mass".into(), mass);
            new.insert("body".into(), body.into());
        }
        new.extend(old);
    }
    for value in new.values_mut().filter(|value| value.as_object().is_some_and(Map::is_empty)) {
        *value = true.into();
    }
    new
}
