//! Eine Haltung: wo Hüfte, Hände, Klinge und Füße sind. Zwei Haltungen lassen sich überblenden.
use super::math::{FWD, arc, mix, slerp_dir};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hips: Vec3,
    pub hips_r: Quat,
    pub spine: Quat,
    pub chest: Quat,
    pub head: Quat,
    /// Links, rechts. Positionen relativ zur Mitte zwischen den Schultern.
    pub hand: [Vec3; 2],
    /// Richtung, in die ein gehaltener Stab zeigt (Daumenseite)
    pub blade: [Vec3; 2],
    pub roll: [f32; 2],
    /// Ellenbogen anheben, Grad
    pub elbow: [f32; 2],
    pub foot: [Vec3; 2],
    pub foot_yaw: [f32; 2],
    pub knee: [f32; 2],
    pub grip: [f32; 2],
    /// Linke Hand liegt mit an der Waffe (0..1)
    pub two: f32,
    /// Füße folgen genau der Pose, ohne eigenen Nachstellschritt (0..1)
    pub exact: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            hips: Vec3::ZERO,
            hips_r: Quat::IDENTITY,
            spine: Quat::IDENTITY,
            chest: Quat::IDENTITY,
            head: Quat::IDENTITY,
            hand: [Vec3::new(-0.26, -0.56, -0.04), Vec3::new(0.26, -0.56, -0.04)],
            blade: [FWD, FWD],
            roll: [0.0; 2],
            elbow: [0.0; 2],
            foot: [Vec3::new(-0.11, 0.0, 0.0), Vec3::new(0.11, 0.0, 0.0)],
            foot_yaw: [8.0, -8.0],
            knee: [0.0; 2],
            grip: [0.35, 0.35],
            two: 0.0,
            exact: 0.0,
        }
    }
}
impl Pose {
    pub fn lerp(&self, b: &Pose, t: f32) -> Pose {
        self.lerp2(b, t, t)
    }
    /// Unter- und Oberkörper getrennt überblenden
    pub fn lerp2(&self, b: &Pose, low: f32, up: f32) -> Pose {
        let a = self;
        let p = |f: fn(&Pose) -> [f32; 2], t: f32| [mix(f(a)[0], f(b)[0], t), mix(f(a)[1], f(b)[1], t)];
        Pose {
            hips: a.hips.lerp(b.hips, low),
            hips_r: a.hips_r.slerp(b.hips_r, low),
            spine: a.spine.slerp(b.spine, up),
            chest: a.chest.slerp(b.chest, up),
            head: a.head.slerp(b.head, up),
            hand: [0, 1].map(|i| arc(a.hand[i], b.hand[i], up)),
            blade: [0, 1].map(|i| slerp_dir(a.blade[i], b.blade[i], up)),
            roll: p(|q| q.roll, up),
            elbow: p(|q| q.elbow, up),
            foot: [0, 1].map(|i| a.foot[i].lerp(b.foot[i], low)),
            foot_yaw: p(|q| q.foot_yaw, low),
            knee: p(|q| q.knee, low),
            grip: p(|q| q.grip, up),
            two: mix(a.two, b.two, up),
            exact: mix(a.exact, b.exact, low),
        }
    }
    /// Links und rechts vertauscht
    pub fn mirrored(&self) -> Pose {
        let v = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
        let q = |q: Quat| Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        let swap = |a: [f32; 2], k: f32| [a[1] * k, a[0] * k];
        Pose {
            hips: v(self.hips),
            hips_r: q(self.hips_r),
            spine: q(self.spine),
            chest: q(self.chest),
            head: q(self.head),
            hand: [v(self.hand[1]), v(self.hand[0])],
            blade: [v(self.blade[1]), v(self.blade[0])],
            roll: swap(self.roll, -1.0),
            elbow: swap(self.elbow, 1.0),
            foot: [v(self.foot[1]), v(self.foot[0])],
            foot_yaw: swap(self.foot_yaw, -1.0),
            knee: swap(self.knee, 1.0),
            grip: swap(self.grip, 1.0),
            ..*self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_mirrored_pose_swaps_its_sides() {
        let p = Pose {
            chest: Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.2),
            hand: [Vec3::new(-0.4, 0.1, -0.3), Vec3::new(0.2, -0.5, 0.0)],
            knee: [5.0, 0.0],
            ..Pose::default()
        };
        let m = p.mirrored();
        assert_eq!((m.hand[1], m.knee, m.foot_yaw), (Vec3::new(0.4, 0.1, -0.3), [0.0, 5.0], [8.0, -8.0]));
        // Wohin die Brust schaut, ist gespiegelt, und zweimal gespiegelt ist wie vorher
        let (a, b) = (p.chest * FWD, m.chest * FWD);
        assert!((a * Vec3::new(-1.0, 1.0, 1.0)).distance(b) < 1e-5, "{a} {b}");
        assert!(m.mirrored().chest.dot(p.chest) > 0.9999 && m.mirrored().hand == p.hand);
    }
}
