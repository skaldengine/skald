//! Die eigentliche Suche (A*): vom Anfang nach außen, bis ein Ziel erreicht ist oder nichts mehr übrig bleibt.
use super::{Filter, Via};
use crate::mesh::{Mesh, NONE, Ref, Spot};
use glam::Vec3;
use std::{cmp::Ordering, collections::BinaryHeap};

/// Arbeitsspeicher, der von Suche zu Suche liegen bleibt
#[derive(Default)]
pub struct Scratch {
    pub(super) node: Vec<Node>,
    stamp: u32,
    heap: BinaryHeap<Open>,
    /// Erlaubte Inseln bei weiten Wegen, siehe `coarse`
    pub(super) isle: Vec<u32>,
    pub(super) isle_stamp: u32,
    /// Vielecke, die die letzte Suche geöffnet hat
    pub visited: usize,
}
#[derive(Clone, Copy)]
pub(super) struct Node {
    stamp: u32,
    pub poly: Ref,
    pub from: Ref,
    pub cost: f32,
    /// Wo der Weg dieses Vieleck betritt
    pub at: Vec3,
    pub via: Via,
}
impl Default for Node {
    fn default() -> Self {
        Self { stamp: 0, poly: NONE, from: NONE, cost: 0.0, at: Vec3::ZERO, via: Via::Start }
    }
}
struct Open {
    total: f32,
    cost: f32,
    poly: Ref,
}
impl PartialEq for Open {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Open {}
impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        // Umgekehrt, der Haufen gibt das Größte zuerst heraus
        o.total.total_cmp(&self.total).then(self.poly.cmp(&o.poly))
    }
}
/// Auftrag einer Suche
pub(super) struct Order {
    pub goal: Option<Spot>,
    /// So viel darf der Weg höchstens kosten
    pub far: f32,
    /// So viele Vielecke werden höchstens geöffnet
    pub most: usize,
    /// Nur durch Inseln, die `coarse` markiert hat
    pub narrow: bool,
}
impl Scratch {
    /// Was die letzte Suche erreicht hat. Nach einem Umbau liegen hier auch Reste früherer Suchen, unter anderen Nummern
    /// und manchmal für dasselbe Vieleck
    pub(super) fn reached(&self) -> impl Iterator<Item = &Node> {
        self.node.iter().filter(|n| n.stamp == self.stamp)
    }
    pub(super) fn known(&self, m: &Mesh, r: Ref) -> Option<&Node> {
        self.node.get(m.number(r)).filter(|n| n.stamp == self.stamp && n.poly == r)
    }
}
impl Mesh {
    /// Rückgabe: das Vieleck, das dem Ziel am nächsten kam. Ist es das des Ziels, gibt es einen ganzen Weg.
    pub(super) fn search(&self, s: &mut Scratch, from: Spot, f: &Filter, o: &Order) -> Ref {
        s.stamp += 1;
        s.visited = 0;
        s.heap.clear();
        s.node.resize(s.node.len().max(self.polys as usize), Node::default());
        let stamp = s.stamp;
        let least = f.least();
        let rest = |p: Vec3| o.goal.map_or(0.0, |g| p.distance(g.at) * least);
        let n = self.number(from.poly);
        s.node[n] = Node { stamp, poly: from.poly, from: NONE, cost: 0.0, at: from.at, via: Via::Start };
        s.heap.push(Open { total: rest(from.at), cost: 0.0, poly: from.poly });
        let mut best = (rest(from.at), from.poly);
        while let Some(top) = s.heap.pop() {
            let here = s.node[self.number(top.poly)];
            if top.cost > here.cost {
                continue;
            }
            if o.goal.is_some_and(|g| g.poly == top.poly) {
                return top.poly;
            }
            s.visited += 1;
            if s.visited > o.most {
                break;
            }
            let near = rest(here.at);
            if near < best.0 {
                best = (near, top.poly);
            }
            let Some(rate) = f.per_metre(self.area(top.poly)).or((top.poly == from.poly).then_some(1.0)) else {
                continue;
            };
            let Scratch { node, heap, isle, isle_stamp, .. } = s;
            let mut go = |to: Ref, at: Vec3, via: Via, extra: f32| {
                let Some(next) = f.per_metre(self.area(to)) else { return };
                if to == here.from || (o.narrow && isle[self.isle(to)] != *isle_stamp) {
                    return;
                }
                let mut cost = here.cost + here.at.distance(at) * (rate + f.fear(at)) + extra;
                let mut total = cost + rest(at);
                if let Some(g) = o.goal.filter(|g| g.poly == to) {
                    cost += at.distance(g.at) * next;
                    total = cost;
                }
                let n = &mut node[self.number(to)];
                if !(cost <= o.far) || (n.stamp == stamp && n.cost <= cost) {
                    return;
                }
                *n = Node { stamp, poly: to, from: top.poly, cost, at, via };
                heap.push(Open { total, cost, poly: to });
            };
            let toward = o.goal.map(|g| g.at);
            self.exits(top.poly, |to, _, a, b| go(to, aim(a, b, here.at, toward), Via::Walk(a, b), 0.0));
            for h in self.hops_of(top.poly) {
                let Some(c) = f.hop(h.jump.kind) else { continue };
                let walk = here.at.distance(h.jump.from) * rate;
                go(
                    h.to,
                    h.jump.to,
                    Via::Jump(h.jump),
                    c + walk + h.jump.from.distance(h.jump.to)
                        - here.at.distance(h.jump.to) * (rate + f.fear(h.jump.to)),
                );
            }
        }
        best.1
    }
}
/// Wo ein Weg von `p` nach `goal` durch die Öffnung a–b geht: möglichst geradeaus, ohne Ziel an der nächsten Stelle
fn aim(a: Vec3, b: Vec3, p: Vec3, goal: Option<Vec3>) -> Vec3 {
    let Some(g) = goal else { return crate::onto(a, b, p).0 };
    let (d, e, o) = (g - p, b - a, p - a);
    // Schnittpunkt der Geraden: a + t·e liegt auf p + s·d
    let den = e.x * d.z - e.z * d.x;
    if den.abs() < 1e-5 {
        return crate::onto(a, b, p).0;
    }
    a.lerp(b, ((o.x * d.z - o.z * d.x) / den).clamp(0.0, 1.0))
}
