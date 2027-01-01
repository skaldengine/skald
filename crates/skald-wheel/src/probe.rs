use crate::helm::Track;

const LONG: f64 = 0.2;
const SHORT: f64 = 0.1;
const FAR: f32 = 6.0;
const FAST: f32 = 10.0;
const MOVED: f32 = 0.5;
const WILD_FAR: f32 = 30.0;
const WILD_FAST: f32 = 400.0;
const SPAN: f64 = 0.04;
const RISE: f64 = 0.02;
const PARTS: usize = 4;
const EDGE: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Push(f32),
    Follows(bool),
    Held,
    Faint,
    Lost,
    Wild,
}

#[derive(Clone, Debug)]
pub(crate) struct Probe {
    push: f32,
    part: usize,
    long: f64,
    begun: f64,
    from: f32,
    speed: f32,
    moved: f32,
    follows: Option<bool>,
    pub holed: bool,
}
impl Probe {
    pub fn new(push: f32, now: f64, t: &Track) -> Self {
        let (from, speed) = (t.at(), t.speed(now - SPAN, now));
        Self { push, part: 0, long: LONG, begun: now, from, speed, moved: 0.0, follows: None, holed: false }
    }
    pub fn step(&mut self, now: f64, t: &Track) -> Step {
        let (d, way) = (now - self.begun, if self.part.is_multiple_of(2) { 1.0 } else { -1.0 });
        let off = (t.at() - self.from - self.speed * d as f32).abs();
        self.holed |= t.holed(self.begun);
        let faster = (t.speed(now - RISE, now) - self.speed).abs();
        if off >= WILD_FAR || d >= RISE && t.clean(now) && faster >= WILD_FAST {
            return Step::Wild;
        }
        self.moved = self.moved.max((t.at() - self.from).abs());
        let far = self.part == 0 && d >= SHORT && off >= FAR;
        if d < self.long - EDGE && !far {
            return Step::Push(self.push * way * (d / RISE).min(1.0) as f32);
        }
        if self.part == 0 {
            self.long = d.min(LONG);
        }
        let gain = (t.speed(now - SPAN.min(d * 0.5), now) - self.speed) * way * self.push.signum();
        let follows = gain > 0.0;
        if gain.abs() < FAST || self.follows.is_some_and(|f| f != follows) {
            return match self.part {
                _ if self.long < LONG - EDGE => Step::Wild,
                0 if self.moved < MOVED => Step::Held,
                0 => Step::Faint,
                _ => Step::Lost,
            };
        }
        (self.follows, self.part) = (Some(follows), self.part + 1);
        if self.part == PARTS {
            return Step::Follows(follows);
        }
        (self.begun, self.from, self.speed) = (now, t.at(), t.speed(now - SPAN, now));
        Step::Push(0.0)
    }
}
