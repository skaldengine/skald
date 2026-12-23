//! Sprung und Fall einer Figur, die dafür keine eigene Bewegung hat: abdrücken, die Beine anziehen, zum Boden strecken.
//! Wohin sie gerade gehört, sagt allein, wie schnell sie steigt oder fällt, deshalb passt es zu jedem Sprung.
use crate::{
    anim::{
        animator::{Animator, Frame},
        gait::Gait,
        layers::Blend,
        math::damp,
        pose::Pose,
    },
    scene::quat_deg,
};
use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Leap {
    /// Springt oder fällt sie? Wer nur schwebt, behält seine Haltung
    on: bool,
    /// So weit bestimmt er die Haltung, 0..1
    w: f32,
    /// Steigen und Fallen, m/s bei 1,80 m
    up: f32,
    /// Dieser Fuß ist vorn
    lead: usize,
}
impl Leap {
    /// Ein Bild in der Luft. `lead`: welches Bein beim Absprung gerade vorn ist
    fn rise(&mut self, up: f32, lead: usize, dt: f32) {
        if !self.on {
            // Eine Stufe hinunter ist noch kein Fall
            if (-2.0..1.2).contains(&up) {
                return;
            }
            *self = Self { on: true, w: 0.0, up, lead };
        }
        self.up += (up - self.up) * damp(20.0, dt);
        self.w += (1.0 - self.w) * damp(if self.up > 0.0 { 14.0 } else { 7.0 }, dt);
    }
    /// `way`: wohin es geht, in Figurachsen, 1 = so schnell wie ein Lauf. `arms`: so frei sind die Arme
    fn lay(&self, w: f32, way: Vec3, arms: f32, p: &mut Pose) {
        let w = self.w * w;
        if w < 1e-3 {
            return;
        }
        let r = (self.up / 5.0).clamp(-1.0, 1.0);
        let (rise, fall) = (r.max(0.0), (-r).max(0.0));
        // Oben im Bogen sind die Beine angezogen, beim Absprung und vor dem Boden fast gestreckt
        let tuck = 1.0 - 0.85 * r * r;
        let far = way.length();
        for (k, s) in [(0, -1.0f32), (1, 1.0)] {
            let front = k == self.lead;
            let (high, along) = if front { (0.20 + 0.08 * far, 1.0) } else { (0.15, -1.0) };
            let foot = Vec3::new(s * 0.10, 0.02 + high * tuck, 0.03 * tuck) + way * along * (0.08 + 0.16 * tuck);
            p.foot[k] = p.foot[k].lerp(foot, w);
            // Die Arme gehen beim Fallen auseinander, sonst schwingen sie gegen die Beine
            let out = Vec3::new(s * (0.05 * tuck + 0.15 * fall), 0.05 * rise + 0.09 * tuck + 0.17 * fall, -0.05 * tuck);
            p.hand[k] += (out - way * along * 0.12 * (1.0 - fall)) * w * arms;
        }
        p.hips.y += 0.02 * rise * w;
        let bow = (1.0 + 10.0 * tuck) * w;
        p.spine = quat_deg([0.0, -0.5 * bow, 0.0]) * p.spine;
        p.chest = quat_deg([0.0, -0.5 * bow * arms, 0.0]) * p.chest;
        // Der Blick bleibt vorn
        p.head = quat_deg([0.0, 0.5 * bow, 0.0]) * p.head;
    }
}
impl Animator {
    /// Ohne eigene Animation für die Luft. Was gerade spielt, geht vor
    pub(in crate::anim) fn leap(&mut self, f: &Frame, gait: &Gait, mix: &mut Blend) {
        let free = f.i.airborne && f.i.hold.is_none() && self.saddle.is_none() && f.i.afloat < 0.05;
        let w = self.life.desc.weight.clamp(0.0, 1.0) * (1.0 - mix.full);
        if !free || w <= 0.0 {
            self.life.leap = Leap::default();
            return;
        }
        let lead = (gait.swing(1).along > gait.swing(0).along) as usize;
        let l = &mut self.life.leap;
        l.rise(f.i.go.up / f.u.max(1e-3), lead, f.dt);
        let way = (f.ry.inverse() * f.i.vel / (3.5 * f.u.max(1e-3))).with_y(0.0).clamp_length_max(1.0);
        let arms = (1.0 - mix.act) * (1.0 - 0.7 * mix.pose.two);
        l.lay(w, way, arms, &mut mix.pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    /// Haltungen eines Sprungs mit 5.4 m/s, je Bild: Höhe der Figur über dem Boden und die Haltung
    fn jump(way: Vec3) -> Vec<(f32, Pose)> {
        let (mut l, mut up, mut y, mut all) = (Leap::default(), 5.4f32, 0.0f32, vec![]);
        while y >= 0.0 {
            l.rise(up, 1, DT);
            let mut p = Pose::default();
            l.lay(1.0, way, 1.0, &mut p);
            all.push((y, p));
            y += up * DT;
            up -= if up > 0.0 { 19.0 } else { 25.6 } * DT;
        }
        all
    }
    #[test]
    fn the_legs_fold_at_the_top_and_reach_for_the_ground() {
        let all = jump(Vec3::NEG_Z);
        let top = all.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
        assert!(top.foot[1].y > 0.2 && top.foot[0].y > 0.1, "{:?}", top.foot);
        assert!(top.foot[1].z < -0.15 && top.foot[0].z > 0.15, "the right leg leads: {:?}", top.foot);
        assert!(top.hand[0].z < top.hand[1].z, "the arms swing against the legs: {:?}", top.hand);
        let end = all.last().unwrap().1;
        assert!(end.foot.iter().all(|f| f.y < 0.1), "{:?}", end.foot);
        assert!(end.hand[1].x > top.hand[1].x + 0.03, "the arms spread: {:?}", end.hand);
        // Kein Körperteil springt
        for (a, b) in all.iter().zip(&all[1..]) {
            for k in 0..2 {
                assert!(a.1.foot[k].distance(b.1.foot[k]) < 0.06 && a.1.hand[k].distance(b.1.hand[k]) < 0.05);
            }
        }
    }
    #[test]
    fn a_step_down_and_a_hover_are_no_leap() {
        let mut l = Leap::default();
        for up in [0.0, -0.5, -1.4, 0.6] {
            l.rise(up, 0, DT);
        }
        assert!(!l.on && l.w == 0.0);
        l.rise(-2.4, 0, DT);
        assert!(l.on && l.w < 0.2);
    }
}
