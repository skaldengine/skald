use std::time::{Duration, Instant};

trait Clock {
    fn now(&mut self) -> Instant;
    fn sleep(&mut self, time: Duration);
}
struct Real;
impl Clock for Real {
    fn now(&mut self) -> Instant {
        Instant::now()
    }
    fn sleep(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}
pub struct Pace {
    last: Instant,
    due: Instant,
    dts: [f32; 4],
}
impl Default for Pace {
    fn default() -> Self {
        let now = Instant::now();
        Self { last: now, due: now, dts: [1.0 / 60.0; 4] }
    }
}
impl Pace {
    pub fn reset(&mut self) {
        (self.last, self.due) = (Instant::now(), Instant::now());
    }
    pub fn wait(&mut self, least: f32) -> (f32, f32) {
        self.wait_by(&mut Real, least)
    }
    fn wait_by(&mut self, clock: &mut impl Clock, least: f32) -> (f32, f32) {
        if least > 0.0 {
            let step = Duration::from_secs_f32(least);
            let now = clock.now();
            self.due = (self.due + step).max(now.checked_sub(step / 2).unwrap_or(now)).min(now + step);
            if let Some(rest) = self.due.checked_duration_since(now + Duration::from_micros(900)) {
                clock.sleep(rest);
            }
            while clock.now() < self.due {
                std::hint::spin_loop();
            }
        } else {
            self.due = clock.now();
        }
        let now = clock.now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        self.dts.rotate_left(1);
        self.dts[3] = dt.clamp(1.0 / 500.0, 1.0 / 20.0);
        (dt * 1000.0, self.dts.iter().sum::<f32>() / 4.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: f32 = 0.005;

    struct Made {
        now: Instant,
        late: Duration,
    }
    impl Clock for Made {
        fn now(&mut self) -> Instant {
            self.now += Duration::from_micros(1);
            self.now
        }
        fn sleep(&mut self, time: Duration) {
            self.now += time + self.late;
        }
    }
    fn frames(late: u64, work: impl Fn(u64) -> u64) -> Vec<f32> {
        let mut p = Pace::default();
        let mut c = Made { now: p.last, late: Duration::from_micros(late) };
        p.wait_by(&mut c, STEP);
        let one = |k| {
            c.now += Duration::from_micros(work(k));
            p.wait_by(&mut c, STEP).0
        };
        (0..40).map(one).collect()
    }
    fn mean(all: &[f32]) -> f32 {
        all.iter().sum::<f32>() / all.len() as f32
    }
    #[test]
    fn limit_is_kept_on_average() {
        let even = frames(0, |_| 2000);
        assert!(even.iter().all(|ms| (ms - 5.0).abs() < 0.02), "{even:?}");
        let late = frames(1500, |k| 1000 + k % 3 * 1000);
        assert!((mean(&late) - 5.0).abs() < 0.1, "{late:?}");
        let slow = frames(0, |_| 8000);
        assert!(slow.iter().all(|ms| (ms - 8.0).abs() < 0.02), "{slow:?}");
    }
    #[test]
    fn a_long_frame_is_not_made_up_for_by_a_rush() {
        let all = frames(0, |k| if k == 10 { 100_000 } else { 1000 });
        assert!((all[10] - 100.0).abs() < 0.02 && (all[11] - 2.5).abs() < 0.02, "{all:?}");
        assert!(all[12..].iter().all(|ms| (ms - 5.0).abs() < 0.02), "{all:?}");
    }
    #[test]
    fn the_real_clock_never_runs_ahead_of_the_limit() {
        let mut p = Pace::default();
        p.wait(STEP);
        let t = Instant::now();
        (0..40).for_each(|_| drop(p.wait(STEP)));
        let s = t.elapsed().as_secs_f32();
        assert!(s > 0.18, "{s}");
    }
}
