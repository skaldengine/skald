//! Durchgänge: Türen und Fenster, die ein Skript öffnet und schließt. Schall sucht sich zuerst durch sie seinen Weg.
use crate::{scene::PortalDesc, world::World};
use glam::{Quat, Vec3};

pub struct Portal {
    pub desc: PortalDesc,
    pub open: f32,
    normal: Vec3,
    side: Vec3,
}
impl Portal {
    fn new(d: &PortalDesc) -> Self {
        let q = Quat::from_rotation_y(d.yaw.to_radians());
        Self { open: d.open, normal: q * Vec3::Z, side: q * Vec3::X, desc: d.clone() }
    }
    /// Kreuzt die Strecke diese Öffnung?
    fn crossed(&self, a: Vec3, b: Vec3) -> bool {
        let (da, db) = ((a - self.desc.pos).dot(self.normal), (b - self.desc.pos).dot(self.normal));
        // Auch ein Weg mit einer Ecke genau in der Öffnung kreuzt sie einmal
        if (da > 0.0) == (db > 0.0) {
            return false;
        }
        let p = a + (b - a) * (da / (da - db)) - self.desc.pos;
        p.dot(self.side).abs() <= self.desc.size[0] * 0.55 && p.y.abs() <= self.desc.size[1] * 0.55
    }
    /// Punkte in der Öffnung, durch die Schall gehen kann
    pub(super) fn point(&self, k: u32) -> Vec3 {
        let f = |n: u32| ((k.wrapping_mul(n) % 97) as f32 / 96.0 - 0.5) * 0.8;
        let (x, y) = if k & 1 == 0 { (0.0, 0.0) } else { (f(37), f(59)) };
        self.desc.pos + self.side * x * self.desc.size[0] + Vec3::Y * y * self.desc.size[1]
    }
}
/// Was alle Türen auf dieser Strecke durchlassen
pub(super) fn passes(all: &[Portal], a: Vec3, b: Vec3) -> [f32; 3] {
    let mut g = [1.0; 3];
    for p in all.iter().filter(|p| p.open < 0.999 && p.crossed(a, b)) {
        for (g, loss) in g.iter_mut().zip(p.desc.loss) {
            // Schon ein Spalt lässt viel durch
            let shut = skald_sound::gain(loss);
            *g *= shut + (1.0 - shut) * p.open.clamp(0.0, 1.0).sqrt();
        }
    }
    g
}
/// Durchgänge der Szene und ihrer Zonen. Wer schon offen stand, bleibt es
pub(super) fn renew(old: &mut Vec<Portal>, w: &World) {
    let mut all: Vec<Portal> = w.places().flat_map(|s| s.sound.portal.iter()).map(Portal::new).collect();
    for p in all.iter_mut().filter(|p| !p.desc.name.is_empty()) {
        if let Some(o) = old.iter().find(|o| o.desc.name == p.desc.name) {
            p.open = o.open;
        }
    }
    *old = all;
}
