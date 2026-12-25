use skald_profile::{By, Frame, KEEP, Kept, Recording, Row, Tape, after, rows};

const LIVE: usize = 60;
const FAST: f32 = 1000.0 / 60.0;
const CALM: f32 = 1000.0 / 30.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Source {
    #[default]
    Now,
    Last,
    File(String),
}
impl Source {
    pub fn title(&self) -> &str {
        match self {
            Source::Now => "Now",
            Source::Last => "Last play",
            Source::File(n) => n,
        }
    }
}
pub struct Was {
    pub name: String,
    pub rows: Vec<Row>,
    pub times: Vec<f32>,
}
#[derive(Default)]
pub struct Profile {
    pub now: Recording,
    pub last: Option<Recording>,
    pub file: Option<Recording>,
    pub source: Source,
    pub was: Option<Was>,
    pub pick: Option<u64>,
    pub by: By,
    pub names: Vec<String>,
    pub awake: u8,
    pub(super) since: u64,
    pub(super) count: u64,
    pub(super) found: u32,
    pub(super) usual_ms: f32,
    pub(super) target: Option<f32>,
}
impl Profile {
    pub fn wants(&self) -> bool {
        self.awake > 0 && self.pick.is_none() && self.source == Source::Now
    }
    pub fn rest(&mut self) {
        self.awake = self.awake.saturating_sub(1);
    }
    pub fn know(&mut self, game: &str, card: Option<&str>, fps: u32) {
        self.usual_ms = if fps > 45 { FAST } else { CALM };
        if self.now.machine.is_empty() {
            self.now.machine = skald_profile::machine();
        }
        if self.now.game != game {
            self.now.game = game.into();
        }
        if let Some(c) = card.filter(|c| *c != self.now.card) {
            self.now.card = c.into();
        }
    }
    pub fn target_ms(&self) -> f32 {
        self.target.unwrap_or(if self.usual_ms > 0.0 { self.usual_ms } else { FAST })
    }
    pub fn switch_target(&mut self) {
        self.target = Some(if self.target_ms() > FAST * 1.5 { FAST } else { CALM });
    }
    pub fn push(&mut self, mut f: Frame) {
        self.count += 1;
        f.nr = self.count;
        self.add(f);
    }
    fn add(&mut self, f: Frame) {
        if self.now.frames.len() == KEEP {
            self.now.frames.remove(0);
        }
        self.count = self.count.max(f.nr);
        self.now.frames.push(f);
    }
    pub fn begin(&mut self) {
        self.now.frames.clear();
        self.now.stutters.clear();
        (self.count, self.since, self.found) = (0, 0, 0);
        if self.source == Source::Last {
            self.source = Source::Now;
        }
        if self.source == Source::Now {
            self.pick = None;
        }
    }
    pub fn follow(&mut self, t: &Tape, open: usize) {
        let ready = t.frames.len().saturating_sub(open);
        let seen = self.count;
        let new = t.frames.range(..ready).rev().take_while(|f| f.nr > seen).count();
        t.frames.range(ready - new..ready).for_each(|f| self.add(f.clone()));
        if self.found != t.found {
            self.found = t.found;
            self.now.stutters = t.stutters.iter().cloned().collect();
        }
    }
    pub fn end(&mut self, t: &Tape, open: usize) {
        self.follow(t, open);
        let (game, machine, card) = (self.now.game.clone(), self.now.machine.clone(), self.now.card.clone());
        let played = std::mem::replace(&mut self.now, Recording { game, machine, card, ..Default::default() });
        if played.frames.is_empty() {
            return;
        }
        self.last = Some(played);
        if self.source == Source::Now {
            self.source = Source::Last;
        }
    }
    pub fn shown(&self) -> &Recording {
        let other = match self.source {
            Source::Now => None,
            Source::Last => self.last.as_ref(),
            Source::File(_) => self.file.as_ref(),
        };
        other.unwrap_or(&self.now)
    }
    pub fn show(&mut self, s: Source) {
        self.source = s;
        self.pick = None;
    }
    pub fn latest(&self) -> Option<u64> {
        self.shown().frames.last().map(|f| f.nr)
    }
    pub fn hold(&mut self) {
        self.pick = if self.pick.is_none() { self.latest() } else { None };
    }
    pub fn why(&self) -> Option<&Kept> {
        let nr = self.pick?;
        self.shown().stutters.iter().find(|k| k.frame.nr == nr)
    }
    pub fn frame(&self) -> Option<&Frame> {
        let all = &self.shown().frames;
        let hit = self.pick.and_then(|n| all.iter().find(|f| f.nr == n));
        hit.or(self.why().map(|k| &k.frame)).or(all.last())
    }
    pub fn skip(&mut self) {
        let next = after(self.shown().stutters.iter().map(|k| k.frame.nr), self.pick);
        self.pick = next.or(self.pick);
    }
    pub fn since(&self) -> Option<u64> {
        (self.since > 0 && self.was.is_some() && self.source == Source::Now).then_some(self.since)
    }
    pub fn listed(&self) -> Vec<&Frame> {
        if self.pick.is_some() {
            return self.frame().into_iter().collect();
        }
        let since = self.since().unwrap_or(0);
        let all = self.shown().frames.iter().filter(|f| !f.rests);
        match self.source {
            Source::Now => all.rev().take(LIVE).filter(|f| f.nr > since).collect(),
            _ => all.collect(),
        }
    }
    pub fn mark(&mut self) {
        if self.was.is_some() {
            return self.compare(None);
        }
        let live = self.source == Source::Now;
        let name = if live { "until now" } else { self.source.title() }.to_string();
        let shown = self.shown().clone();
        self.compare(Some((name.as_str(), &shown)));
        self.since = if live { self.count } else { 0 };
    }
    pub fn compare(&mut self, with: Option<(&str, &Recording)>) {
        self.since = 0;
        self.was = with.map(|(name, r)| Was {
            name: name.into(),
            rows: rows(r.frames.iter().filter(|f| !f.rests)),
            times: r.frames.iter().map(|f| f.ms).collect(),
        });
    }
    pub fn elsewhere(&self, r: &Recording) -> bool {
        let own = self.shown();
        !own.machine.is_empty() && (own.machine != r.machine || !own.card.is_empty() && own.card != r.card)
    }
}
