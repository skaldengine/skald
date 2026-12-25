use skald_editor::{Editor, wake};
use std::{
    mem::replace,
    time::{Duration, Instant},
};

const SOON: Duration = Duration::from_millis(12);
const CALM: Duration = Duration::from_secs(1);
pub const GLANCE: Duration = Duration::from_millis(50);

pub type Seen = Option<u64>;

#[derive(Default)]
pub struct Watch(bool);
impl Watch {
    pub fn news(&mut self, waits: bool) -> bool {
        replace(&mut self.0, waits) | waits | wake::news()
    }
}

pub struct Pace {
    alive: bool,
    waits: bool,
    least: Duration,
}
impl Pace {
    pub fn new(ed: &Editor, loaded: bool, busy: u32, front: bool, waits: bool) -> Self {
        let runs = ed.play.runs();
        let fps = match (runs, front) {
            (true, true) => 1000,
            (_, true) => ed.prefs.fps.max(10),
            _ => 8,
        };
        let alive = loaded && (busy > 0 || runs || front && ed.breathes());
        Self { alive, waits, least: Duration::from_secs_f32(1.0 / fps as f32) }
    }
    pub fn due(&self, now: Instant, last: Instant) -> bool {
        self.alive && now - last >= self.least
    }
    pub fn next(&self, now: Instant, last: Instant, due: Instant) -> Instant {
        let soon = self.waits || now == last;
        let look = now + if soon { SOON } else { CALM };
        let scene = if self.alive { last + self.least } else { look };
        look.min(scene).min(due)
    }
}
pub fn moves(ed: &Editor, busy: &mut u32, seen: &mut Seen, picking: bool) -> bool {
    let now = Some(ed.scene_key());
    if *seen != now || ed.look.pick.is_some() {
        *busy = (*busy).max(40);
        *seen = now;
    }
    let run = *busy > 0 || picking || ed.breathes() || ed.play.runs();
    *busy = busy.saturating_sub(1);
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pace(alive: bool, waits: bool) -> Pace {
        Pace { alive, waits, least: Duration::from_millis(16) }
    }
    #[test]
    fn at_rest_the_editor_sleeps_until_something_is_due() {
        let last = Instant::now();
        let (now, later) = (last + CALM, last + CALM * 100);
        assert_eq!(pace(false, false).next(now, last, later), now + CALM);
        assert_eq!(pace(false, false).next(now, last, now + SOON * 2), now + SOON * 2);
        assert_eq!(pace(false, false).next(last, last, later), last + SOON);
        assert_eq!(pace(false, true).next(now, last, later), now + SOON);
        assert!(!pace(false, true).due(now, last));
    }
    #[test]
    fn what_moves_is_drawn_in_its_beat() {
        let last = Instant::now();
        assert!(pace(true, false).due(last + SOON * 2, last) && !pace(true, false).due(last + SOON, last));
        assert_eq!(pace(true, false).next(last + SOON, last, last + CALM), last + Duration::from_millis(16));
    }
    #[test]
    fn what_was_waited_for_is_shown_once_more() {
        let mut watch = Watch(false);
        wake::news();
        assert!(watch.news(true) && watch.news(false));
    }
}
