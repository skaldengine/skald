use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Go {
    #[default]
    On,
    Into,
    Over,
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub thread: usize,
    pub depth: i32,
    pub line: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pace {
    #[default]
    Run,
    Any,
    Into(Spot),
    Over(Spot),
    Out(Spot),
}

impl Pace {
    pub fn after(go: Go, at: Option<Spot>) -> Self {
        match (go, at) {
            (Go::On, _) => Self::Run,
            (_, None) => Self::Any,
            (Go::Into, Some(s)) => Self::Into(s),
            (Go::Over, Some(s)) => Self::Over(s),
            (Go::Out, Some(s)) => Self::Out(s),
        }
    }
    pub fn stops(self, now: Spot) -> bool {
        let left = |s: Spot| now.thread == s.thread && now.depth < s.depth;
        match self {
            Self::Run => false,
            Self::Any => true,
            Self::Into(s) => now != s,
            Self::Over(s) => left(s) || (now.thread, now.depth) == (s.thread, s.depth) && now.line != s.line,
            Self::Out(s) => left(s),
        }
    }
    pub fn left(self, thread: usize, waits: bool) -> Self {
        match self {
            Self::Into(s) if s.thread == thread && waits => Self::Over(s),
            Self::Into(s) | Self::Over(s) | Self::Out(s) if s.thread == thread && !waits => Self::Any,
            p => p,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Spot = Spot { thread: 1, depth: 3, line: 10 };

    #[test]
    fn over_stays_in_the_function_or_leaves_it() {
        let p = Pace::after(Go::Over, Some(HERE));
        assert!(!p.stops(HERE));
        assert!(!p.stops(Spot { depth: 4, line: 2, ..HERE }), "what it calls runs through");
        assert!(p.stops(Spot { line: 11, ..HERE }));
        assert!(p.stops(Spot { depth: 2, line: 40, ..HERE }));
        assert!(!p.stops(Spot { thread: 2, depth: 1, line: 5 }), "another coroutine");
    }
    #[test]
    fn into_and_out() {
        let p = Pace::after(Go::Into, Some(HERE));
        assert!(!p.stops(HERE) && p.stops(Spot { depth: 4, line: 2, ..HERE }));
        let p = Pace::after(Go::Out, Some(HERE));
        assert!(!p.stops(Spot { line: 11, ..HERE }) && p.stops(Spot { depth: 2, ..HERE }));
    }
    #[test]
    fn a_coroutine_that_waits_is_awaited_and_one_that_ends_is_not() {
        let into = Pace::Into(HERE);
        assert_eq!(into.left(1, true), Pace::Over(HERE));
        assert_eq!(into.left(1, false), Pace::Any);
        assert_eq!(into.left(2, false), into);
        assert_eq!(Pace::Run.left(1, false), Pace::Run);
        assert_eq!(Pace::Over(HERE).left(1, true), Pace::Over(HERE));
    }
}
