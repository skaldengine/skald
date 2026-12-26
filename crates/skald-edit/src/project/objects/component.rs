use super::{
    Outline, Stage,
    spot::{Stand, like},
    values::order_of,
};
use crate::{Value, project::Project, schema::equal};
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::Map;
use skald_core::{
    scene::object::{Components, Owner},
    script::declared,
};

const FOLDER: &str = "scripts/components/";

impl Project {
    pub(super) fn opened(&mut self, stage: &Stage, what: &Value) -> Result<(Outline, Vec<usize>)> {
        let outline = self.outline(stage);
        let hits = outline.find_all(self, what)?;
        let Some(bare) = hits.iter().map(|i| &outline.all[*i]).find(|e| e.layers.is_empty()) else {
            return Ok((outline, hits));
        };
        self.outer(stage, bare)?;
        Ok((self.outline(stage), hits))
    }
    pub(crate) fn unset_objects(&mut self, stage: &Stage, what: &Value, key: &str) -> Result<Option<String>> {
        let way = self.way(key)?;
        let outline = self.outline(stage);
        let hits = outline.find_all(self, what)?;
        let of = outline.told(&hits);
        self.call(&format!("Reset {key} of {of}"));
        let mut some = false;
        for entry in hits.iter().map(|i| &outline.all[*i]) {
            if let Some(layer) = entry.layers.first().cloned() {
                some |= self.unset_way(entry, &layer, &way)?;
            }
        }
        Ok((!some).then(|| format!("{of} does not write {key} itself, so there is nothing to take away")))
    }
    pub(crate) fn add_component(
        &mut self,
        stage: &Stage,
        what: &Value,
        name: &str,
        with: &Map<String, Value>,
    ) -> Result<()> {
        let component = self.components.find(name).map_err(|text| anyhow!(text))?;
        let (word, inside) = (self.components.word(component), component.field(name).is_some());
        let fields = order_of(Some(component));
        let front = format!("{name}.");
        let short = |key: &str| key.strip_prefix(&front).filter(|_| !inside).unwrap_or(key).to_string();
        let mut with: Vec<(String, &Value)> = with.iter().map(|(key, value)| (short(key), value)).collect();
        let place = |key: &str| fields.iter().position(|f| Some(f.as_str()) == key.split('.').next());
        with.sort_by_key(|(key, _)| place(key).unwrap_or(fields.len()));
        let (outline, mut hits) = self.opened(stage, what)?;
        let of = outline.told(&hits);
        self.call(&format!("Add {word} to {of}"));
        hits.retain(|i| !self.full(&outline.all[*i]).components.contains_key(&word));
        ensure!(!hits.is_empty(), "{of} already has {word}. Change it with: skald object set WHAT {word}.KEY VALUE");
        for entry in hits.iter().map(|i| &outline.all[*i]) {
            if with.is_empty() {
                self.set_key(stage, entry, &word, Value::Bool(true), true)?;
                continue;
            }
            let layer = self.outer(stage, entry)?;
            self.switch(entry, &layer, std::slice::from_ref(&word), true)?;
            for (key, value) in &with {
                self.set_key(stage, entry, &format!("{word}.{key}"), (*value).clone(), true)?;
            }
        }
        Ok(())
    }
    pub(crate) fn remove_component(&mut self, stage: &Stage, what: &Value, name: &str) -> Result<()> {
        let word = self.components.find(name).map(|c| self.components.word(c)).map_err(|text| anyhow!(text))?;
        let (outline, mut hits) = self.opened(stage, what)?;
        let of = outline.told(&hits);
        self.call(&format!("Remove {word} from {of}"));
        hits.retain(|i| self.full(&outline.all[*i]).components.contains_key(&word));
        ensure!(!hits.is_empty(), "{of} has no {word}");
        for i in hits {
            self.set_key(stage, &outline.all[i], &word, Value::Bool(false), false)?;
        }
        Ok(())
    }
    pub(crate) fn keep_objects(&mut self, stage: &Stage, what: &Value, with: &Map<String, Value>) -> Result<()> {
        ensure!(!with.is_empty(), "there are no running values to keep. Start the game with: skald dev --headless");
        let (outline, hits) = self.opened(stage, what)?;
        self.call(&format!("Keep {}", outline.told(&hits)));
        for entry in hits.iter().map(|i| &outline.all[*i]) {
            let full = self.full(entry);
            let now = Stand::of(&full).values();
            for (key, value) in with {
                let value = match value.as_array().map(Vec::as_slice) {
                    Some([x, y, z]) if key == "scale" && x == y && y == z => x.clone(),
                    _ => value.clone(),
                };
                let old = now.iter().find(|n| n.0 == key).map(|n| &n.1);
                if old.is_some_and(|old| near(old, &value, key == "rot")) {
                    continue;
                }
                let value = if old.is_some() { like(full.own.get(key), value) } else { value };
                let has = self.set_key(stage, entry, key, value, false)?;
                ensure!(has, "'{}' has no component for {key}", entry.shown());
            }
        }
        Ok(())
    }
    pub(crate) fn new_component(&mut self, name: &str, like: Option<&str>) -> Result<String> {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        let fits = name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(plain);
        ensure!(fits, "'{name}' cannot be the name of a component, use a-z, 0-9 and _");
        let taken = self.components.iter().find(|c| c.name == name);
        ensure!(taken.is_none(), "there is already a component '{name}', give the new one another name");
        let file = format!("{FOLDER}{name}.luau");
        self.call(&format!("New component {name}"));
        let text = match like {
            Some(like) => {
                let old = self.components.find(like).map_err(|text| anyhow!(text))?;
                ensure!(old.from != Owner::Engine, "'{like}' is part of the engine, there is no script to copy");
                let text = self.now(&old.file).with_context(|| format!("{} cannot be read", old.file))?;
                named(&text.replace("\r\n", "\n"), &title(name))
            }
            None => template(name),
        };
        self.create(&file)?;
        self.set_text(&file, &text)?;
        let made = declared(name, Owner::Game, &file, &text).map_err(|text| anyhow!(text))?;
        self.components.add(made).map_err(|text| anyhow!(text))?;
        Ok(file)
    }
    pub(in crate::project) fn declare_again(&mut self, file: &str) {
        let Some(name) = file.strip_prefix(FOLDER).and_then(|f| f.strip_suffix(".luau")) else { return };
        let text = self.text(file).filter(|_| self.has(file));
        let made = text.and_then(|text| declared(name, Owner::Game, file, &text).ok());
        let mut all = Components::engine();
        let others = self.components.iter().filter(|c| c.from != Owner::Engine && c.file != file).cloned();
        others.chain(made).for_each(|c| drop(all.add(c)));
        self.components = all;
    }
}
fn near(old: &Value, new: &Value, turns: bool) -> bool {
    let close = |a: &Value, b: &Value| match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => {
            let far = a - b;
            let far = if turns { far - 360.0 * (far / 360.0).round() } else { far };
            far.abs() < 0.002
        }
        _ => equal(a, b),
    };
    match (old, new) {
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b)),
        _ => close(old, new),
    }
}
fn title(name: &str) -> String {
    let word = |w: &str| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>();
    name.split('_').map(word).collect()
}
fn template(name: &str) -> String {
    let kind = title(name);
    format!(
        "local {kind} = component({{}})\n\nfunction {kind}:start()\nend\n\nfunction {kind}:tick(dt)\nend\n\nreturn {kind}\n"
    )
}
fn named(text: &str, new: &str) -> String {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let made = text.lines().find_map(|l| {
        let (name, rest) = l.trim_start().strip_prefix("local ")?.split_once('=')?;
        rest.trim_start().starts_with("component").then(|| name.trim())
    });
    let Some(old) = made.filter(|o| !o.is_empty() && o.chars().all(is_word)) else { return text.into() };
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find(old) {
        let (front, back) = (&rest[..at], &rest[at + old.len()..]);
        let alone = !front.ends_with(is_word) && !back.starts_with(is_word);
        let alone = alone && !(front.is_empty() && out.ends_with(is_word));
        out.push_str(front);
        out.push_str(if alone { new } else { old });
        rest = back;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn a_copied_script_gets_its_own_name() {
        let text = "local Car = component({ Cars = 1 })\nfunction Car:tick()\n\tself.MyCar = CarCar\nend\nreturn Car\n";
        let new = "local RaceBus = component({ Cars = 1 })\nfunction RaceBus:tick()\n\tself.MyCar = CarCar\nend\nreturn RaceBus\n";
        assert_eq!(named(text, &title("race_bus")), new);
        assert_eq!(named("return component({})", "Bus"), "return component({})");
    }
    #[test]
    fn noise_of_the_running_game_is_no_change() {
        assert!(near(&json!([1, 2, 3]), &json!([1.001, 2, 2.999]), false));
        assert!(near(&json!([-90, 0, 0]), &json!([270.0, 0.0, 360.0]), true));
        assert!(!near(&json!([1, 2, 3]), &json!([1.01, 2, 3]), false));
        assert!(!near(&json!([270, 0, 0]), &json!([-90, 0, 0]), false));
    }
}
