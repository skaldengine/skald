use super::{Finding, KINDS};
use anyhow::{Result, ensure};
use skald_core::{scene::AcceptDesc, world::World};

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
fn fits(a: &AcceptDesc, f: &Finding, w: &World) -> bool {
    let model = w.get(f.thing).map_or("", |e| e.model.as_str());
    let name = |n: &str| a.thing == n || a.thing.strip_suffix('*').is_some_and(|s| !n.is_empty() && n.starts_with(s));
    a.kind == f.kind && if a.thing.is_empty() { f.thing == 0 } else { name(&f.id) || name(model) }
}
