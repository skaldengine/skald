use crate::world::{Char, Entity, World};
use glam::Vec3;
use skald_render::Camera;

const RATES: [(f32, u32); 5] = [(20.0, 1), (32.0, 2), (44.0, 3), (64.0, 4), (90.0, 6)];
const RAREST: u32 = 8;
const ALIKE: f32 = 60.0;
const HIDDEN: f32 = 8.0;

struct View {
    eye: Vec3,
    dir: Vec3,
    edge: (f32, f32),
    zoom: f32,
}
impl View {
    fn new(c: &Camera) -> Self {
        let half = (c.fov * 0.5).to_radians().tan();
        let edge = (half * 2.6).atan();
        let zoom = half / 25f32.to_radians().tan();
        Self { eye: c.pos, dir: (c.target - c.pos).normalize_or(Vec3::NEG_Z), edge: edge.sin_cos(), zoom }
    }
    fn of(&self, mid: Vec3, r: f32) -> (f32, bool) {
        let d = mid - self.eye;
        let along = d.dot(self.dir);
        let across = (d.length_squared() - along * along).max(0.0).sqrt();
        (d.length() * self.zoom, across * self.edge.1 - along * self.edge.0 < r)
    }
}
pub(super) struct Sight {
    views: Vec<View>,
    same: Option<f32>,
}
pub(super) struct Far {
    pub every: u32,
    pub coarse: f32,
    pub away: f32,
    pub share: bool,
}
fn rate(away: f32) -> u32 {
    RATES.iter().find(|r| away < r.0).map_or(RAREST, |r| r.1)
}
fn coarse(away: f32) -> f32 {
    ((away - 12.0) / 28.0).clamp(0.0, 1.0)
}
impl World {
    pub(crate) fn coarse(&self, i: usize) -> f32 {
        let (s, e) = (Sight::of_world(self), &self.entities[i]);
        e.char.as_ref().map_or(0.0, |c| coarse(s.same.unwrap_or_else(|| s.away(e, c).0)))
    }
}
impl Sight {
    pub fn of_world(w: &World) -> Self {
        let same = if w.base.is_some() { Some(0.0) } else { (w.blind && !w.seen).then_some(f32::MAX) };
        Self { same, views: w.cameras().map(View::new).collect() }
    }
    pub fn of(&self, e: &Entity) -> Far {
        let Some(c) = &e.char else { return Far { every: 1, coarse: 0.0, away: 0.0, share: false } };
        let (away, every) = self.same.map_or_else(|| self.away(e, c), |d| (d, rate(d).min(4)));
        let busy = c.attack.is_some()
            || c.marks.hands.is_some()
            || c.marks.lean.is_some()
            || c.frozen
            || c.travel.is_some()
            || c.pair != 0
            || c.doll.is_some()
            || c.anim.bound();
        let every = if busy { 1 } else { every };
        let coarse = if busy { 0.0 } else { coarse(away) };
        Far { every, coarse, away, share: self.measures() && !busy && away > ALIKE }
    }
    fn away(&self, e: &Entity, c: &Char) -> (f32, u32) {
        let size = (e.scale.x * c.anim.rig.unit().max(0.2) * c.desc.detail).max(1e-3);
        let (mid, tall) = (e.pos + Vec3::Y * 0.5 * c.desc.height * e.scale.y, c.desc.height * e.scale.y);
        let (mut away, mut every) = (f32::MAX, RAREST);
        for v in &self.views {
            let (d, seen) = v.of(mid, tall);
            let d = d / size;
            away = away.min(d);
            every = every.min(if e.visible && seen || d <= HIDDEN { rate(d) } else { rate(d).max(4) });
        }
        (away, every)
    }
    pub fn measures(&self) -> bool {
        self.same.is_none()
    }
}
