//! Läufer schieben lose Körper vor sich her. Sie selbst bleiben genau davor stehen, siehe `mover.rs`, und merken sich,
//! was sie aufhielt. Der Körper bekommt dafür Tempo, so viel ihre Kraft in diesem Schritt hergibt.
use super::{Space, g, v};
use crate::{mover::Mover, solid::Solid};
use glam::Vec2;

impl Mover {
    /// Etwas hält ihn auf dieser Achse auf. Geht es selbst in seine Richtung, geht er so schnell mit
    pub(crate) fn lean(&mut self, axis: usize, s: &Solid, by: Vec2) {
        self.against[axis] = (s.owner, self.vel[axis]);
        self.vel[axis] *= (s.drift[axis] / by[axis]).clamp(0.0, 1.0);
    }
}
impl Space {
    /// Jemand lehnt sich dagegen und will mit `vel` weiter. `most`: Kraft mal Zeit
    pub fn press(&mut self, id: u32, vel: Vec2, most: f32) {
        let body = self.all.get(&id).filter(|o| o.loose).and_then(|o| self.w.bodies.get_mut(o.body));
        let (Some(b), Some(dir)) = (body, vel.try_normalize()) else { return };
        let old = g(b.linvel());
        let more = (vel.length() - old.dot(dir)).min(most / b.mass().max(1e-3));
        if more > 0.0 {
            b.set_linvel(v(old + dir * more), true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BodyDesc, solid::Solids};
    const DT: f32 = 1.0 / 60.0;
    /// Zwei Sekunden lang gegen eine Kiste gehen. Zurück kommt, wo beide am Ende stehen
    fn walk(mass: f32, force: f32) -> (f32, f32) {
        let (mut s, mut all) = (Space::new(0.0), Solids::default());
        let crate_ = BodyDesc { mass, drag: 3.0, offset: Some([0.0; 2]), ..Default::default() };
        s.add(3, &crate_, Vec2::X * 2.0, 0.0, Vec2::ONE, true);
        let mut m = Mover { top_down: true, ..Mover::new(Vec2::splat(0.3)) };
        let (mut at, mut there) = (Vec2::ZERO, 2.0);
        for _ in 0..120 {
            m.vel.x = (m.vel.x + 45.0 * DT).min(4.0);
            all.live = s.boxes(DT).collect();
            at = m.step(&all, at, 1, DT);
            if m.against[0].0 == 3 {
                s.press(3, Vec2::X * m.against[0].1, force * DT);
            }
            s.step(DT, |_, p, _| there = p.x);
            assert!(at.x + 0.3 < there - 0.5 + 0.08, "inside the crate: {at} {there}");
        }
        (at.x, there)
    }
    #[test]
    fn a_light_crate_goes_along_and_a_heavy_one_hardly() {
        let (at, there) = walk(3.0, 200.0);
        assert!(at > 4.0 && there > 5.0 && there < 9.0, "{at} {there}");
        let (_, heavy) = walk(2000.0, 200.0);
        assert!(heavy < 2.2, "{heavy}");
        let (_, wall) = walk(3.0, 0.0);
        assert!((wall - 2.0).abs() < 0.05, "{wall}");
    }
}
