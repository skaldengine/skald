use skald_core::world::{Entity, World};

pub fn label(e: &Entity) -> String {
    if named(e) {
        return e.name.clone();
    }
    format!("{}#{}", if e.name.is_empty() { look(e) } else { &e.name }, e.id)
}
pub fn look(e: &Entity) -> &str {
    if !e.model.is_empty() { &e.model } else { e.sprite.as_ref().map_or("", |s| &s.desc.image) }
}
pub fn named(e: &Entity) -> bool {
    let part = e.origin.as_ref().is_some_and(|o| o.within.is_some());
    !e.name.is_empty() && (!part || e.name.contains('/'))
}
pub fn find<'a>(w: &'a World, text: &str) -> Option<&'a Entity> {
    if let Some((model, id)) = text.rsplit_once('#')
        && let Ok(id) = id.parse()
    {
        return w.get(id).filter(|e| model.is_empty() || look(e) == model || e.name == model);
    }
    w.find(text).and_then(|i| w.get(i)).or_else(|| w.entities.iter().find(|e| look(e) == text))
}
