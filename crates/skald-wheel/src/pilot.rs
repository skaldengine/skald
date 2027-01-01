use crate::guard::Guard;
use crate::helm::{Helm, Track};
use crate::probe::{Probe, Step};
use crate::watch::{Doubt, Watch};
use crate::{Force, MOST, Raw};

pub const WEAK: f32 = 0.15;
const GENTLE: f32 = 0.1;
const FAINT: f32 = 0.025;
const TOLD: f64 = 0.1;
const REST: f64 = 0.25;
const AGAIN: f64 = 3.0;
const WAITS: f64 = 1.0;
const SETTLES: f64 = 4.0;
const TURNS: u8 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub id: String,
    pub force: Force,
    pub strength: f32,
    pub helm: Helm,
    pub flip: Option<bool>,
    pub test: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Word {
    Measured(bool),
    Turned(bool),
    Off,
}

#[derive(Clone, Debug)]
pub(crate) struct Pilot {
    id: String,
    guard: Guard,
    track: Track,
    watch: Watch,
    probe: Option<Probe>,
    doubt: Option<Doubt>,
    told: Option<Option<bool>>,
    known: Option<bool>,
    power: f32,
    lost: bool,
    turns: u8,
    seeks: Option<f64>,
    next: f64,
    pause: f64,
}
impl Default for Pilot {
    fn default() -> Self {
        Self {
            id: String::new(),
            guard: Guard::default(),
            track: Track::default(),
            watch: Watch::default(),
            probe: None,
            doubt: None,
            told: None,
            known: None,
            power: GENTLE,
            lost: false,
            turns: 0,
            seeks: None,
            next: 0.0,
            pause: 0.0,
        }
    }
}
fn torque(torque: f32) -> Force {
    Force { torque, ..Force::NONE }
}
impl Pilot {
    pub fn let_go(&mut self) {
        self.guard.let_go();
        self.watch.let_go();
        self.track.clear();
        (self.probe, self.doubt, self.seeks) = (None, None, None);
    }
    fn hear(&mut self, o: &Order) {
        if self.id != o.id {
            *self = Self { id: o.id.clone(), ..Self::default() };
        }
        if self.told != Some(o.flip) {
            self.told = Some(o.flip);
            if self.known != o.flip {
                (self.known, self.turns) = (o.flip, 0);
            }
        }
    }
    pub fn force(&mut self, now: f64, at: f64, o: &Order, raw: &Raw) -> (Force, Option<Word>) {
        self.hear(o);
        if now - at > TOLD || o.strength <= 0.0 || !o.strength.is_finite() {
            self.let_go();
            return (Force::NONE, None);
        }
        self.track.see(now, o.helm.degrees(raw));
        if let Some(p) = &mut self.probe {
            let step = p.step(now, &self.track);
            if let Step::Push(f) = step {
                return (torque(f), None);
            }
            self.probe = None;
            return (Force::NONE, self.judge(now, step, o));
        }
        if now < self.pause {
            return (Force::NONE, None);
        }
        let way = if self.known == Some(true) { -1.0 } else { 1.0 };
        if self.doubt.is_some() {
            let out = self.track.at().signum() * way;
            self.probe = Some(Probe::new(out * self.power, now, &self.track));
            return (Force::NONE, None);
        }
        if (o.test || self.known.is_none()) && now >= self.next {
            self.seek(now);
            return (Force::NONE, None);
        }
        if o.test || self.turns >= TURNS {
            return (Force::NONE, None);
        }
        self.guard.ask(at, Force { torque: o.force.torque * o.helm.rises(), ..o.force });
        let most = if self.known.is_none() { WEAK } else { MOST };
        let f = self.guard.force(now, o.strength, most, self.known == Some(true));
        self.doubt = self.watch.see(now, f.torque * way, o.helm.range * 0.5, &self.track);
        if self.doubt.is_some() {
            self.stop(now);
            return (Force::NONE, None);
        }
        (f, None)
    }
    fn stop(&mut self, now: f64) {
        self.guard.let_go();
        self.pause = now + TOLD;
    }
    fn seek(&mut self, now: f64) {
        self.guard.let_go();
        let begun = *self.seeks.get_or_insert(now);
        if self.track.still(now, REST) {
            self.probe = Some(Probe::new(self.power, now, &self.track));
            (self.seeks, self.next, self.lost) = (None, now + AGAIN, false);
        } else if now - begun > if self.lost { SETTLES } else { WAITS } {
            (self.seeks, self.next, self.lost) = (None, now + AGAIN, false);
        }
    }
    fn judge(&mut self, now: f64, step: Step, o: &Order) -> Option<Word> {
        self.stop(now);
        let doubt = self.doubt.take();
        let Step::Follows(follows) = step else {
            let held = step == Step::Held;
            if doubt.is_none() || doubt == Some(Doubt::Stop) && !held {
                self.power = if held { (self.power + FAINT).min(WEAK) } else { (self.power * 0.5).max(FAINT) };
            }
            match doubt {
                Some(d) => self.watch.unclear(now, d, o.helm.range * 0.5, self.track.at(), held),
                None if !held => (self.lost, self.next) = (true, now),
                None => {}
            }
            return None;
        };
        let old = self.known.replace(!follows);
        if old == self.known && doubt.is_some() {
            self.watch.fine(now);
            return None;
        }
        if old.is_none() || doubt.is_none() {
            self.turns = 0;
            return Some(Word::Measured(!follows));
        }
        self.turns += 1;
        self.pause = now + 2.0 * REST;
        Some(if self.turns >= TURNS { Word::Off } else { Word::Turned(!follows) })
    }
}
