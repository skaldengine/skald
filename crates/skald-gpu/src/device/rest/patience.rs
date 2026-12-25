const SECOND: i64 = 1_000_000;
const LIMIT: usize = 5;
const WINDOW: i64 = 10 * SECOND;
const SETTLE: i64 = SECOND / 4;
const SHORTEST: i64 = 60 * SECOND;
const LONGEST: i64 = 16 * SHORTEST;
const CALM: i64 = 5 * SHORTEST;

#[derive(Default)]
pub struct Patience {
    late: Vec<i64>,
    until: i64,
    pause: i64,
}
impl Patience {
    pub fn is_paused(&self, now: i64) -> bool {
        now < self.until
    }
    pub fn late(&mut self, now: i64) -> Option<i64> {
        if self.is_paused(now) || self.late.last().is_some_and(|t| now - t < SETTLE) {
            return None;
        }
        self.late.retain(|t| now - t < WINDOW);
        self.late.push(now);
        if self.late.len() < LIMIT {
            return None;
        }
        self.late.clear();
        let again = self.pause > 0 && now - self.until < self.pause.max(CALM);
        self.pause = if again { (self.pause * 2).min(LONGEST) } else { SHORTEST };
        self.until = now + self.pause;
        Some(self.pause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pauses(every: i64, seconds: i64) -> Vec<i64> {
        let mut p = Patience::default();
        (0..seconds * SECOND / every).filter_map(|k| p.late(k * every)).map(|t| t / SECOND).collect()
    }
    #[test]
    fn a_few_late_frames_are_forgiven() {
        assert!(pauses(3 * SECOND, 3600).is_empty());
    }
    #[test]
    fn one_burst_counts_once() {
        let mut p = Patience::default();
        assert!((0..15).all(|k| p.late(k * 16_667).is_none()));
        assert_eq!(p.late.len(), 1);
    }
    #[test]
    fn steady_trouble_ends_in_longer_and_longer_pauses() {
        assert_eq!(pauses(SECOND, 3600), [60, 120, 240, 480, 960, 960, 960]);
    }
    #[test]
    fn a_calm_time_makes_the_next_pause_short_again() {
        let mut p = Patience::default();
        let burst = |p: &mut Patience, at: i64| (0..5).filter_map(|k| p.late(at + k * SECOND)).last();
        assert_eq!(burst(&mut p, 0), Some(SHORTEST));
        assert!(p.is_paused(63 * SECOND) && !p.is_paused(65 * SECOND));
        assert_eq!(burst(&mut p, 70 * SECOND), Some(2 * SHORTEST));
        assert_eq!(burst(&mut p, 1000 * SECOND), Some(SHORTEST));
    }
}
