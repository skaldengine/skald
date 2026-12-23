//! Die Uhr: feste Schritte, Tage, Jahre, Tempo. Schneller heißt mehr Schritte, nie längere.
use crate::{desc::TimeDesc, rule::Now};

#[derive(Clone, Debug)]
pub struct Clock {
    pub desc: TimeDesc,
    pub tick: u32,
    pub speed: f32,
    pub paused: bool,
    /// Spielzeit, die noch keinen ganzen Schritt ergibt
    left: f32,
    /// Das letzte Bild wollte mehr Schritte, als erlaubt sind
    pub behind: bool,
}
impl Clock {
    pub fn new(desc: TimeDesc) -> Self {
        Self { desc, tick: 0, speed: 1.0, paused: false, left: 0.0, behind: false }
    }
    pub fn per_day(&self) -> u32 {
        (self.desc.day / self.desc.tick).round() as u32
    }
    pub fn per_hour(&self) -> f32 {
        self.per_day() as f32 / 24.0
    }
    pub fn ticks(&self, hours: f32) -> u32 {
        (hours * self.per_hour()).round() as u32
    }
    /// Schritte seit Mitternacht des ersten Tages
    fn total(&self, tick: u32) -> u64 {
        tick as u64 + (self.desc.hour * self.per_hour()).round() as u64
    }
    pub fn hour_at(&self, tick: u32) -> f32 {
        (self.total(tick) % self.per_day() as u64) as f32 / self.per_hour()
    }
    #[inline]
    pub fn hour(&self) -> f32 {
        self.hour_at(self.tick)
    }
    /// Mit Bruchteil, der erste Tag ist 0
    pub fn day(&self) -> f32 {
        (self.total(self.tick) as f64 / self.per_day() as f64) as f32
    }
    #[inline]
    pub fn now(&self) -> Now {
        let day = self.day();
        Now {
            tick: self.tick,
            time: self.tick as f32 * self.desc.tick,
            day: day.floor(),
            hour: self.hour(),
            year: (day / self.desc.year).floor(),
        }
    }
    /// So viele Schritte gehören in ein Bild von `dt` Sekunden
    pub fn due(&mut self, dt: f32) -> u32 {
        if self.paused {
            self.behind = false;
            return 0;
        }
        self.left += dt * self.speed.max(0.0);
        let n = (self.left / self.desc.tick).floor();
        self.left -= n * self.desc.tick;
        self.behind = n > self.desc.most as f32;
        (n as u32).min(self.desc.most)
    }
    /// Anteil am nächsten Schritt, 0 bis 1: So weit ist das Bild zwischen zwei Schritten
    #[inline]
    pub fn part(&self) -> f32 {
        (self.left / self.desc.tick).clamp(0.0, 1.0)
    }
    pub(crate) fn state(&self) -> [f32; 3] {
        [self.speed, self.paused as u32 as f32, self.left]
    }
    pub(crate) fn restore(&mut self, tick: u32, s: [f32; 3]) {
        (self.tick, self.speed, self.paused, self.left) = (tick, s[0], s[1] != 0.0, s[2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faster_is_more_steps() {
        let mut c = Clock::new(TimeDesc::default());
        let n: u32 = (0..600).map(|_| c.due(1.0 / 60.0)).sum();
        assert!((39..=40).contains(&n), "{n}");
        c.speed = 10.0;
        let n: u32 = (0..600).map(|_| c.due(1.0 / 60.0)).sum();
        assert!((399..=401).contains(&n), "{n}");
        assert!(!c.behind);
        c.speed = 1000.0;
        assert_eq!((c.due(0.1), c.behind), (64, true));
    }
    #[test]
    fn hours_and_days() {
        let mut c = Clock::new(TimeDesc::default());
        assert_eq!((c.hour(), c.now().day), (6.0, 0.0));
        c.tick = c.ticks(20.0);
        assert!((c.hour() - 2.0).abs() < 1e-3 && c.now().day == 1.0);
    }
}
