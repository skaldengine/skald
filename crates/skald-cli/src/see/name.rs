use skald_core::world::{Entity, World};

pub fn label(w: &World, e: &Entity) -> String {
    if named(e) {
        return w.path_of(e.id);
    }
    short(e)
}
pub fn short(e: &Entity) -> String {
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
    let named = w.find(text).and_then(|i| w.get(i)).or_else(|| by_path(w, text));
    named.or_else(|| w.entities.iter().find(|e| look(e) == text))
}
fn by_path<'a>(w: &'a World, text: &str) -> Option<&'a Entity> {
    let last = text.rsplit('/').next().unwrap_or(text);
    let below = |path: &str| path.strip_suffix(text).is_some_and(|rest| rest.is_empty() || rest.ends_with('/'));
    let near = || w.entities.iter().filter(|e| !e.name.is_empty() && e.name.ends_with(last));
    near().find(|e| w.path_of(e.id) == text).or_else(|| near().find(|e| below(&w.path_of(e.id))))
}
