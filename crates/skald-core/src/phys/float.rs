//! Lose Teile im Wasser: Auftrieb, Strömung und die Wellen, die sie schlagen.
use super::{Phys, g, v};
use glam::Vec3;

impl Phys {
    /// Auftrieb und Strömung für lose Teile im Wasser. Ob etwas schwimmt, entscheiden seine Masse und seine Form.
    pub fn float(&mut self, dt: f32, water: &dyn Fn(f32, f32) -> Option<Vec3>, time: f32, drops: &mut Vec<[f32; 4]>) {
        for (_, b) in self.w.bodies.iter_mut().filter(|b| b.1.is_dynamic()) {
            let id = b.user_data as u32;
            let p = g(b.translation());
            let Some(w) = water(p.x, p.z) else { continue };
            let Some(c) = b.colliders().first().and_then(|c| self.w.colliders.get(*c)) else { continue };
            let bb = c.compute_aabb();
            let (lo, hi) = (bb.mins.y, bb.maxs.y);
            let level = w.y + 0.025 * (time * 1.3 + id as f32 + p.x * 0.6).sin();
            let sub = ((level - lo) / (hi - lo).max(1e-3)).clamp(0.0, 1.0);
            if sub <= 0.0 {
                continue;
            }
            let light = 1000.0 * c.volume() / b.mass().max(1e-3);
            let old = g(b.linvel());
            let mut v0 = old + Vec3::Y * 9.81 * sub * light.min(6.0) * dt;
            let k = 1.0 - (-2.4 * sub * dt).exp();
            v0 += (Vec3::new(w.x, 0.0, w.z) - v0) * k;
            let spin = g(b.angvel()) * (1.0 - (1.0 - (-1.6 * sub * dt).exp()));
            b.set_linvel(v(v0), true);
            b.set_angvel(v(spin), true);
            if sub < 0.98 {
                let r = ((bb.maxs.x - bb.mins.x + bb.maxs.z - bb.mins.z) * 0.25).clamp(0.08, 2.0);
                drops.push([
                    p.x,
                    p.z,
                    r,
                    (old.y * 0.02).clamp(-0.12, 0.06) + 0.004 * (old - Vec3::new(w.x, old.y, w.z)).length().min(3.0),
                ]);
            }
        }
    }
}
