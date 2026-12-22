//! In welches Paket eine Datei kommt.
use super::items::{mesh, set, sky, source};
use anyhow::Result;
use skald_core::{
    assets::{Assets, Split},
    files::Item,
    scene::SceneDesc,
};
use std::collections::BTreeMap;

pub const BASE: &str = "base";
/// Welche Szene diese Datei braucht, `None` = mehrere
type Users = BTreeMap<String, Option<String>>;

/// Name des Pakets → sein Inhalt. `base` steht immer vorn.
pub fn split(a: &Assets, way: Split, items: Vec<Item>) -> Result<Vec<(String, Vec<Item>)>> {
    let users = if way == Split::Scenes { users(a)? } else { Users::new() };
    let mut v: Vec<(String, Vec<Item>)> = vec![(BASE.into(), vec![])];
    for i in items {
        let name = match way {
            Split::Kinds => kind(&i.path).into(),
            _ => match users.get(&i.path) {
                Some(Some(s)) if *s != a.info.start => format!("scene-{s}"),
                _ => BASE.into(),
            },
        };
        match v.iter_mut().find(|x| x.0 == name) {
            Some(x) => x.1.push(i),
            None => v.push((name, vec![i])),
        }
    }
    v[1..].sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v)
}
fn kind(path: &str) -> &'static str {
    // Schrift und Rauschen gehören zu jedem Start
    if path.starts_with("cache/cooked/sounds/") {
        "sounds"
    } else if path.ends_with(".skm") {
        "models"
    } else if path.ends_with(".skt") && !["font.skt", "blue.skt"].iter().any(|f| path.ends_with(&format!("/{f}"))) {
        "textures"
    } else {
        BASE
    }
}
fn users(a: &Assets) -> Result<Users> {
    let mut u = Users::new();
    for s in a.list("scenes", "toml") {
        let (d, need) = (SceneDesc::load(a, &s)?, a.needs_of(&s)?);
        let art = need.models.iter().map(|m| mesh(m)).chain(need.sets.iter().flat_map(|s| set(s)));
        for f in art.chain([sky(&d.env.sky_image)]).chain(d.height.as_deref().map(source)) {
            u.entry(f).and_modify(|x| *x = None).or_insert_with(|| Some(s.clone()));
        }
    }
    // Ohne eigene Höhenkarte gilt die des Spiels
    u.remove(&source(&a.info.height));
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinds() {
        let have = ["games/x/game.toml", "cache/cooked/a.0.skt", "cache/cooked/font.skt", "cache/cooked/b.skm"];
        assert_eq!(have.map(kind), [BASE, "textures", BASE, "models"]);
        assert_eq!(kind("cache/cooked/sounds/wind.wav"), "sounds");
    }
}
