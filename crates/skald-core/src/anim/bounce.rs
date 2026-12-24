//! Was ein Reiter von seinem Tier spürt und wie sein Körper nachgibt: Tritt, Bremsen, Bögen, Sprünge, Wasser und Luft.
use super::{
    beast::Tact,
    math::{damp, mix},
    wheel::Hands,
};

/// Welche Hände die Zügel halten, während eine Bewegung den Oberkörper führt
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reins {
    /// Beide, aber die Bewegung geht vor
    #[default]
    Both,
    /// Die linke bleibt daran, die rechte ist frei für die Waffe
    Left,
    /// Sie liegen auf dem Hals: beide Hände sind frei, etwa für einen Bogen
    None,
}
/// Nachfedern: Höhe über dem Sattel und ihr Tempo, dazu geglättet, was das Tier tut
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bounce {
    pub y: f32,
    pub v: f32,
    pub ready: bool,
    pub trot: f32,
    pub gallop: f32,
    /// Beschleunigung, Bogen in m/s² nach links, Sprung, Schwimmen und Fliegen 0..1
    pub pull: f32,
    pub arc: f32,
    pub leap: f32,
    pub swim: f32,
    pub fly: f32,
    pub hands: Hands,
}
impl Bounce {
    pub fn feel(&mut self, t: &Tact, speed: f32, dt: f32) {
        let on = |b: bool| b as u32 as f32;
        for (x, to, rate) in [
            (&mut self.trot, t.trot, 4.0),
            (&mut self.gallop, t.gallop, 3.0),
            (&mut self.pull, t.pull.clamp(-9.0, 9.0), 5.0),
            (&mut self.arc, (t.spin.to_radians() * speed).clamp(-9.0, 9.0), 4.0),
            (&mut self.leap, on(t.leaps), 11.0),
            (&mut self.swim, on(t.swims), 3.0),
            (&mut self.fly, on(t.flies), 3.0),
        ] {
            *x += (to - *x) * damp(rate, dt);
        }
    }
    /// Wie weit er sich vorbeugt, Grad: im Anreiten vor, beim Bremsen zurück, im Sprung erst vor und dann zurück
    pub fn fold(&self, rise: f32) -> f32 {
        let leap = mix(-15.0, 26.0, ((rise + 2.0) / 4.5).clamp(0.0, 1.0)) * self.leap;
        let ride = 9.0 + 7.0 * self.trot + 22.0 * self.gallop + (self.pull * 2.0).clamp(-17.0, 8.0);
        ride + leap + 6.0 * self.swim + 16.0 * self.fly
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn after(t: Tact, speed: f32, secs: f32) -> Bounce {
        let mut b = Bounce::default();
        (0..(secs * 60.0) as usize).for_each(|_| b.feel(&t, speed, 1.0 / 60.0));
        b
    }
    #[test]
    fn he_leans_back_when_it_brakes_and_forward_when_it_jumps() {
        let rest = Bounce::default().fold(0.0);
        assert!(after(Tact { pull: -7.0, ..Tact::default() }, 6.0, 1.0).fold(0.0) < rest - 8.0);
        let leap = after(Tact { leaps: true, rise: 4.0, ..Tact::default() }, 6.0, 0.4);
        assert!(leap.fold(4.0) > rest + 18.0 && leap.fold(-4.0) < rest - 8.0);
    }
    #[test]
    fn a_curve_pulls_harder_the_faster_it_goes() {
        let bend = |v| after(Tact { spin: 60.0, ..Tact::default() }, v, 1.0).arc;
        assert!(bend(2.0) > 1.5 && bend(6.0) > 2.5 * bend(2.0) && bend(40.0) <= 9.0);
    }
}
