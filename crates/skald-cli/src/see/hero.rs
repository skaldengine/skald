use super::name::find;
use anyhow::{Context, Result};
use skald_core::world::{Entity, World};
use std::sync::Once;

const NAMES: [&str; 2] = ["hero", "player"];
const OLD: &str = "held";

pub fn by_name<T>(more: &[&str], find: impl Fn(&str) -> Option<T>) -> Option<T> {
    static TOLD: Once = Once::new();
    let known = NAMES.iter().chain(more).find_map(|n| find(n));
    known.or_else(|| {
        let old = find(OLD)?;
        TOLD.call_once(|| log::warn!("The main figure is called '{OLD}' here. Call it 'hero' or run skald upgrade"));
        Some(old)
    })
}
pub fn hero<'a>(w: &'a World, named: Option<&str>) -> Result<Option<&'a Entity>> {
    if let Some(n) = named {
        return find(w, n).map(Some).with_context(|| format!("hero: '{n}' does not exist"));
    }
    if let Some(f) = &w.flat {
        let follow = f.desc.canvas.follow.as_ref().map(|f| f.who.as_str());
        let named = |n: &str| w.find(n).and_then(|i| w.get(i));
        let seen = f.eye.who.iter().find_map(|i| w.get(*i));
        return Ok(seen.or_else(|| follow.and_then(named)).or_else(|| by_name(&[], named)));
    }
    let people = || w.entities.iter().filter(|e| e.char.is_some() && e.visible);
    let known = by_name(&[], |n| people().find(|e| e.name == n));
    let near = || {
        let d = |e: &Entity| e.pos.distance(w.cam.target);
        people().filter(|e| d(e) < 6.0).min_by(|a, b| d(a).total_cmp(&d(b)))
    };
    Ok(known.or_else(near))
}
