use crate::Force;

pub const MOST: f32 = 0.7;
pub const RUNS: f64 = 0.2;
const TOLD: f64 = 0.1;
const SOFT: f64 = 0.5;
const QUICK: f32 = 15.0;

#[derive(Clone, Debug, Default)]
pub(crate) struct Guard {
    want: Force,
    told: Option<f64>,
    since: f64,
    last: f64,
    torque: f32,
}
impl Guard {
    pub fn ask(&mut self, now: f64, want: Force) {
        if self.told.is_none() {
            (self.since, self.last, self.torque) = (now, now, 0.0);
        }
        (self.want, self.told) = (want.safe(), Some(now));
    }
    pub fn let_go(&mut self) {
        (self.told, self.torque) = (None, 0.0);
    }
    pub fn force(&mut self, now: f64, strength: f32, most: f32, flip: bool) -> Force {
        let top = most.min(MOST);
        let power = if strength.is_finite() { (strength.clamp(0.0, 1.0) * MOST).min(top) } else { 0.0 };
        if self.told.is_none_or(|t| now - t > TOLD) || power == 0.0 {
            self.let_go();
            return Force::NONE;
        }
        let soft = ((now - self.since) / SOFT).clamp(0.0, 1.0) as f32;
        let step = ((now - self.last).clamp(0.0, 0.1) as f32) * QUICK;
        self.last = now;
        self.torque += (self.want.torque - self.torque).clamp(-step, step);
        let k = power * soft;
        let torque = self.torque * k * if flip { -1.0 } else { 1.0 };
        let shake = (self.want.shake * k).min(top - torque.abs()).max(0.0);
        Force { torque, damper: self.want.damper * k, shake, shake_hz: self.want.shake_hz }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FULL: Force = Force { torque: 1.0, damper: 1.0, shake: 1.0, shake_hz: 30.0 };
    fn run(g: &mut Guard, from: f64, secs: f64, strength: f32) -> Force {
        let mut out = Force::NONE;
        for k in 0..=(secs * 100.0) as usize {
            let now = from + k as f64 * 0.01;
            g.ask(now, FULL);
            out = g.force(now, strength, MOST, false);
        }
        out
    }
    #[test]
    fn a_force_begins_softly_and_has_a_limit() {
        let mut g = Guard::default();
        g.ask(5.0, FULL);
        assert_eq!(g.force(5.0, 1.0, MOST, false).torque, 0.0);
        let early = run(&mut g, 5.01, 0.1, 1.0);
        assert!(early.torque > 0.0 && early.torque < 0.2, "{early:?}");
        let late = run(&mut g, 5.12, 1.0, 50.0);
        assert!(late.torque + late.shake <= MOST + 1e-5 && late.torque > MOST - 1e-3, "{late:?}");
        assert!(late.damper <= MOST);
    }
    #[test]
    fn strength_zero_is_silence() {
        for off in [0.0, -1.0, f32::NAN] {
            assert_eq!(run(&mut Guard::default(), 0.0, 1.0, off), Force::NONE);
        }
    }
    #[test]
    fn nobody_asking_lets_go_and_begins_softly_again() {
        let mut g = Guard::default();
        run(&mut g, 0.0, 1.0, 1.0);
        assert!(g.force(1.05, 1.0, MOST, false).torque > 0.5);
        assert_eq!(g.force(1.2, 1.0, MOST, false), Force::NONE);
        g.ask(1.21, FULL);
        assert!(g.force(1.22, 1.0, MOST, false).torque < 0.05);
        g.let_go();
        assert_eq!(g.force(1.23, 1.0, MOST, false), Force::NONE);
    }
    #[test]
    fn a_blow_does_not_arrive_at_once() {
        let mut g = Guard::default();
        run(&mut g, 0.0, 1.0, 1.0);
        g.ask(1.01, Force { torque: -1.0, ..Force::NONE });
        assert!(g.force(1.01, 1.0, MOST, false).torque > 0.3);
        assert!(g.force(1.02, 1.0, MOST, true).torque < 0.0);
    }
    #[test]
    fn a_lower_limit_holds_for_everything_together() {
        let mut g = Guard::default();
        g.ask(0.0, FULL);
        for k in 1..200 {
            let now = k as f64 * 0.01;
            g.ask(now, FULL);
            let f = g.force(now, 1.0, 0.15, true);
            assert!(f.torque.abs() + f.shake <= 0.15 + 1e-5 && f.damper <= 0.15 + 1e-5, "{f:?}");
        }
    }
}
