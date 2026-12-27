use super::{
    judge::{Plan, STEP, Seen, Verdict, judge},
    margin::Margin,
    old::OldMargin,
    patience::Patience,
};

const CARDS: usize = 16;
const LONGEST_NAP: i64 = 50_000;
const LONGEST_FRAME: i64 = 100_000;

pub enum Rule {
    Old(OldMargin),
    New(Margin),
}
pub struct Planner {
    pub rule: Rule,
    cards: [i64; CARDS],
    next: usize,
    patience: Patience,
    plan: Option<Plan>,
    rested: i64,
    sent: i64,
    usual: i64,
}
impl Planner {
    pub fn new(old: bool) -> Self {
        let rule = if old { Rule::Old(OldMargin::default()) } else { Rule::New(Margin::default()) };
        let (patience, plan) = (Patience::default(), None);
        Self { rule, cards: [i64::MAX; CARDS], next: 0, patience, plan, rested: 0, sent: 0, usual: 0 }
    }
    pub fn card(&mut self, last: i64) -> i64 {
        self.cards[self.next] = last;
        self.next = (self.next + 1) % CARDS;
        match self.rule {
            Rule::Old(_) => last,
            Rule::New(_) => self.cards.iter().copied().min().unwrap_or(last),
        }
    }
    pub fn margin(&self) -> i64 {
        match &self.rule {
            Rule::Old(m) => m.now(),
            Rule::New(m) => m.now(),
        }
    }
    pub fn is_paused(&self, now: i64) -> bool {
        self.patience.is_paused(now)
    }
    pub fn forget(&mut self) {
        self.plan = None;
    }
    pub fn rest(&mut self, s: Seen, last: i64, work: i64) -> (i64, Option<i64>) {
        let pause = self.review(s);
        let card = self.card(last);
        let free = match self.rule {
            Rule::Old(_) => s.free,
            Rule::New(_) => s.free.or(Some(s.sent)),
        };
        (free.map_or(0, |f| self.nap(f, s.now - f, card, work)), pause)
    }
    fn review(&mut self, s: Seen) -> Option<i64> {
        let verdict = self.plan.take().map_or(Verdict::Unknown, |p| judge(p, s));
        let long = self.is_long(s.sent);
        let passed = (s.now - self.rested).clamp(0, LONGEST_FRAME);
        self.rested = s.now;
        let m = match &mut self.rule {
            Rule::Old(m) => {
                if s.free.is_some() {
                    m.fine()
                } else {
                    m.late()
                }
                return None;
            }
            Rule::New(m) => m,
        };
        m.pass(passed);
        match verdict {
            Verdict::OnTime(needed) => m.learn(needed),
            Verdict::Late(needed) => {
                m.learn(needed);
                return self.late(s.now);
            }
            Verdict::Screen if long => return self.late(s.now),
            Verdict::Screen | Verdict::Unknown => {}
        }
        None
    }
    pub fn late(&mut self, now: i64) -> Option<i64> {
        if matches!(self.rule, Rule::Old(_)) { None } else { self.patience.late(now) }
    }
    fn nap(&mut self, free: i64, gone: i64, card: i64, work: i64) -> i64 {
        let margin = self.margin();
        let nap = card.saturating_sub(work + margin + gone).clamp(0, LONGEST_NAP);
        self.plan = (nap > 0).then_some(Plan { margin, free, card });
        nap
    }
    fn is_long(&mut self, sent: i64) -> bool {
        let gap = sent - self.sent;
        self.sent = sent;
        if !(1..LONGEST_FRAME).contains(&gap) {
            return false;
        }
        let long = self.usual > 0 && gap > self.usual * 3 / 2 + STEP;
        self.usual += if self.usual == 0 { gap } else { (gap - self.usual) / 16 };
        long
    }
}
