//! Ausnahmen: Was in der Szene mit einem Grund steht, meldet `inspect` nicht mehr.
use super::{Finding, KINDS};
use anyhow::{Result, ensure};
use skald_core::{scene::AcceptDesc, world::World};

/// Trennt Befunde von denen, die jemand hingenommen hat
pub fn split(w: &World, all: Vec<Finding>) -> Result<(Vec<Finding>, Vec<Finding>)> {
    for a in &w.scene.accept {
        ensure!(
            KINDS.iter().any(|k| k.0 == a.kind),
            "[[accept]] kind = \"{}\" is unknown. Available: {}",
            a.kind,
            KINDS.map(|k| k.0).join(", ")
        );
    }
    Ok(all.into_iter().partition(|f| !w.scene.accept.iter().any(|a| fits(a, f, w))))
}
/// Ohne `thing` gilt die Ausnahme für das Bild als Ganzes, sonst für den Namen oder das Modell
fn fits(a: &AcceptDesc, f: &Finding, w: &World) -> bool {
    let (own, model) = w.get(f.thing).map_or(("", ""), |e| (e.name.as_str(), e.model.as_str()));
    let name = |n: &str| a.thing == n || a.thing.strip_suffix('*').is_some_and(|s| !n.is_empty() && n.starts_with(s));
    a.kind == f.kind
        && if a.thing.is_empty() { f.thing == 0 } else { [f.id.as_str(), own, model].into_iter().any(name) }
}
