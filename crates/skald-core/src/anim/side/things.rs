//! Waffe und Scheide, wie eine Aufnahme sie führt. Ohne sie liegt die Waffe fest in der Hand und die Scheide am Körper.
use crate::anim::{
    animator::Animator,
    frame::Frame,
    math::{damp, smooth},
};
use glam::{Mat4, Quat, Vec3};
use skald_asset::motion::{Human as H, Things};

/// Sekunden, in denen eine andere Aufnahme die Führung übernimmt
const CHANGE: f32 = 0.15;

#[derive(Clone, Debug, Default)]
pub struct Loose {
    /// Knochen der Figur, der die Scheide ist
    pub sheath: Option<usize>,
    /// Und der, der ihre Schlaufen trägt
    pub sling: Option<usize>,
    /// Die Scheide bleibt auf der Waffe, wie sie dort lag, als es begann
    pub on_weapon: bool,
    /// Ihre Lage gegen die Waffe
    kept: Option<(Quat, Vec3)>,
    shown: Things,
    /// Sekunden seit dem letzten Wechsel
    since: f32,
}
impl Loose {
    pub(in crate::anim) fn step(&mut self, now: &Things, cut: bool, fresh: bool, dt: f32) {
        self.since = if cut { 0.0 } else { self.since + dt };
        // Nach einem Wechsel gleiten sie hinüber, sonst folgen sie der Aufnahme genau
        let near = if fresh { 1.0 } else { damp(3.0 / CHANGE, dt).max((self.since / CHANGE - 1.0).clamp(0.0, 1.0)) };
        let goal = now.known;
        for k in 0..2 {
            let was = self.shown.known[k];
            let full = Things { known: [1.0; 2], ..*now };
            if goal[k] > 0.0 {
                let mut w = [0.0; 2];
                w[k] = near;
                self.shown.blend(&full, w);
            }
            self.shown.known[k] = was + (goal[k] - was) * near;
        }
    }
    /// Die Scheide liegt gerade so und soll womöglich dort bleiben. Lässt die Waffe sie wieder los, gleitet sie von da aus
    /// weiter wie nach einem Wechsel der Aufnahme
    fn keep(&mut self, now: (Quat, Vec3), weapon: (Quat, Vec3), hold: (Quat, Vec3), u: f32) -> (Quat, Vec3) {
        if !self.on_weapon {
            self.kept = None;
            return now;
        }
        let back = |a: (Quat, Vec3), b: (Quat, Vec3)| (a.0.inverse() * b.0, a.0.inverse() * (b.1 - a.1));
        let k = *self.kept.get_or_insert_with(|| back(weapon, now));
        let to = ((weapon.0 * k.0).normalize(), weapon.1 + weapon.0 * k.1);
        let (q, p) = back(hold, to);
        (self.shown.at[1], self.shown.known[1], self.since) = ((p / u, q), 1.0, 0.0);
        to
    }
    /// Lage des Dings `k`, wenn es an `hold` hängt, und wie sehr das gilt
    fn place(&self, k: usize, hold: (Quat, Vec3), u: f32) -> Option<((Quat, Vec3), f32)> {
        let (p, q) = self.shown.at[k];
        let w = self.shown.known[k];
        (w > 1e-3).then(|| (((hold.0 * q).normalize(), hold.1 + hold.0 * (p * u)), w))
    }
}
/// Wie sehr die Schlaufen der Scheide folgen, deren Mund so viele Meter neben seinem Platz ist
fn held(gap: f32) -> f32 {
    1.0 - smooth(((gap - 0.02) / 0.16).clamp(0.0, 1.0))
}
impl Animator {
    /// Waffe in der rechten Hand so legen, wie die Aufnahme sie zeigt
    pub(in crate::anim) fn turn_weapon(&mut self, u: f32) {
        let hand = self.global[self.rig.arm[1].c];
        let Some(((q, p), w)) = self.side.things.place(0, hand, u) else { return };
        let (_, r, at) = self.weapon[1].to_scale_rotation_translation();
        self.weapon[1] = Mat4::from_rotation_translation(r.slerp(q, w), at.lerp(p, w));
    }
    /// Der Knochen `b` hängt starr an seinem Elternteil, außer er ist die Scheide und die Aufnahme führt sie. Ihre
    /// Schlaufen gehen mit, bis eine Hand sie herausnimmt
    pub(super) fn sheathe(&mut self, b: usize, f: &Frame) {
        let (Some(sheath), sling) = (self.side.things.sheath, self.side.things.sling == Some(b)) else { return };
        if sheath != b && !sling {
            return;
        }
        let trunk = self.rig.spine[H::CHEST];
        let chest = self.global[trunk];
        if sheath == b {
            let led = self.side.things.place(1, chest, f.u);
            let ((q, p), w) = led.unwrap_or((self.global[b], 0.0));
            let (r, at) = self.global[b];
            let (_, wq, wp) = self.weapon[1].to_scale_rotation_translation();
            self.global[b] = self.side.things.keep((r.slerp(q, w), at.lerp(p, w)), (wq, wp), chest, f.u);
            return;
        }
        let Some(((q, mut p), mut w)) = self.side.things.place(1, chest, f.u) else { return };
        w *= held(p.distance(chest.1 + chest.0 * f.off(sheath, trunk)) / f.u);
        p += q * f.off(b, sheath);
        let (r, at) = self.global[b];
        self.global[b] = (r.slerp(q, w), at.lerp(p, w));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loops_stay_behind_when_a_hand_takes_the_sheath() {
        assert_eq!([0.0, 0.02, 0.18, 0.6].map(held), [1.0, 1.0, 0.0, 0.0]);
        assert!(held(0.08) > held(0.12));
    }
    #[test]
    fn a_kept_sheath_goes_with_the_weapon_and_glides_home() {
        let pose = |a: f32, x: f32| (Quat::from_rotation_z(a), Vec3::new(x, 1.0, 0.0));
        let (mut l, chest) = (Loose::default(), pose(0.2, 0.0));
        let same = |a: (Quat, Vec3), b: (Quat, Vec3)| a.0.angle_between(b.0) < 2e-3 && a.1.distance(b.1) < 1e-4;
        let now = pose(1.0, 0.5);
        assert!(same(l.keep(now, pose(1.0, 0.4), chest, 0.9), now));
        l.on_weapon = true;
        assert!(same(l.keep(now, pose(1.0, 0.4), chest, 0.9), now));
        // Danach zählt nur noch die Waffe
        let to = l.keep(pose(0.0, 0.0), pose(1.5, 0.8), chest, 0.9);
        assert!((to.0.angle_between(pose(1.5, 0.0).0) < 2e-3) && (to.1.distance(pose(0.0, 0.8).1) - 0.1).abs() < 1e-4);
        l.on_weapon = false;
        let (from, w) = l.place(1, chest, 0.9).unwrap();
        assert!(same(from, to) && w == 1.0);
        (0..30).for_each(|_| l.step(&Things::default(), false, false, 1.0 / 60.0));
        assert!(l.place(1, chest, 0.9).is_none());
    }
    #[test]
    fn a_change_glides_and_a_fast_weapon_does_not_lag() {
        let of = |a: f32| Things::new([Some((Vec3::ZERO, Quat::from_rotation_x(a))), None]);
        let (mut l, dt) = (Loose::default(), 1.0 / 60.0);
        l.step(&of(0.0), false, true, dt);
        let angle = |l: &Loose| l.shown.at[0].1.to_scaled_axis().x;
        l.step(&of(1.0), true, false, dt);
        assert!(angle(&l) > 0.1 && angle(&l) < 0.5, "{}", angle(&l));
        (0..20).for_each(|_| l.step(&of(1.0), false, false, dt));
        l.step(&of(1.3), false, false, dt);
        assert!((angle(&l) - 1.3).abs() < 1e-3);
        (0..20).for_each(|_| l.step(&Things::default(), false, false, dt));
        assert!(l.place(0, (Quat::IDENTITY, Vec3::ZERO), 1.0).is_none());
    }
}
