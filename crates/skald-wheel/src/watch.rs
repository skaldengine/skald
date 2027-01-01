use crate::helm::Track;

const FELT: f32 = 0.05;
const QUICK: f32 = 60.0;
const LONG: f64 = 0.3;
const SPAN: f64 = 0.04;
const BEFORE: f64 = 0.15;
const END: f32 = 0.96;
const FREE: f32 = 0.9;
const MOST: f64 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Doubt {
    Runs,
    Stop,
}

#[derive(Clone, Copy, Debug)]
struct Calm {
    until: f64,
    next: f64,
}
impl Calm {
    fn longer(&mut self, now: f64) {
        (self.until, self.next) = (now + self.next, (self.next * 2.0).min(MOST));
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Watch {
    runs: Option<f64>,
    stop: Option<f64>,
    asked: bool,
    calm: [Calm; 2],
}
impl Default for Watch {
    fn default() -> Self {
        let calm = |next: f64| Calm { until: 0.0, next };
        Self { runs: None, stop: None, asked: false, calm: [calm(5.0), calm(10.0)] }
    }
}
impl Watch {
    pub fn let_go(&mut self) {
        (self.runs, self.stop) = (None, None);
    }
    pub fn see(&mut self, now: f64, push: f32, half: f32, t: &Track) -> Option<Doubt> {
        if !t.clean(now) {
            return None;
        }
        let (at, v) = (t.at(), t.speed(now - SPAN, now));
        let home = push * at < 0.0 && push.abs() >= FELT;
        let runs = home && v * at > 0.0 && v.abs() >= QUICK;
        self.runs = runs.then(|| self.runs.unwrap_or(now));
        self.asked &= at.abs() >= half * FREE;
        let stop = home && at.abs() >= half * END && !self.asked;
        self.stop = stop.then(|| self.stop.unwrap_or(now));
        let long = |since: Option<f64>, k: usize| since.is_some_and(|s| now - s >= LONG) && now >= self.calm[k].until;
        let before = t.speed(now - BEFORE - SPAN, now - BEFORE).abs();
        let doubt = if long(self.stop, 1) {
            Doubt::Stop
        } else if long(self.runs, 0) && v.abs() >= before * 0.9 {
            Doubt::Runs
        } else {
            return None;
        };
        self.asked = doubt == Doubt::Stop;
        self.let_go();
        Some(doubt)
    }
    pub fn fine(&mut self, now: f64) {
        self.calm.iter_mut().for_each(|c| c.until = now + MOST);
    }
    pub fn unclear(&mut self, now: f64, doubt: Doubt, half: f32, at: f32, held: bool) {
        match doubt {
            Doubt::Runs if at.abs() < half * END => self.calm[0].longer(now),
            Doubt::Stop if held => self.calm[1].longer(now),
            Doubt::Stop => self.asked = false,
            Doubt::Runs => {}
        }
    }
}
