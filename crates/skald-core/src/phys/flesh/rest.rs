use super::{Phys, g, v};
use glam::Vec3;

impl Phys {
    pub fn rest_flesh(&mut self, id: u32, off: bool) {
        let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) else { return };
        if b.is_enabled() != off {
            return;
        }
        b.set_enabled(!off);
        for k in 0..b.num_particles() {
            b.set_particle_velocity(k, v(Vec3::ZERO));
            b.set_particle_position(k, b.particle_position(k));
        }
        if !off {
            b.wake_up();
        }
    }
    pub fn pin_flesh(&mut self, off: impl Fn(u32) -> bool) {
        for f in self.flesh.values_mut() {
            let Some(b) = self.w.soft_bodies.get_mut(f.body) else { continue };
            for s in f.stitches.iter_mut().filter(|s| s.both && off(s.to.id)) {
                b.detach_particle(s.dot as usize);
                b.set_particle_pinned(s.dot as usize, true);
                (s.both, s.lent) = (false, true);
            }
        }
    }
    pub fn grip_flesh(&mut self, known: impl Fn(u32) -> bool) {
        for f in self.flesh.values_mut().filter(|f| f.stitches.iter().any(|s| s.lent)) {
            let Some(b) = self.w.soft_bodies.get_mut(f.body) else { continue };
            f.stitches.retain_mut(|s| {
                let dot = s.dot as usize;
                if !s.lent {
                    return true;
                }
                if !known(s.to.id) {
                    b.set_particle_pinned(dot, false);
                    b.wake_up();
                    return false;
                }
                let Some((h, body)) = self.bodies.get(&s.to.id).and_then(|h| Some((*h, self.w.bodies.get(*h)?))) else {
                    return true;
                };
                let at = g(body.position().transform_point(v(s.at)));
                if g(b.particle_position(dot)).distance(at) > 1e-3 {
                    b.set_particle_position(dot, v(at));
                }
                b.set_particle_pinned(dot, false);
                b.attach_particle(dot, h, &self.w.bodies);
                (s.both, s.lent) = (true, false);
                true
            });
        }
    }
}
