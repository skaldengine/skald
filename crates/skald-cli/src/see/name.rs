//! Wie ein Ding heißt, damit man es in jedem Befehl wiederfindet: sein Name, sonst `modell#kennung`.
use skald_core::world::{Entity, World};

pub fn label(e: &Entity) -> String {
    if e.name.is_empty() { format!("{}#{}", e.model, e.id) } else { e.name.clone() }
}
/// `name`, `modell`, `modell#kennung` oder `#kennung`
pub fn find<'a>(w: &'a World, text: &str) -> Option<&'a Entity> {
    if let Some((model, id)) = text.rsplit_once('#')
        && let Ok(id) = id.parse()
    {
        return w.get(id).filter(|e| model.is_empty() || e.model == model);
    }
    w.find(text).and_then(|i| w.get(i)).or_else(|| w.entities.iter().find(|e| e.model == text))
}
