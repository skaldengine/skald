//! Beste Wege: zu jedem Stück Straße ein Baum, der an jeder Kreuzung sagt, wohin es weitergeht. Ein Weg kostet
//! danach nur noch einen Blick je Kreuzung, für einen Menschen wie für Hunderttausend.
use super::{Roads, Spot};
use serde::{Deserialize, Serialize};
use skald_work::{each_with, gather};
use std::{cmp::Reverse, collections::BinaryHeap};

const NONE: u8 = u8::MAX;
const FAR: u16 = u16::MAX;

#[derive(Clone, Debug, Default)]
struct Tree {
    /// Welche der Kanten einer Kreuzung
    next: Vec<u8>,
    /// Meter bis zur Mitte des Ziels
    dist: Vec<u16>,
}
/// Wo das Auffrischen steht. Die Bäume vor `turn` kennen die Staus von `now`, die übrigen die der Runde davor. So
/// lassen sich nach dem Laden dieselben Bäume bauen
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Round {
    turn: usize,
    now: Vec<f32>,
    old: Vec<f32>,
    /// Die Staus der letzten Zählung: Damit wachsen alle Bäume neu, wenn jemand eine Straße baut
    #[serde(default)]
    last: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct Routes {
    trees: Vec<Tree>,
    /// Zusätzliche Meter je Kante, weil dort Stau ist
    pub extra: Vec<f32>,
    pub version: u32,
    round: Round,
}
impl Routes {
    /// Alles neu, nach einer Änderung der Straßen
    pub fn rebuild(&mut self, r: &Roads) {
        self.version = r.version;
        self.extra.resize(r.segs.len() * 2, 0.0);
        self.round = Round { turn: 0, now: self.extra.clone(), old: self.extra.clone(), last: vec![] };
        self.plant(r);
    }
    /// Für den Spielstand
    pub fn round(&self) -> Round {
        Round { last: self.extra.clone(), ..self.round.clone() }
    }
    /// Aus einem Spielstand
    pub fn resume(&mut self, r: &Roads, mut round: Round) {
        let n = r.segs.len() * 2;
        if round.last.len() == n {
            self.extra = std::mem::take(&mut round.last);
        }
        if round.now.len() == n && round.old.len() == n {
            (self.version, self.round) = (r.version, round);
            self.plant(r);
        }
    }
    fn plant(&mut self, r: &Roads) {
        let k = &self.round;
        let extra = |s: usize| if s < k.turn { &k.now } else { &k.old };
        self.trees = gather(r.segs.len(), 4, |some, out| out.extend(some.map(|s| Tree::new(r, extra(s), s))));
    }
    /// Reihum `n` Bäume auffrischen, damit Staus umfahren werden
    pub fn refresh(&mut self, r: &Roads, n: usize) {
        let k = &mut self.round;
        if k.turn >= self.trees.len() {
            k.turn = 0;
        }
        if k.turn == 0 {
            k.old = std::mem::replace(&mut k.now, self.extra.clone());
        }
        let some = k.turn..(k.turn + n).min(self.trees.len());
        k.turn = some.end;
        let (now, first) = (&k.now, some.start);
        each_with(&mut self.trees[some], 1, |k, t| *t = Tree::new(r, now, first + k));
    }
    /// Nächste Kante von einer Kreuzung zu einem Stück
    #[inline]
    pub fn next(&self, r: &Roads, node: u32, to: u32) -> Option<u32> {
        let k = *self.trees[to as usize].next.get(node as usize)?;
        (k != NONE).then(|| r.nodes[node as usize].out[k as usize])
    }
    /// Meter zwischen zwei Stellen, `None` = kein Weg
    pub fn dist(&self, r: &Roads, a: Spot, b: Spot) -> Option<f32> {
        if a.seg == b.seg {
            return Some((a.s - b.s).abs());
        }
        self.sides(r, a, b).map(|s| s.0)
    }
    /// Weg von einer Stelle in beide Richtungen: der kürzere und seine Kante
    fn sides(&self, r: &Roads, a: Spot, b: Spot) -> Option<(f32, u32)> {
        let (seg, t) = (&r.segs[a.seg as usize], &self.trees[b.seg as usize]);
        let k = 1.0 / r.desc(a.seg).speed.max(0.05);
        // Der Baum rechnet bis zur Mitte des Ziels, das Ziel liegt an einem Ende
        let one = |node: u32, way: f32| {
            let d = *t.dist.get(node as usize)?;
            (d != FAR).then(|| d as f32 + way * k)
        };
        let (x, y) = (one(seg.ends[0], a.s), one(seg.ends[1], seg.curve.len() - a.s));
        match (x, y) {
            (Some(x), Some(y)) if x <= y => Some((x, a.seg * 2 + 1)),
            (_, Some(y)) => Some((y, a.seg * 2)),
            (Some(x), None) => Some((x, a.seg * 2 + 1)),
            (None, None) => None,
        }
    }
    /// Erste Kante von einer Stelle zu einer anderen
    pub fn first(&self, r: &Roads, a: Spot, b: Spot) -> Option<u32> {
        if a.seg == b.seg {
            return Some(a.seg * 2 + (b.s < a.s) as u32);
        }
        self.sides(r, a, b).map(|s| s.1)
    }
    pub fn bytes(&self) -> usize {
        self.trees.iter().map(|t| t.next.len() * 3).sum()
    }
}
impl Tree {
    fn new(r: &Roads, extra: &[f32], to: usize) -> Self {
        let seg = &r.segs[to];
        if !seg.live {
            return Self::default();
        }
        let n = r.nodes.len();
        let (mut next, mut dist) = (vec![NONE; n], vec![f32::MAX; n]);
        let mut heap = BinaryHeap::new();
        for (k, node) in seg.ends.into_iter().enumerate() {
            let e = to as u32 * 2 + k as u32;
            let i = r.nodes[node as usize].out.iter().position(|o| *o == e).unwrap_or(0);
            let d = r.cost(to as u32) * 0.5 + extra[e as usize];
            if d < dist[node as usize] {
                (next[node as usize], dist[node as usize]) = (i as u8, d);
                heap.push(Reverse((d.to_bits(), node)));
            }
        }
        // Abstände sind nie negativ, darum ordnen ihre Bits wie die Zahlen
        while let Some(Reverse((d, node))) = heap.pop() {
            let d = f32::from_bits(d);
            if d > dist[node as usize] {
                continue;
            }
            for e in &r.nodes[node as usize].out {
                // Rückwärts: Die Gegenkante führt hierher
                let (back, from) = (e ^ 1, r.head(*e));
                let new = d + r.cost(e / 2) + extra[back as usize];
                if new < dist[from as usize] {
                    dist[from as usize] = new;
                    let k = r.nodes[from as usize].out.iter().position(|o| *o == back).unwrap_or(0);
                    next[from as usize] = k as u8;
                    heap.push(Reverse((new.to_bits(), from)));
                }
            }
        }
        let dist = dist.into_iter().map(|d| if d == f32::MAX { FAR } else { d.min(65_000.0).round() as u16 }).collect();
        Self { next, dist }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::grid;
    use super::*;
    use glam::Vec2;
    #[test]
    fn every_way_arrives_and_is_short() {
        let r = grid(5);
        let mut w = Routes::default();
        w.rebuild(&r);
        let segs: Vec<u32> = r.live().map(|s| s.0).collect();
        for a in &segs {
            for b in &segs {
                let (from, to) = (Spot { seg: *a, s: 10.0 }, Spot { seg: *b, s: 50.0 });
                let want = w.dist(&r, from, to).unwrap();
                let mut e = w.first(&r, from, to).unwrap();
                let mut n = 0;
                while e / 2 != *b {
                    e = w.next(&r, r.head(e), *b).unwrap();
                    n += 1;
                    assert!(n < 12);
                }
                let p = |s: Spot| r.segs[s.seg as usize].curve.at(s.s);
                let plain = (p(from) - p(to)).abs();
                assert!(want < Vec2::ONE.dot(plain) + 125.0, "{want} {plain}");
            }
        }
        let far = Spot { seg: *segs.last().unwrap(), s: 0.0 };
        let e = w.first(&r, Spot { seg: segs[0], s: 30.0 }, far).unwrap();
        w.extra[e as usize] = 1.0;
        let next = w.next(&r, r.head(e), far.seg).unwrap();
        w.extra[next as usize] = 5000.0;
        w.refresh(&r, r.segs.len());
        assert_ne!(w.next(&r, r.head(e), far.seg), Some(next), "a jam is driven around");
    }
}
