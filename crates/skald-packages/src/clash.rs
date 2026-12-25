//! Dasselbe Ding in zwei Paketen: Niemand könnte sagen, welches gilt.
use super::{Package, Packages, files};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use toml::{Table, Value};

/// Ordner und wie das heißt, was darin liegt
const KINDS: [(&str, &str); 12] = [
    ("models", "model"),
    ("textures", "texture"),
    ("sounds", "sound"),
    ("parts", "part"),
    ("characters", "character"),
    ("anims", "animation file"),
    ("materials", "materials file"),
    ("moods", "mood"),
    ("lights", "light"),
    ("effects", "effect"),
    ("net", "rule file"),
    ("screens", "screen"),
];
impl Packages {
    /// Was doppelt ist, als Meldungen. Was das Spiel selbst hat, zählt nicht: Das gilt dann
    pub fn clashes(&self) -> Vec<String> {
        let mut out = vec![];
        for (dir, what) in KINDS {
            let mut seen: BTreeMap<String, &str> = BTreeMap::new();
            for p in self.list.iter() {
                for f in files::list(p.dir.join(dir)) {
                    let n = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let own = files::exists(self.game.join(dir).join(&n));
                    let Some(o) = seen.insert(n.clone(), &p.info.name).filter(|_| !own) else { continue };
                    let short = n.split('.').next().unwrap_or(&n);
                    out.push(format!(
                        "the packages '{o}' and '{}' both bring the {what} '{short}'. Rename one, or put the one that \
                         counts into {dir}/ of the game",
                        p.info.name
                    ));
                }
            }
        }
        out.extend(self.both("folder", "folders.toml", folders));
        out.extend(self.both("action", "input.toml", |dir| named(&dir.join("input.toml"), "action", "name")));
        out.extend(self.both("option", "settings.toml", |dir| named(&dir.join("settings.toml"), "option", "key")));
        let languages = self.list.iter().flat_map(|p| files::list(p.dir.join("texts")));
        let languages: BTreeSet<String> = languages
            .filter_map(|f| Some(f.file_name()?.to_str()?.to_string()))
            .filter(|f| f.ends_with(".toml"))
            .collect();
        for file in languages.iter().map(|f| format!("texts/{f}")) {
            out.extend(self.both("text", &file, |dir| words(&table(&dir.join(&file)))));
        }
        out
    }
    fn both(&self, what: &str, file: &str, names: impl Fn(&Path) -> Vec<String>) -> Vec<String> {
        let own = names(&self.game);
        let mut first: BTreeMap<String, &Package> = BTreeMap::new();
        let mut out = vec![];
        for p in self.list.iter() {
            for name in names(&p.dir).into_iter().filter(|n| !own.contains(n)) {
                match first.get(&name) {
                    Some(o) if o.info.name != p.info.name => out.push(format!(
                        "the packages '{}' and '{}' both bring the {what} '{name}' in {file}. Write the one that counts \
                         into {file} of the game",
                        o.info.name, p.info.name
                    )),
                    Some(_) => {}
                    None => {
                        first.insert(name, p);
                    }
                }
            }
        }
        out
    }
}
pub(super) fn table(file: &Path) -> Table {
    files::read_to_string(file).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
}
fn folders(dir: &Path) -> Vec<String> {
    table(&dir.join(super::folders::FILE)).into_iter().map(|(name, _)| name).collect()
}
pub(super) fn named(file: &Path, list: &str, key: &str) -> Vec<String> {
    let all = table(file).remove(list);
    let all = all.as_ref().and_then(Value::as_array).into_iter().flatten();
    all.filter_map(|t| Some(t.get(key)?.as_str()?.to_string())).collect()
}
fn words(all: &Table) -> Vec<String> {
    let one = |(k, v): (&String, &Value)| match v {
        Value::Table(t) => words(t).into_iter().map(|w| format!("{k}.{w}")).collect(),
        _ => vec![k.clone()],
    };
    all.iter().flat_map(one).collect()
}
