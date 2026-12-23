//! Bilder in 2D beim Mitspieler: dasselbe Bild in derselben Bewegung wie beim Server, und an Figuren aus Teilen dieselben
//! gedrehten Knochen, Ziele und Teile.
use super::{super::cells::Seen, plain};
use crate::{scene::flat2d::SpriteDesc, world::World};

/// `now`: gezeigter Augenblick in Sekunden. `own`: die eigene Figur, die ihm voraus ist
pub(super) fn draw(w: &mut World, ent: u32, s: &Seen, now: f64, own: bool) {
    let Some(old) = w.get(ent).and_then(|e| e.sprite.as_ref()) else { return };
    // Der Server darf nur nennen, was es hier im Spiel gibt
    if let Some(image) = s.image().filter(|i| *i != old.desc.image && plain(i)) {
        let new = SpriteDesc { image, clip: String::new(), ..old.desc.clone() };
        if let Err(e) = w.set_sprite(ent, &new) {
            log::warn!("net: {e:#}");
            // Nicht in jedem Bild noch einmal versuchen
            if let Some(p) = w.get_mut(ent).and_then(|e| e.sprite.as_mut()) {
                p.desc.image = new.image;
            }
        }
    }
    if let Some(p) = w.get_mut(ent).and_then(|e| e.sprite.as_deref_mut()) {
        s.paint(p, now, own);
    }
}
