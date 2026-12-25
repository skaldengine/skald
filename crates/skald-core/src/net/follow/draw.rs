use super::{super::cells::Seen, plain};
use crate::{scene::flat2d::SpriteDesc, world::World};

pub(super) fn draw(w: &mut World, ent: u32, s: &Seen, now: f64, own: bool) {
    let Some(old) = w.get(ent).and_then(|e| e.sprite.as_ref()) else { return };
    if let Some(image) = s.image().filter(|i| *i != old.desc.image && plain(i)) {
        let new = SpriteDesc { image, clip: String::new(), ..old.desc.clone() };
        if let Err(e) = w.set_sprite(ent, &new) {
            log::warn!("net: {e:#}");
            if let Some(p) = w.get_mut(ent).and_then(|e| e.sprite.as_mut()) {
                p.desc.image = new.image;
            }
        }
    }
    if let Some(p) = w.get_mut(ent).and_then(|e| e.sprite.as_deref_mut()) {
        s.paint(p, now, own);
    }
}
