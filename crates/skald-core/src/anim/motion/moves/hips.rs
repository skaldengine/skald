//! Hüfte und Beine in Laufrichtung drehen, während der Oberkörper nach vorn schaut. So läuft eine Figur schnell um einen
//! Gegner herum, auch wenn nur Laufen geradeaus aufgenommen ist.
use super::when::Facts;
use crate::anim::motion::{Drive, Limb, Playing, PoseSource, Reach, Report, SoleState};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Spot};

/// Darunter steht die Figur, m/s
const STILL: f32 = 0.35;
/// Sekunden, bis die halbe Drehung geschafft ist
const HALF: f32 = 0.07;

#[derive(Clone)]
pub struct Hips {
    inner: Box<dyn PoseSource>,
    /// Größte Drehung, Bogenmaß
    most: f32,
    yaw: f32,
}
impl Hips {
    pub fn new(inner: Box<dyn PoseSource>, most: f32) -> Self {
        Self { inner, most: most.to_radians(), yaw: 0.0 }
    }
    /// Gewünschte Drehung für eine Geschwindigkeit. Wer rückwärts geht, dreht sich nicht um
    fn goal(&self, v: Vec3) -> f32 {
        if v.length() < STILL {
            return 0.0;
        }
        let a = (-v.x).atan2(-v.z);
        let back = ((a.abs().to_degrees() - 115.0) / 30.0).clamp(0.0, 1.0);
        a.clamp(-self.most, self.most) * (1.0 - back)
    }
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }
}
impl PoseSource for Hips {
    fn step(&mut self, d: &Drive) -> Spot {
        let was = self.yaw;
        let goal = self.goal(if d.want.length() > STILL { d.want } else { d.vel });
        self.yaw += (goal - self.yaw) * (1.0 - (-d.dt * std::f32::consts::LN_2 / HALF).exp());
        let back = self.turn().inverse();
        let way = self.inner.step(&Drive {
            vel: back * d.vel,
            want: back * d.want,
            turn: d.turn + if d.dt > 1e-5 { (self.yaw - was) / d.dt } else { 0.0 },
            drift: Spot { pos: back * d.drift.pos, ..d.drift },
            ..*d
        });
        Spot { pos: self.turn() * way.pos, ..way }
    }
    fn pose(&self, out: &mut BonePose) {
        self.inner.pose(out);
        out.root = self.turn() * out.root;
        out.rot[H::HIPS] = (self.turn() * out.rot[H::HIPS]).normalize();
    }
    fn cut(&self) -> Option<f32> {
        self.inner.cut()
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        Some(self.inner.feet()?.map(|s| SoleState { land: self.turn() * s.land, ..s }))
    }
    fn goals(&self) -> &[(Limb, Reach)] {
        self.inner.goals()
    }
    fn may_drift(&self) -> bool {
        self.inner.may_drift()
    }
    fn grip(&self) -> f32 {
        self.inner.grip()
    }
    fn resting(&self) -> bool {
        self.inner.resting()
    }
    fn done(&self) -> bool {
        self.inner.done()
    }
    fn aim_at(&mut self, f: &Facts) {
        self.inner.aim_at(f);
    }
    fn report(&self) -> Report {
        self.inner.report()
    }
    fn phase(&self) -> Option<f32> {
        self.inner.phase()
    }
    fn set_phase(&mut self, p: f32) {
        self.inner.set_phase(p);
    }
    fn pick_up(&mut self, a: &BonePose, b: &BonePose, way: Spot, dt: f32) {
        self.inner.pick_up(a, b, way, dt);
    }
    fn playing(&self) -> Option<Playing<'_>> {
        self.inner.playing()
    }
    fn alone(&self) -> bool {
        self.inner.alone() && self.yaw.abs() < 0.1
    }
    fn explain(&self) -> serde_json::Value {
        let mut j = self.inner.explain();
        j["hips"] = serde_json::json!(self.yaw.to_degrees().round());
        j
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Läuft, wie man es ihm sagt
    #[derive(Clone)]
    struct Echo(Vec3);
    impl PoseSource for Echo {
        fn step(&mut self, d: &Drive) -> Spot {
            self.0 = d.vel;
            Spot { pos: d.vel * d.dt, yaw: 0.0 }
        }
        fn pose(&self, _: &mut BonePose) {}
    }
    #[test]
    fn hips_follow_the_way_and_the_way_stays() {
        let mut h = Hips::new(Box::new(Echo(Vec3::ZERO)), 90.0);
        let left = Vec3::new(-4.0, 0.0, 0.0);
        let d = Drive { dt: 0.016, vel: left, want: left, ..Default::default() };
        let way = (0..90).map(|_| h.step(&d)).last().unwrap();
        assert!((h.yaw.to_degrees() - 90.0).abs() < 1.0);
        assert!(way.pos.distance(left * 0.016) < 1e-3, "{:?}", way.pos);
        assert_eq!(h.goal(Vec3::new(0.0, 0.0, 3.0)), 0.0);
    }
}
