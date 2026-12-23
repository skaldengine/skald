//! Text-Animationen als Teil der Mischung: Sie rechnen wie immer, ihr Ergebnis wird danach als Haltung abgelesen.
use super::{
    super::{
        animator::{Animator, Frame},
        legs::{Foot, Step},
    },
    mixer::Motion,
};
use glam::Vec3;

impl Animator {
    /// Haltung aus Schlüsseln berechnen und in `m.key` ablegen. Blick und Treffer kommen erst nach dem Mischen dazu.
    pub(super) fn solve_keys(&mut self, f: &Frame, m: &mut Motion) -> [Foot; 2] {
        let led = m.led();
        if m.base.is_some() && !m.keyed && !self.fresh {
            // Die Füße stehen noch, wo die andere Bewegung sie ließ, und setzen von dort nach
            for (s, p) in self.feet.iter_mut().zip(&m.plants) {
                *s = Step::at(p.ground().with_y(0.0), p.yaw);
            }
        }
        let kept = (self.look, self.hurt, self.hurt_v);
        (self.look, self.hurt, self.hurt_v) = Default::default();
        let mut mix = self.blend(f.dt);
        if led {
            // Laufen kommt von der Grundbewegung
            mix.full = 1.0;
        }
        let gait = self.step_gait(f, mix.full);
        gait.sway(&mut mix.pose, mix.act);
        self.spring(f, &mut mix.pose);
        let feet = self.plan_feet(f, &mix.pose, &gait);
        self.solve_torso(f, &mix.pose, &feet);
        self.solve_arms(f, &mix.pose);
        self.solve_legs(f, &mix.pose, &feet);
        (self.look, self.hurt, self.hurt_v) = kept;
        m.map.read(f, &self.global, &mut m.key);
        feet
    }
    /// Treffer federn aus, wie bei Text-Animationen, hier aber auf jeder Haltung
    pub(super) fn shake_off(&mut self, f: &Frame) -> Vec3 {
        self.hurt_v += (-self.hurt * 190.0 - self.hurt_v * 17.0) * f.dt;
        self.hurt += self.hurt_v * f.dt;
        f.ry.inverse() * self.hurt
    }
}
