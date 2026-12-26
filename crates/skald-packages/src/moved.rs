use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

type Names = BTreeMap<String, Vec<String>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Moved {
    module: BTreeMap<String, String>,
    page: BTreeMap<String, String>,
    effect: Names,
    part: Names,
    word: Names,
}
static MOVED: LazyLock<Moved> = LazyLock::new(|| toml::from_str(include_str!("moved.toml")).expect("moved.toml"));

fn add(package: &str) -> String {
    format!("in the folder of the game run: skald package add {package}")
}
pub fn modules() -> impl Iterator<Item = (&'static str, &'static str)> {
    MOVED.module.iter().map(|(old, new)| (old.as_str(), new.as_str()))
}
pub fn wanted(message: &str) -> Option<&str> {
    let (_, rest) = message.split_once("skald package add ")?;
    let known = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    let end = rest.find(|c| !known(c)).unwrap_or(rest.len());
    let whole = rest[end..].chars().next().is_none_or(|c| c.is_whitespace() || ".,)'\"".contains(c));
    Some(&rest[..end]).filter(|name| whole && crate::valid_name(name))
}
pub fn of_module(name: &str) -> Option<&'static str> {
    MOVED.module.get(name)?.trim_start_matches('@').split('/').next()
}
pub fn of_effect(name: &str) -> Option<&'static str> {
    MOVED.effect.iter().find(|(_, all)| all.iter().any(|n| n == name)).map(|(package, _)| package.as_str())
}
pub fn module(name: &str) -> Option<String> {
    let (new, package) = (MOVED.module.get(name)?, of_module(name)?);
    Some(format!("'{name}' is a package now. Write require(\"{new}\"), and {}", add(package)))
}
pub fn native(what: &str, part: &str) -> String {
    format!("{what} needs the package '{part}', {}", add(part))
}
pub fn page(topic: &str) -> Option<String> {
    let package = MOVED.page.get(topic)?;
    Some(format!(
        "This page belongs to the package '{package}' now: \
         https://github.com/skaldengine/packages/tree/main/packages/{package}\nTo use it, {}\n",
        add(package)
    ))
}
pub fn effect(name: &str) -> Option<String> {
    let package = of_effect(name)?;
    Some(format!("The effect '{name}' is in the package '{package}' now, {}", add(package)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_left_the_engine_names_its_package() {
        assert!(module("skald/platformer").unwrap().contains("require(\"@platformer\")"));
        assert!(module("skald/platformer/leap").unwrap().ends_with("skald package add platformer"));
        assert!(effect("slash_sword").unwrap().ends_with("skald package add effects"));
        assert!(page("platformer").unwrap().contains("packages/platformer"));
        assert!(module("skald/race/online").unwrap().contains("require(\"@racing/online\")"));
        assert!(module("skald/drive").unwrap().contains("require(\"@cars\")"));
        assert!(module("skald/topdown").is_none() && effect("explosion").is_none() && page("ai").is_none());
    }
    #[test]
    fn a_message_says_which_package_helps() {
        let told = [module("skald/platformer/leap"), effect("slash_sword"), page("platformer")].map(Option::unwrap);
        assert_eq!(told.each_ref().map(|t| wanted(t)), [Some("platformer"), Some("effects"), Some("platformer")]);
        assert_eq!(wanted("If it is there, run: skald package add fog. A script of"), Some("fog"));
        assert_eq!(wanted(&native("cars/gt.toml", "cars")), Some("cars"));
        for other in ["add https://github.com/mira/fog", "add ../fog", "remove fog"] {
            assert_eq!(wanted(&format!("skald package {other}")), None);
        }
    }
    #[test]
    fn every_new_name_is_a_file_of_a_package() {
        for (old, new) in modules() {
            assert!(old.starts_with("skald/") && new.starts_with('@'), "{old} = {new}");
            assert!(crate::valid_name(new[1..].split('/').next().unwrap()), "{new}");
        }
    }
}
