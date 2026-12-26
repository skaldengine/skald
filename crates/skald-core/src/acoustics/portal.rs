use super::Acoustics;
use crate::{assets::Height, phys::Hit, scene::PortalDesc, world::World};
use glam::{Quat, Vec3};

const DEEP: f32 = 0.3;
const LEAVES: usize = 6;

pub struct Portal {
    pub desc: PortalDesc,
    pub open: f32,
    normal: Vec3,
    side: Vec3,
}
impl Portal {
    pub(super) fn new(d: &PortalDesc) -> Self {
        let q = Quat::from_rotation_y(d.yaw.to_radians());
        Self { open: d.open, normal: q * Vec3::Z, side: q * Vec3::X, desc: d.clone() }
    }
    fn crossed(&self, a: Vec3, b: Vec3) -> bool {
        let (da, db) = ((a - self.desc.pos).dot(self.normal), (b - self.desc.pos).dot(self.normal));
        if (da > 0.0) == (db > 0.0) {
            return false;
        }
        let p = a + (b - a) * (da / (da - db)) - self.desc.pos;
        p.dot(self.side).abs() <= self.desc.size[0] * 0.55 && p.y.abs() <= self.desc.size[1] * 0.55
    }
    fn beyond(&self, p: Vec3, dir: Vec3) -> Option<f32> {
        let off = p - self.desc.pos;
        let half = [self.desc.size[0] * 0.5, self.desc.size[1] * 0.5, DEEP];
        let mut out = f32::MAX;
        for (axis, half) in [self.side, Vec3::Y, self.normal].into_iter().zip(half) {
            let (at, by) = (off.dot(axis), dir.dot(axis));
            if at.abs() > half {
                return None;
            }
            if by.abs() > 1e-6 {
                out = out.min((half - at * by.signum()) / by.abs());
            }
        }
        Some(out)
    }
    pub(super) fn point(&self, k: u32) -> Vec3 {
        let f = |n: u32| ((k.wrapping_mul(n) % 97) as f32 / 96.0 - 0.5) * 0.8;
        let (x, y) = if k & 1 == 0 { (0.0, 0.0) } else { (f(37), f(59)) };
        self.desc.pos + self.side * x * self.desc.size[0] + Vec3::Y * y * self.desc.size[1]
    }
}
impl Acoustics {
    pub(super) fn meet(&self, w: &World, h: Option<&Height>, from: Vec3, dir: Vec3, max: f32) -> Option<Hit> {
        let d = dir.normalize_or_zero();
        let mut at = 0.0;
        for _ in 0..LEAVES {
            let x = Self::cast(w, h, from + d * at, d, max - at)?;
            let dist = at + x.dist;
            let Some(more) = self.portals.iter().find_map(|p| p.beyond(x.pos, d)) else {
                return Some(Hit { dist, ..x });
            };
            at = dist + more + 1e-3;
            if at >= max {
                return None;
            }
        }
        None
    }
}
pub(super) fn passes(all: &[Portal], a: Vec3, b: Vec3) -> [f32; 3] {
    let mut g = [1.0; 3];
    for p in all.iter().filter(|p| p.open < 0.999 && p.crossed(a, b)) {
        for (g, loss) in g.iter_mut().zip(p.desc.loss) {
            let shut = skald_sound::gain(loss);
            *g *= shut + (1.0 - shut) * p.open.clamp(0.0, 1.0).sqrt();
        }
    }
    g
}
pub(super) fn renew(old: &mut Vec<Portal>, w: &World) {
    let mut all: Vec<Portal> = w.places().flat_map(|s| s.sound.portal.iter()).map(Portal::new).collect();
    for p in all.iter_mut().filter(|p| !p.desc.name.is_empty()) {
        if let Some(o) = old.iter().find(|o| o.desc.name == p.desc.name) {
            p.open = o.open;
        }
    }
    *old = all;
}
