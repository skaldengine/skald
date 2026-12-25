use skald_editor::{Editor, viewport::Cam};
use std::time::{Duration, Instant};

const SOON: Duration = Duration::from_millis(12);

pub type Seen = Option<(Cam, [u32; 2], u32, u32)>;

pub struct Pace {
    alive: bool,
    least: Duration,
}
impl Pace {
    pub fn new(ed: &Editor, loaded: bool, busy: u32, front: bool) -> Self {
        let fps = match (ed.play.on(), front) {
            (true, _) => 1000,
            (_, true) => ed.prefs.fps.max(10),
            _ => 8,
        };
        let alive = loaded && (busy > 0 || ed.prefs.realtime || ed.play.on());
        Self { alive, least: Duration::from_secs_f32(1.0 / fps as f32) }
    }
    pub fn due(&self, now: Instant, last: Instant) -> bool {
        self.alive && now - last >= self.least
    }
    pub fn next(&self, now: Instant, last: Instant) -> Instant {
        let soon = now + SOON;
        if self.alive { (last + self.least).min(soon) } else { soon }
    }
}
pub fn moves(ed: &Editor, busy: &mut u32, seen: &mut Seen, picking: bool) -> bool {
    let l = &ed.look;
    let shows = l.film.is_some() || l.stage.is_some();
    let film = if shows { ed.sequence.time.to_bits() } else { 0 };
    let now = Some((l.view(), l.size, l.debug, film));
    if *seen != now || l.pick.is_some() {
        *busy = (*busy).max(40);
        *seen = now;
    }
    let run = *busy > 0 || picking || ed.prefs.realtime || ed.play.on();
    *busy = busy.saturating_sub(1);
    run
}
