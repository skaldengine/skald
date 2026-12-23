//! Welcher Text wo zu sehen ist: damit Tests und Agenten auf Beschriftungen statt auf Koordinaten klicken.
use egui::{Rect, Shape, epaint::ClippedShape};

#[derive(Default)]
pub struct Texts(Vec<(String, Rect)>);

impl Texts {
    pub fn collect(shapes: &[ClippedShape]) -> Self {
        let mut all = vec![];
        for s in shapes {
            add(&mut all, &s.shape, s.clip_rect);
        }
        Self(all)
    }
    /// Genau dieser Text, sonst einer, der ihn enthält. Was weiter vorn liegt, gewinnt
    pub fn find(&self, t: &str) -> Option<Rect> {
        let trim = |s: &str| s.trim_matches(|c: char| !c.is_ascii_graphic()).to_string();
        let hit = |f: &dyn Fn(&str) -> bool| self.0.iter().rev().find(|x| f(&x.0)).map(|x| x.1);
        hit(&|s| trim(s) == t).or_else(|| hit(&|s| s.contains(t)))
    }
    /// Alle Stellen, an denen er steht
    pub fn all(&self, t: &str) -> Vec<Rect> {
        self.0.iter().filter(|x| x.0.contains(t)).map(|x| x.1).collect()
    }
}
fn add(all: &mut Vec<(String, Rect)>, s: &Shape, clip: Rect) {
    match s {
        Shape::Vec(v) => v.iter().for_each(|s| add(all, s, clip)),
        Shape::Text(t) => {
            let r = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
            if r.is_positive() && !t.galley.text().is_empty() {
                all.push((t.galley.text().into(), r));
            }
        }
        _ => {}
    }
}
