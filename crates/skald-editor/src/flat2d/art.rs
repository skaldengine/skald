//! Bögen und Sätze Kacheln als Bilder für die Oberfläche, jedes nur einmal auf der Grafikkarte. Das Spiel hat seine
//! eigenen, mit Normalen und Leuchten. Hier reicht die Farbe.
use egui::{Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use glam::Vec2 as Point;
use skald_core::{
    files,
    flat::Drawn,
    scene::flat2d::{Paper, tiles::TileSet},
};
use std::{
    any::Any,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    sync::{Arc, Weak},
    time::{Duration, Instant, SystemTime},
};

/// Länger wird keine Kante, größere Bilder sind hier gröber. So viel kann jede Grafikkarte
const MOST: u32 = 2048;
/// So oft nachsehen, ob ein Bild auf der Platte neu ist
const AGAIN: Duration = Duration::from_secs(1);
/// Bis zu dieser Größe ist ein Bild aus Punkten gemalt und bleibt beim Vergrößern eckig
const FINE: f32 = 64.0;

#[derive(Clone)]
pub struct Art {
    pub tex: TextureHandle,
    /// Größe in Punkten des Bildes
    pub size: Vec2,
}
impl Art {
    fn new(ctx: &Context, name: &str, p: &Paper, crisp: bool) -> Self {
        let k = p.w.max(p.h).div_ceil(MOST).max(1);
        let (w, h) = (p.w.div_ceil(k).max(1), p.h.div_ceil(k).max(1));
        let mut img = ColorImage::filled([w as usize, h as usize], Color32::TRANSPARENT);
        for (x, y) in (0..p.h.div_ceil(k)).flat_map(|y| (0..p.w.div_ceil(k)).map(move |x| (x, y))) {
            let [r, g, b, a] = p.at(x * k, y * k);
            img[(x as usize, y as usize)] = Color32::from_rgba_unmultiplied(r, g, b, a);
        }
        let how = if crisp {
            TextureOptions { minification: egui::TextureFilter::Linear, ..TextureOptions::NEAREST }
        } else {
            TextureOptions::LINEAR
        };
        Self { tex: ctx.load_texture(name, img, how), size: vec2((w * k) as f32, (h * k) as f32) }
    }
    /// Ausschnitt in Punkten: x, y, Breite, Höhe
    pub fn uv(&self, [x, y, w, h]: [u32; 4]) -> Rect {
        let at = |x: u32, y: u32| pos2(x as f32 / self.size.x, y as f32 / self.size.y);
        Rect::from_min_max(at(x, y), at(x + w, y + h))
    }
}
/// Ein Bild und wem es gehört. Die schwache Zeigerhälfte hält den Platz frei: Nichts Neues liegt dort, wo dieses lag
struct Slot {
    name: String,
    owner: Weak<dyn Any>,
    print: u64,
    art: Art,
}
/// Ein Bild von der Platte
struct Leaf {
    seen: Instant,
    age: Option<SystemTime>,
    art: Option<Art>,
}
#[derive(Default)]
pub struct Arts {
    slots: Vec<Slot>,
    leaves: HashMap<PathBuf, Leaf>,
}
impl Arts {
    /// Bogen eines Satzes, in dem `Atlas::cells` zählt
    pub fn tiles(&mut self, ctx: &Context, s: &Arc<TileSet>) -> Art {
        let crisp = s.size[0].max(s.size[1]) as f32 <= FINE;
        self.of(ctx, format!("tiles/{}", s.name), s, &s.atlas.color, crisp)
    }
    /// Bogen einer Figur
    pub fn sheet(&mut self, ctx: &Context, d: &Arc<Drawn>) -> Art {
        let s = &d.sheet;
        self.of(ctx, format!("sprites/{}", s.name), d, &s.atlas.color, Point::from(s.size).max_element() <= FINE)
    }
    fn of<T: Any>(&mut self, ctx: &Context, name: String, owner: &Arc<T>, p: &Paper, crisp: bool) -> Art {
        let at = Arc::as_ptr(owner) as *const ();
        let slot = self.slots.iter().position(|s| s.name == name);
        if let Some(s) = slot.map(|i| &self.slots[i])
            && Weak::as_ptr(&s.owner) as *const () == at
        {
            return s.art.clone();
        }
        let weak: Weak<T> = Arc::downgrade(owner);
        let owner: Weak<dyn Any> = weak;
        // Meist ist nur der Text daneben neu, dann bleibt das Bild
        let print = print(p);
        if let Some(s) = slot.map(|i| &mut self.slots[i]).filter(|s| s.print == print) {
            s.owner = owner;
            return s.art.clone();
        }
        if let Some(i) = slot {
            self.slots.swap_remove(i);
        }
        let art = Art::new(ctx, &name, p, crisp);
        self.slots.push(Slot { name, owner, print, art: art.clone() });
        art
    }
    /// Das Bild, wie es in der Datei steht, auch aus Aseprite. `None`: Es lässt sich nicht lesen
    pub fn file(&mut self, ctx: &Context, p: &Path, crisp: bool) -> Option<Art> {
        let old = self.leaves.get_mut(p);
        if let Some(l) = old.as_ref().filter(|l| l.seen.elapsed() < AGAIN) {
            return l.art.clone();
        }
        let age = p.metadata().and_then(|m| m.modified()).ok();
        if let Some(l) = old.filter(|l| l.age == age) {
            l.seen = Instant::now();
            return l.art.clone();
        }
        let paper = files::read(p).ok().and_then(|b| Paper::open(&b).ok());
        let art = paper.map(|q| Art::new(ctx, &p.to_string_lossy(), &q, crisp));
        self.leaves.insert(p.into(), Leaf { seen: Instant::now(), age, art: art.clone() });
        art
    }
}
fn print(p: &Paper) -> u64 {
    let mut h = DefaultHasher::new();
    (p.w, p.h, &p.px).hash(&mut h);
    h.finish()
}
