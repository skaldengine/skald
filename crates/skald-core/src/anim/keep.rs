//! Den Stand der Animationen merken und zurückholen. Damit rechnet ein Mitspieler Eingaben noch einmal, ohne dass die
//! Haltung springt: Knochen, Stoff und Füße machen dabei nicht mit.
use super::{animator::Animator, clip::Clip, layers::Playing, motion::Warp};
use glam::Vec3;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Kept {
    layers: Vec<Playing>,
    moved: Vec3,
    turned: f32,
    warp: Option<Warp>,
    time: f32,
    base: Arc<Clip>,
    old_base: Option<(Arc<Clip>, f32)>,
}
impl Animator {
    pub fn keep(&self) -> Kept {
        Kept {
            layers: self.layers.clone(),
            moved: self.moved,
            turned: self.turned,
            warp: self.warp,
            time: self.time,
            base: self.base.clone(),
            old_base: self.old_base.clone(),
        }
    }
    pub fn restore(&mut self, k: &Kept) {
        self.layers.clone_from(&k.layers);
        (self.moved, self.turned, self.warp, self.time) = (k.moved, k.turned, k.warp, k.time);
        (self.base, self.old_base) = (k.base.clone(), k.old_base.clone());
        self.finished = None;
        self.fired.clear();
    }
}
impl Kept {
    /// Name und Zeit der laufenden Animation
    pub fn running(&self) -> Option<(&str, f32)> {
        self.layers.last().filter(|l| !l.out).map(|l| (&l.clip.name[..], l.t))
    }
    pub fn base(&self) -> &str {
        &self.base.name
    }
}
