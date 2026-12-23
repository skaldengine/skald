//! Um wen es geht: die Hauptfigur der Szene.
use super::name::find;
use anyhow::{Context, Result};
use skald_core::world::{Entity, World};

/// Die genannte Figur, sonst die, an der die Kamera des Spiels hängt
pub fn hero<'a>(w: &'a World, named: Option<&str>) -> Result<Option<&'a Entity>> {
    if let Some(n) = named {
        return find(w, n).map(Some).with_context(|| format!("hero: '{n}' does not exist"));
    }
    if let Some(f) = &w.flat {
        let follow = f.desc.canvas.follow.as_ref().map(|f| f.who.as_str());
        let some = follow.into_iter().chain(["held", "hero", "player"]);
        return Ok(f
            .eye
            .who
            .iter()
            .find_map(|i| w.get(*i))
            .or_else(|| some.filter_map(|n| w.find(n)).find_map(|i| w.get(i))));
    }
    let people = || w.entities.iter().filter(|e| e.char.is_some() && e.visible);
    let known = ["held", "hero", "player"].iter().find_map(|n| people().find(|e| e.name == *n));
    let near = || {
        let d = |e: &Entity| e.pos.distance(w.cam.target);
        people().filter(|e| d(e) < 6.0).min_by(|a, b| d(a).total_cmp(&d(b)))
    };
    Ok(known.or_else(near))
}
