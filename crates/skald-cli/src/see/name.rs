//! Wie ein Ding heißt, damit man es in jedem Befehl wiederfindet: sein Name, sonst `modell#kennung`.
use skald_core::world::{Entity, World};

pub fn label(e: &Entity) -> String {
    if named(e) {
        return e.name.clone();
    }
    format!("{}#{}", if e.name.is_empty() { &e.model } else { &e.name }, e.id)
}
/// Hat einen Namen, den es nur einmal gibt. In einem Prefab ohne Namen dürfen sich die Namen der Teile wiederholen
pub fn named(e: &Entity) -> bool {
    let part = e.origin.as_ref().is_some_and(|o| o.within.is_some());
    !e.name.is_empty() && (!part || e.name.contains('/'))
}
/// `name`, `modell`, `modell#kennung` oder `#kennung`
pub fn find<'a>(w: &'a World, text: &str) -> Option<&'a Entity> {
    if let Some((model, id)) = text.rsplit_once('#')
        && let Ok(id) = id.parse()
    {
        return w.get(id).filter(|e| model.is_empty() || e.model == model || e.name == model);
    }
    w.find(text).and_then(|i| w.get(i)).or_else(|| w.entities.iter().find(|e| e.model == text))
}
