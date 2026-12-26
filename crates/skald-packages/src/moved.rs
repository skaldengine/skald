use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

type Names = BTreeMap<String, Vec<String>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Moved {
    module: BTreeMap<String, String>,
    effect: Names,
    part: Names,
    word: Names,
}
static MOVED: LazyLock<Moved> = LazyLock::new(|| toml::from_str(include_str!("moved.toml")).expect("moved.toml"));

pub fn modules() -> impl Iterator<Item = (&'static str, &'static str)> {
    MOVED.module.iter().map(|(old, new)| (old.as_str(), new.as_str()))
}
pub(super) fn belongs(kind: &str, name: &str, package: &str) -> bool {
    let all = match kind {
        "effects" => &MOVED.effect,
        "parts" => &MOVED.part,
        "words" => &MOVED.word,
        _ => return false,
    };
    all.get(package).is_some_and(|names| names.iter().any(|n| n == name))
}
