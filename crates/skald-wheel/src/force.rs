pub const PLAYERS: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Force {
    pub torque: f32,
    pub damper: f32,
    pub shake: f32,
    pub shake_hz: f32,
}
impl Force {
    pub const NONE: Self = Self { torque: 0.0, damper: 0.0, shake: 0.0, shake_hz: 0.0 };
    pub fn safe(self) -> Self {
        let fit = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { 0.0 };
        Self {
            torque: fit(self.torque, -1.0, 1.0),
            damper: fit(self.damper, 0.0, 1.0),
            shake: fit(self.shake, 0.0, 1.0),
            shake_hz: fit(self.shake_hz, 0.0, 200.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_force_stays_within_its_limits() {
        let wild = Force { torque: -7.0, damper: f32::NAN, shake: 3.0, shake_hz: f32::INFINITY };
        assert_eq!(wild.safe(), Force { torque: -1.0, damper: 0.0, shake: 1.0, shake_hz: 0.0 });
        let calm = Force { torque: 0.25, damper: 0.5, shake: 0.1, shake_hz: 40.0 };
        assert_eq!((calm.safe(), Force::NONE.safe()), (calm, Force::default()));
    }
}
