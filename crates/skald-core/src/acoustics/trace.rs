//! Einen Weg des Schalls verfolgen: vom Ohr weg, von Wand zu Wand, bis er ins Freie kommt oder verebbt.
use super::Acoustics;
use crate::{assets::Height, phys::Hit, scene::Rng, world::World};
use glam::Vec3;

pub(super) const BOUNCES: usize = 10;
/// Weiter reicht kein Strahl
pub(super) const FAR: f32 = 140.0;

#[derive(Clone, Copy, Default)]
pub(super) struct Bounce {
    pub pos: Vec3,
    pub normal: Vec3,
    /// Länge des Wegs hierher
    pub dist: f32,
    pub surface: u16,
}
#[derive(Clone, Copy)]
pub(super) struct Chain {
    pub from: Vec3,
    pub dir: Vec3,
    pub hits: [Bounce; BOUNCES],
    pub n: u8,
    /// Kam ins Freie
    pub open: bool,
}
impl Chain {
    pub fn hits(&self) -> &[Bounce] {
        &self.hits[..self.n as usize]
    }
}
/// Gleichmäßig verteilte Richtung Nummer `n`
fn direction(n: u32) -> Vec3 {
    let (a, b) = ((n as f64 * 0.754_877_666_2).fract() as f32, (n as f64 * 0.569_840_290_9).fract() as f32);
    let (y, (s, c)) = (1.0 - 2.0 * a, (b * std::f32::consts::TAU).sin_cos());
    let r = (1.0 - y * y).max(0.0).sqrt();
    Vec3::new(c * r, y, s * r)
}
/// Das Gelände, wenn man darüber ist. Höhlen darunter haben es nicht zur Decke
pub(super) fn soil(w: &World, ear: Vec3) -> Option<&Height> {
    w.height.as_deref().filter(|h| ear.y > h.at(ear.x, ear.z) - 0.05)
}
impl Acoustics {
    pub(super) fn cast(w: &World, h: Option<&Height>, from: Vec3, dir: Vec3, max: f32) -> Option<Hit> {
        w.phys.ray(from, dir, max, h)
    }
    pub(super) fn follow(&mut self, w: &World, ear: Vec3) -> Chain {
        let h = soil(w, ear);
        let mut dir = direction(self.count);
        let mut r = Rng(self.count as u64 ^ 0x5EED);
        self.count = self.count.wrapping_add(1);
        let mut c = Chain { from: ear, dir, hits: Default::default(), n: 0, open: false };
        let (mut at, mut left) = (ear, 1.0);
        while (c.n as usize) < BOUNCES {
            let Some(hit) = Self::cast(w, h, at, dir, FAR) else {
                c.open = true;
                break;
            };
            let n = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
            let surface = self.surface(w, hit.entity);
            c.hits[c.n as usize] = Bounce { pos: hit.pos, normal: n, dist: hit.dist, surface };
            c.n += 1;
            left *= 1.0 - self.surfaces.get(surface as usize).absorb[1];
            if left < 0.02 {
                break;
            }
            // Raue Wände streuen: die Hälfte spiegelt, die andere geht irgendwohin
            dir = if r.f() < 0.5 {
                dir - n * 2.0 * dir.dot(n)
            } else {
                (n + Vec3::new(r.f() - 0.5, r.f() - 0.5, r.f() - 0.5).normalize_or(n) * 0.999).normalize_or(n)
            };
            at = hit.pos + n * 0.02;
        }
        c
    }
}
