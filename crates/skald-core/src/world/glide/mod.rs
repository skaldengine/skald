//! Bilder zwischen zwei Schritten: Rechnet das Spiel in festen Schritten, zeigt der Bildschirm etwas dazwischen. Vor dem
//! nächsten Schritt steht alles wieder dort, wo es wirklich ist.
mod soft;

use super::{Entity, World};
use glam::{Mat4, Quat, Vec2, Vec3};
use skald_render::Camera;
use soft::{Folds, Loose, folds};

/// Weiter bewegt sich in einem Schritt niemand, er ist gesprungen. Meter
const JUMP: f32 = 1.5;

struct Pose {
    id: u32,
    at: (Vec3, Quat, Vec3),
    prev: Mat4,
    skin: Vec<[[f32; 4]; 3]>,
}
impl Pose {
    fn of(e: &Entity) -> Self {
        let skin = e.char.as_ref().map_or(vec![], |c| c.anim.skin.clone());
        Self { id: e.id, at: (e.pos, e.rot, e.scale), prev: e.prev, skin }
    }
}
/// Lage aller bewegten Dinge an einem Schritt
pub struct Moment {
    all: Vec<Pose>,
    folds: Folds,
    cam: Camera,
    /// In 2D: Mitte und Zoom
    eye: Option<(Vec2, f32)>,
}
/// Was gerade zu sehen ist, und wie es wirklich ist
pub struct Shown {
    truth: Vec<Pose>,
    home: Camera,
    middle: Option<(Vec2, f32)>,
    loose: Loose,
    /// Gezeigte Lagen, um zu merken, ob seitdem jemand anders etwas bewegt hat
    seen: Vec<(u32, (Vec3, Quat, Vec3), Mat4)>,
    cam: (Vec3, Vec3),
    eye: Option<(Vec2, f32)>,
}
impl World {
    pub fn moment(&self) -> Moment {
        Moment { all: self.poses(), folds: folds(&self.cloths.list), cam: self.cam, eye: self.eye2() }
    }
    fn poses(&self) -> Vec<Pose> {
        self.moving().map(Pose::of).collect()
    }
    fn eye2(&self) -> Option<(Vec2, f32)> {
        self.flat.as_ref().map(|p| (p.eye.at, p.eye.zoom))
    }
    /// `k`: 0 = wie bei `from`, 1 = wie jetzt. `last`: das Bild davor
    pub fn glide(&mut self, from: &Moment, k: f32, last: Option<&Shown>) -> Shown {
        let (truth, home, middle) = (self.poses(), self.cam, self.eye2());
        let mut seen = Vec::with_capacity(truth.len());
        for now in &truth {
            let Some(i) = self.index(now.id) else { continue };
            let e = &mut self.entities[i];
            let old = from.all.binary_search_by_key(&now.id, |p| p.id).ok().map(|k| &from.all[k]);
            if let Some(o) = old.filter(|o| o.at.0.distance_squared(now.at.0) < JUMP * JUMP) {
                e.pos = o.at.0.lerp(now.at.0, k);
                e.rot = o.at.1.slerp(now.at.1, k);
                e.scale = o.at.2.lerp(now.at.2, k);
                if let Some(c) = e.char.as_mut().filter(|c| c.anim.skin.len() == o.skin.len()) {
                    let all = c.anim.skin.iter_mut().zip(&o.skin);
                    all.for_each(|(a, b)| {
                        a.as_flattened_mut().iter_mut().zip(b.as_flattened()).for_each(|(a, b)| {
                            *a = b + (*a - b) * k;
                        })
                    });
                }
            }
            let xform = e.xform();
            let was = last.and_then(|l| l.seen.binary_search_by_key(&now.id, |s| s.0).ok().map(|k| l.seen[k].2));
            e.prev = was.unwrap_or(xform);
            seen.push((now.id, (e.pos, e.rot, e.scale), xform));
        }
        if !self.cut {
            let (a, b) = (&from.cam, &mut self.cam);
            (b.pos, b.target) = (a.pos.lerp(b.pos, k), a.target.lerp(b.target, k));
            (b.fov, b.roll) = (a.fov + (b.fov - a.fov) * k, a.roll + (b.roll - a.roll) * k);
            if let (Some((at, zoom)), Some(p)) = (from.eye, &mut self.flat) {
                (p.eye.at, p.eye.zoom) = (at.lerp(p.eye.at, k), zoom + (p.eye.zoom - zoom) * k);
            }
        }
        let loose = self.glide_loose(&from.folds, k, last.map(|l| &l.loose));
        Shown { truth, home, middle, loose, seen, cam: (self.cam.pos, self.cam.target), eye: self.eye2() }
    }
    /// Alles dorthin, wo es wirklich ist
    pub fn settle_glide(&mut self, s: &mut Shown) {
        self.settle_loose(&mut s.loose);
        for (now, seen) in s.truth.iter().zip(&s.seen).filter(|(a, b)| a.id == b.0) {
            let Some(i) = self.index(now.id) else { continue };
            let e = &mut self.entities[i];
            if (e.pos, e.rot, e.scale) == seen.1 {
                (e.pos, e.rot, e.scale) = now.at;
            }
            e.prev = now.prev;
            if let Some(c) = &mut e.char {
                c.anim.skin.clone_from(&now.skin);
            }
        }
        if (self.cam.pos, self.cam.target) == s.cam {
            self.cam = s.home;
        }
        if self.eye2() == s.eye
            && let (Some(p), Some(eye)) = (&mut self.flat, s.middle)
        {
            (p.eye.at, p.eye.zoom) = eye;
        }
    }
}
