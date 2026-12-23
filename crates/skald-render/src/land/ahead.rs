//! Wohin eine Kamera unterwegs ist. Wer schnell fliegt oder fährt, bekommt Boden und Pflanzen schon bestellt, bevor er
//! dort ist: Dann sind sie da, wenn man sie sieht, statt vor den Augen zu entstehen.
use glam::Vec3;

/// So viele Sekunden im Voraus wird bestellt, höchstens so viele Meter
const TIME: f32 = 1.5;
const MOST: f32 = 300.0;
/// Weniger als so weit voraus lohnt es nicht: So viel Rand hat jede Stufe ohnehin
const LEAST: f32 = 6.0;
/// Schneller ist niemand unterwegs, das war ein Sprung
const JUMP: f32 = 400.0;

#[derive(Default)]
pub struct Ahead {
    last: Option<Vec3>,
    speed: Vec3,
}
impl Ahead {
    /// Einmal je Bild. `cut`: Die Kamera steht plötzlich woanders
    pub fn step(&mut self, eye: Vec3, dt: f32, cut: bool) {
        let last = self.last.replace(eye).filter(|_| !cut);
        let new = last.map(|l| (eye - l) / dt.max(1e-3)).filter(|v| v.length() < JUMP);
        // Ein Ruck der Kamera ist noch keine Reise
        self.speed = new.map_or(Vec3::ZERO, |v| self.speed + (v - self.speed) * (dt * 4.0).min(1.0));
    }
    /// Dort ist sie gleich. `None`: Sie steht oder geht nur
    pub fn point(&self) -> Option<Vec3> {
        let way = (self.speed * TIME).clamp_length_max(MOST);
        self.last.filter(|_| way.length() > LEAST).map(|l| l + way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_is_fast_is_expected() {
        let run = |speed: f32| {
            let mut a = Ahead::default();
            (0..120).for_each(|k| a.step(Vec3::X * speed * k as f32 / 60.0, 1.0 / 60.0, false));
            a
        };
        assert!(run(2.0).point().is_none(), "walking");
        let mut fast = run(60.0);
        let x = fast.point().unwrap().x;
        assert!((195.0..=209.0).contains(&x), "{x}");
        assert!(run(399.0).point().unwrap().x < 1200.0);
        fast.step(Vec3::ZERO, 1.0 / 60.0, true);
        assert!(fast.point().is_none(), "after a cut nobody is on the way");
        let mut far = run(60.0);
        far.step(Vec3::X * 5000.0, 1.0 / 60.0, false);
        assert!(far.point().is_none(), "nor after a jump");
    }
}
