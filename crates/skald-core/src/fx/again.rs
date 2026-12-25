use super::{Fx, Source};
use glam::Vec3;
use std::hash::{DefaultHasher, Hash, Hasher};

const MEMORY: f64 = 2.0;
const NEAR: f32 = 0.6;

struct Begun {
    at: f64,
    what: u64,
    pos: Vec3,
    open: bool,
}
#[derive(Default)]
pub(super) struct Again {
    begun: Vec<Begun>,
    back: Option<f64>,
}
impl Again {
    pub fn step(&mut self, muted: bool, now: f64, dt: f32) {
        self.back = self.back.filter(|_| muted).map(|b| (b - dt as f64).max(0.0));
        if !muted {
            self.begun.retain(|b| b.at > now - MEMORY);
        }
    }
}

impl Fx {
    pub fn go_back(&mut self, sources: Vec<Source>, back: f32) {
        self.sources = sources;
        let from = self.stock.now - back as f64 - 1e-3;
        self.again.begun.iter_mut().for_each(|b| b.open = b.at >= from);
        self.again.back = Some(back as f64);
    }
    pub(super) fn begin(&mut self, name: &str, part: usize, pos: Vec3) -> Option<f64> {
        let mut h = DefaultHasher::new();
        (name, part).hash(&mut h);
        let (what, a) = (h.finish(), &mut self.again);
        let late = match (self.muted, a.back) {
            (false, _) => 0.0,
            (true, None) => return None,
            (true, Some(back)) => {
                let same = |b: &&mut Begun| b.open && b.what == what && b.pos.distance_squared(pos) < NEAR * NEAR;
                if let Some(b) = a.begun.iter_mut().find(same) {
                    b.open = false;
                    return None;
                }
                back
            }
        };
        a.begun.push(Begun { at: self.stock.now - late, what, pos, open: false });
        Some(late)
    }
}
