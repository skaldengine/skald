//! Eine Aufnahme auswerten: wer wie lange rechnete, auf welchen Kernen, wie viele zugleich, und wo nur einer.
use super::{Lanes, Span};
use std::collections::BTreeMap;

/// Ein Thread über die ganze Aufnahme, Zeiten in ms
#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub name: String,
    /// Gerechnet, ohne zu warten
    pub busy: f32,
    /// Auf diesen Kernen, der häufigste zuerst
    pub cores: Vec<u16>,
    /// Zeit je Abschnitt ohne seine Teile, der längste zuerst
    pub parts: Vec<(&'static str, f32)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cores {
    /// So lange dauerte die Aufnahme (ms)
    pub ms: f32,
    /// Der fleißigste zuerst
    pub threads: Vec<Thread>,
    /// Belegte Zeit je Kern (ms)
    pub cores: Vec<(u16, f32)>,
    /// `[n]`: so lange rechneten genau `n` Threads zugleich (ms)
    pub at_once: Vec<f32>,
    /// Woran ein Thread rechnete, während alle anderen nichts taten: Hier hülfe Verteilen am meisten
    pub alone: Vec<(&'static str, f32)>,
}
/// Abschnitte, in denen ein Thread nur auf jemanden wartet, heißen so
pub fn waits(name: &str) -> bool {
    name.starts_with("wait")
}
/// Dieselbe Zeit ohne Schachtelung: Zu jedem Augenblick gehört nur noch das innerste Stück
pub fn flat(spans: &[Span]) -> Vec<Span> {
    let mut all = spans.to_vec();
    all.sort_by_key(|s| (s.from, std::cmp::Reverse(s.to)));
    let (mut out, mut open): (Vec<Span>, Vec<Span>) = (vec![], vec![]);
    // Bis hier ist alles vergeben
    let mut at = 0;
    let mut put = |s: Span, to: u64, at: &mut u64| {
        let from = s.from.max(*at);
        if to > from {
            out.push(Span { from, to, ..s });
        }
        *at = to.max(*at);
    };
    for s in all {
        while let Some(o) = open.last().copied()
            && o.to <= s.from
        {
            put(o, o.to, &mut at);
            open.pop();
        }
        if let Some(o) = open.last() {
            put(*o, s.from, &mut at);
        }
        open.push(s);
    }
    while let Some(o) = open.pop() {
        put(o, o.to, &mut at);
    }
    out
}
fn sorted<K: Ord>(m: BTreeMap<K, u64>) -> Vec<(K, f32)> {
    let mut v: Vec<_> = m.into_iter().map(|(k, ns)| (k, ms(ns))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}
fn ms(ns: u64) -> f32 {
    (ns as f64 * 1e-6) as f32
}
impl Lanes {
    pub fn sum(&self) -> Cores {
        let mut busy: Vec<Vec<Span>> = self.all.iter().map(|l| flat(&l.spans)).collect();
        busy.iter_mut().for_each(|v| v.retain(|s| !waits(s.name)));
        let mut cores = BTreeMap::<u16, u64>::new();
        let mut threads: Vec<Thread> = vec![];
        for (l, v) in self.all.iter().zip(&busy) {
            let (mut own, mut parts) = (BTreeMap::<u16, u64>::new(), BTreeMap::<&'static str, u64>::new());
            for s in v {
                let t = s.to - s.from;
                *own.entry(s.core).or_default() += t;
                *cores.entry(s.core).or_default() += t;
                *parts.entry(s.name).or_default() += t;
            }
            let cores = sorted(own).into_iter().map(|c| c.0).collect();
            let all = ms(v.iter().map(|s| s.to - s.from).sum());
            threads.push(Thread { name: l.name.clone(), busy: all, cores, parts: sorted(parts) });
        }
        threads.sort_by(|a, b| b.busy.total_cmp(&a.busy));
        let (at_once, alone) = self.together(&busy);
        let cores = cores.into_iter().map(|(c, ns)| (c, ms(ns))).collect();
        Cores { ms: ms(self.to.saturating_sub(self.from)), threads, cores, at_once, alone: sorted(alone) }
    }
    /// Alle Threads nebeneinander der Zeit nach durchgehen
    fn together(&self, busy: &[Vec<Span>]) -> (Vec<f32>, BTreeMap<&'static str, u64>) {
        let ends = |(k, v): (usize, &Vec<Span>)| {
            v.iter().flat_map(move |s| [(s.from, true, k, s.name), (s.to, false, k, s.name)]).collect::<Vec<_>>()
        };
        let mut news: Vec<_> = busy.iter().enumerate().flat_map(ends).collect();
        // Im selben Augenblick endet erst das alte Stück, dann beginnt das nächste
        news.sort_by_key(|n| (n.0, n.1));
        let mut now: Vec<Option<&'static str>> = vec![None; busy.len()];
        let (mut n, mut at) = (0, self.from);
        let (mut once, mut alone) = (vec![0u64; busy.len() + 1], BTreeMap::<&'static str, u64>::new());
        for (t, begins, k, name) in news {
            let gone = t.saturating_sub(at);
            once[n] += gone;
            if n == 1
                && let Some(name) = now.iter().flatten().next()
            {
                *alone.entry(*name).or_default() += gone;
            }
            at = at.max(t);
            now[k] = begins.then_some(name);
            n = if begins { n + 1 } else { n - 1 };
        }
        once[0] += self.to.saturating_sub(at);
        while once.len() > 1 && once.last() == Some(&0) {
            once.pop();
        }
        (once.into_iter().map(ms).collect(), alone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::Lane;
    const MS: u64 = 1_000_000;
    fn span(name: &'static str, from: u64, to: u64, core: u16) -> Span {
        Span { name, from: from * MS, to: to * MS, core }
    }
    #[test]
    fn the_innermost_part_counts() {
        // Aufgeschrieben wird ein Abschnitt, wenn er endet: der innere zuerst
        let v = [span("inner", 2, 4, 0), span("late", 4, 5, 0), span("outer", 1, 6, 0), span("next", 6, 7, 0)];
        let got: Vec<_> = flat(&v).iter().map(|s| (s.name, s.from / MS, s.to / MS)).collect();
        assert_eq!(got, [("outer", 1, 2), ("inner", 2, 4), ("late", 4, 5), ("outer", 5, 6), ("next", 6, 7)]);
    }
    #[test]
    fn a_part_that_ends_after_its_parent_counts_once() {
        let v = [span("outer", 0, 4, 0), span("inner", 2, 5, 0)];
        assert_eq!(flat(&v).iter().map(|s| s.to - s.from).sum::<u64>(), 5 * MS);
    }
    #[test]
    fn threads_side_by_side() {
        let lane = |name: &str, spans| Lane { name: name.into(), spans };
        let main =
            lane("main", vec![span("wait for the card", 0, 2, 1), span("step", 2, 8, 1), span("frame", 0, 9, 3)]);
        let hand = lane("hand 0", vec![span("step", 4, 7, 5)]);
        let c = Lanes { from: 0, to: 10 * MS, all: vec![hand, main], burned: 0 }.sum();
        assert_eq!(c.ms, 10.0);
        assert_eq!((c.threads[0].name.as_str(), c.threads[0].busy), ("main", 7.0));
        assert_eq!(c.threads[0].cores, [1, 3]);
        assert_eq!(c.threads[0].parts, [("step", 6.0), ("frame", 1.0)]);
        assert_eq!(c.cores, [(1, 6.0), (3, 1.0), (5, 3.0)]);
        // 0 bis 2 wartet alles, 9 bis 10 ist nichts mehr zu tun
        assert_eq!(c.at_once, [3.0, 4.0, 3.0]);
        assert_eq!(c.alone, [("step", 3.0), ("frame", 1.0)]);
    }
}
