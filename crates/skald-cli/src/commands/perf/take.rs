use crate::engine::steady::{middle, range, slack};
use anyhow::Result;

const AGAIN: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Take {
    pub ms: f32,
    pub own: f32,
    pub frame: f32,
    pub chance: [f32; 2],
}
impl Take {
    fn is_odd(&self, slack: f32) -> bool {
        (self.frame - self.own).abs() > slack.max(self.chance[0] + self.chance[1])
    }
    fn with(&self, o: &Self) -> Self {
        let two = |a: f32, b: f32| (a + b) * 0.5;
        let [own, frame] = [(self.own - o.own).abs(), (self.frame - o.frame).abs()];
        Self {
            ms: two(self.ms, o.ms),
            own: two(self.own, o.own),
            frame: two(self.frame, o.frame),
            chance: [self.chance[0].max(o.chance[0]).max(own), self.chance[1].max(o.chance[1]).max(frame)],
        }
    }
}
pub struct Settled {
    pub take: Take,
    pub unsure: Option<Vec<f32>>,
}
pub fn settled(first: Take, base: f32, mut again: impl FnMut() -> Result<Take>) -> Result<Settled> {
    let slack = slack(base);
    if !first.is_odd(slack) {
        return Ok(Settled { take: first, unsure: None });
    }
    let mut all = vec![first];
    for _ in 0..AGAIN {
        let new = again()?;
        let like = |t: &&Take| (t.frame - new.frame).abs() <= slack && (t.own - new.own).abs() <= slack;
        if let Some(t) = all.iter().rev().find(like) {
            return Ok(Settled { take: t.with(&new), unsure: None });
        }
        all.push(new);
    }
    let of = |f: fn(&Take) -> f32| all.iter().map(f).collect::<Vec<_>>();
    let (ms, own, frame) = (of(|t| t.ms), of(|t| t.own), of(|t| t.frame));
    let chance = [&own, &frame].map(|v| {
        let [least, most] = range(v);
        most - least
    });
    let take = Take { ms: middle(ms), own: middle(own), frame: middle(frame.clone()), chance };
    Ok(Settled { take, unsure: Some(frame) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: f32 = 9.21;

    fn take(own: f32, frame: f32) -> Take {
        Take { ms: 0.18 + own, own, frame, chance: [0.0, 0.02] }
    }
    fn measured(all: &[Take]) -> (Settled, usize) {
        let mut n = 1;
        let again = || {
            n += 1;
            Ok(all[n - 1])
        };
        let s = settled(all[0], BASE, again).unwrap();
        (s, n)
    }
    #[test]
    fn a_disturbance_of_one_shortcut_is_measured_away() {
        let (s, n) = measured(&[take(0.09, 3.08), take(0.0, 0.0), take(0.0, 0.01)]);
        assert_eq!((n, s.unsure), (3, None));
        assert!(s.take.frame < 0.05 && s.take.own == 0.0 && s.take.chance[1] < 0.05, "{:?}", s.take);
    }
    #[test]
    fn what_is_really_saved_in_other_passes_stays() {
        let (s, n) = measured(&[take(0.1, 1.5), take(0.12, 1.46)]);
        assert_eq!((n, s.unsure), (2, None));
        assert!((s.take.frame - 1.48).abs() < 0.001 && (s.take.own - 0.11).abs() < 0.001, "{:?}", s.take);
    }
    #[test]
    fn an_ordinary_shortcut_is_measured_once() {
        for t in [take(0.29, 0.24), take(0.0, 0.02), take(0.27, 0.11), take(2.0, 2.1)] {
            let (s, n) = measured(&[t]);
            assert_eq!((s.take, n, s.unsure), (t, 1, None));
        }
        let loud = Take { chance: [0.3, 0.9], ..take(0.1, 1.2) };
        assert_eq!(measured(&[loud]).1, 1, "its chance says it already");
    }
    #[test]
    fn what_is_different_every_time_is_called_unsure() {
        let (s, n) = measured(&[take(0.09, 3.08), take(0.0, 0.0), take(0.05, 1.4)]);
        assert_eq!((n, s.unsure.as_deref()), (3, Some(&[3.08, 0.0, 1.4][..])));
        assert_eq!((s.take.frame, s.take.chance), (1.4, [0.09, 3.08]), "its chance is larger than what it saves");
    }
}
