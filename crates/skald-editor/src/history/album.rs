//! Kleine Bilder zu den Schritten im Verlauf. Der Rahmen um den Editor fragt [`Album::wants`] und liefert sie.
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::{collections::BTreeMap, sync::Arc};

/// So viele Schritte behalten ihr Bild
const KEEP: usize = 240;

#[derive(Default)]
pub struct Album {
    have: BTreeMap<u64, (Arc<ColorImage>, Option<TextureHandle>)>,
}
impl Album {
    /// Fehlt zu diesem Stand noch ein Bild?
    pub fn wants(&self, step: u64) -> bool {
        !self.have.contains_key(&step)
    }
    pub fn put(&mut self, step: u64, i: ColorImage) {
        self.have.insert(step, (Arc::new(i), None));
        while self.have.len() > KEEP {
            self.have.pop_first();
        }
    }
    pub fn get(&mut self, ctx: &Context, step: u64) -> Option<TextureHandle> {
        let (i, t) = self.have.get_mut(&step)?;
        Some(t.get_or_insert_with(|| ctx.load_texture("step", i.clone(), TextureOptions::LINEAR)).clone())
    }
    /// Andere Szene, andere Bilder
    pub fn clear(&mut self) {
        self.have.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_oldest_go_first() {
        let mut a = Album::default();
        for k in 0..KEEP as u64 + 3 {
            assert!(a.wants(k));
            a.put(k, ColorImage::default());
        }
        assert!(a.wants(2) && !a.wants(3));
    }
}
