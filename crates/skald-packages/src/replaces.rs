use super::{
    Packages,
    clash::{named, table},
    files, moved,
};
use anyhow::{Result, bail};
use std::{collections::BTreeMap, path::Path};
use toml::{Table, Value};

const KINDS: [(&str, &str); 7] = [
    ("net", "rule file"),
    ("effects", "effect"),
    ("parts", "part"),
    ("actions", "action"),
    ("groups", "group"),
    ("options", "option"),
    ("words", "word"),
];

impl Packages {
    pub fn owner(&self, path: &Path) -> Option<&str> {
        self.list.iter().find(|p| path.starts_with(&p.dir)).map(|p| p.info.name.as_str())
    }
    pub fn may_replace(&self, kind: &str, name: &str, package: &str) -> Result<()> {
        if moved::belongs(kind, name, package) {
            return Ok(());
        }
        let key = format!("{kind}/{name}");
        let game = table(&self.game.join("game.toml"));
        let by = game.get("replaces").and_then(|all| all.get(&key)).and_then(Value::as_str);
        if by == Some(package) {
            return Ok(());
        }
        let what = KINDS.iter().find(|k| k.0 == kind).map_or(kind, |k| k.1);
        bail!(
            "the package '{package}' and the engine both have the {what} '{name}'. Rename it in the package, or write \
             \"{key}\" = \"{package}\" under [replaces] in game.toml if that of the package counts"
        )
    }
    pub fn misplaced(&self, replaces: &BTreeMap<String, String>) -> Vec<String> {
        replaces.iter().filter_map(|(key, by)| self.wrong(key, by)).collect()
    }
    fn wrong(&self, key: &str, by: &str) -> Option<String> {
        let at = format!("game.toml, [replaces] \"{key}\"");
        let Some((kind, name)) = key.split_once('/').filter(|(kind, _)| KINDS.iter().any(|k| k.0 == *kind)) else {
            let all = KINDS.map(|k| format!("{}/", k.0)).join(", ");
            return Some(format!("{at}: put one of these before the name: {all}"));
        };
        let Some(p) = self.list.iter().find(|p| p.info.name == by) else {
            return Some(format!("{at}: the game has no package '{by}'. Add it to [packages], or take the line out"));
        };
        let why = format!("{at}: the package '{by}' brings nothing with this name. Correct it, or take the line out");
        (!brings(&p.dir, kind, name)).then_some(why)
    }
}
fn brings(dir: &Path, kind: &str, name: &str) -> bool {
    let file = |rel: String| files::within(dir, &rel).is_ok_and(files::exists);
    let has = |all: Vec<String>| all.iter().any(|n| n == name);
    let (input, settings) = (dir.join("input.toml"), dir.join("settings.toml"));
    match kind {
        "net" | "effects" => file(format!("{kind}/{name}.toml")),
        "parts" => file(format!("parts/{name}.luau")),
        "actions" => has(named(&input, "action", "name")),
        "groups" => has(named(&input, "group", "name")) || has(named(&settings, "group", "name")),
        "options" => has(named(&settings, "option", "key")) || has(changed(&table(&settings))),
        _ => file("scripts/words.luau".into()),
    }
}
fn changed(settings: &Table) -> Vec<String> {
    let of = |key: &str| settings.get(key).and_then(Value::as_table).cloned().unwrap_or_default();
    let presets = of("presets").into_iter().filter_map(|(_, all)| Some(all.as_table()?.clone())).flatten();
    let hidden = settings.get("hide").and_then(Value::as_array).cloned().unwrap_or_default();
    let hidden = hidden.into_iter().filter_map(|v| Some(v.as_str()?.to_string()));
    of("defaults").into_iter().chain(presets).map(|(key, _)| key).chain(hidden).collect()
}

#[cfg(test)]
mod tests;
