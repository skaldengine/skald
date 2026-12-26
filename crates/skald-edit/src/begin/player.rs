use super::Made;
use crate::{Project, ThingId, Value, json};
use anyhow::{Context, Result, ensure};
use skald_core::{input::Actions, settings::Settings};

const KEYS: &str = "input.toml";
const OPTIONS: &str = "settings.toml";

pub fn label(name: &str) -> Value {
    let mut c = name.replace('_', " ").chars().collect::<Vec<_>>();
    if let Some(f) = c.first_mut() {
        *f = f.to_ascii_uppercase();
    }
    json!(c.into_iter().collect::<String>())
}
fn entry(p: &Project, file: &str, list: &str, key: &str, name: &str) -> Option<ThingId> {
    let own = p.list(file).into_iter().filter(|i| i.key == list);
    own.map(|i| i.id).find(|i| p.values(*i).is_some_and(|v| v[key] == name))
}
pub fn action(p: &mut Project, name: &str) -> Result<Made> {
    let name = name.to_lowercase().replace([' ', '-'], "_");
    let ok = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    ensure!(ok, "An action is called like open_glider");
    p.transact(&format!("New action {name}"), |p| {
        p.open_or_create(KEYS)?;
        let known = Actions::builtin().get(&name).is_some() || entry(p, KEYS, "action", "name", &name).is_some();
        ensure!(!known, "This action exists already");
        let v = json!({ "name": name, "label": label(&name), "group": "world", "keys": [] });
        p.add_table(KEYS, "action", true, v)
    })?;
    Ok(Made { file: KEYS.into(), name })
}
pub fn option(p: &mut Project, name: &str) -> Result<Made> {
    let name = name.to_lowercase().replace([' ', '-'], "_");
    let part = |c: &str| !c.is_empty() && c.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let (page, own) = name
        .split_once('.')
        .filter(|(a, b)| part(a) && part(b))
        .context("An option is called like game.difficulty: a page, a dot, a name")?;
    let is_known = Settings::builtin().catalog.groups.iter().any(|g| g.name == page);
    p.transact(&format!("New option {name}"), |p| {
        p.open_or_create(OPTIONS)?;
        ensure!(entry(p, OPTIONS, "option", "key", &name).is_none(), "This option exists already");
        if !is_known && entry(p, OPTIONS, "group", "name", page).is_none() {
            p.add_table(OPTIONS, "group", true, json!({ "name": page, "label": label(page) }))?;
        }
        p.add_table(OPTIONS, "option", true, json!({ "key": name, "label": label(own), "default": true }))
    })?;
    Ok(Made { file: OPTIONS.into(), name })
}
