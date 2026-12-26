use egui::{Context, Rect, Shape, epaint::ClippedShape};

const SLACK: f32 = 2.5;

#[derive(Default)]
pub struct Texts {
    all: Vec<(String, Rect)>,
    cut: Vec<(String, Rect)>,
}

impl Texts {
    pub fn collect(shapes: &[ClippedShape]) -> Self {
        let mut all = Self::default();
        for s in shapes {
            all.add(&s.shape, s.clip_rect);
        }
        all
    }
    pub fn find(&self, t: &str) -> Option<Rect> {
        let trim = |s: &str| s.trim_matches(|c: char| !c.is_ascii_graphic()).to_string();
        let hit = |f: &dyn Fn(&str) -> bool| self.all.iter().rev().find(|x| f(&x.0)).map(|x| x.1);
        hit(&|s| trim(s) == t).or_else(|| hit(&|s| s.contains(t)))
    }
    pub fn all(&self, t: &str) -> Vec<Rect> {
        self.all.iter().filter(|x| x.0.contains(t)).map(|x| x.1).collect()
    }
    pub fn cut_off(&self, ctx: &Context) -> Vec<(String, Rect)> {
        let mut out = self.cut.clone();
        ctx.viewport(|v| {
            for w in v.prev_pass.widgets.layers().flat_map(|l| l.1) {
                let acts = w.sense.senses_click() || w.sense.senses_drag();
                if acts && narrower(w.rect, w.interact_rect) {
                    out.push(("something to click".into(), w.rect));
                }
            }
        });
        out
    }
    fn add(&mut self, s: &Shape, clip: Rect) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| self.add(s, clip)),
            Shape::Text(t) => {
                let whole = t.galley.rect.translate(t.pos.to_vec2());
                let r = whole.intersect(clip);
                let text = t.galley.text();
                if text.is_empty() {
                    return;
                }
                if r.is_positive() {
                    self.all.push((text.into(), r));
                }
                if narrower(whole, r) {
                    self.cut.push((text.into(), whole));
                }
            }
            _ => {}
        }
    }
}
fn narrower(whole: Rect, seen: Rect) -> bool {
    seen.height() > 1.0 && seen.width() < whole.width() - SLACK
}
