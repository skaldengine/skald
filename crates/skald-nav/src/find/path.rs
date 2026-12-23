//! Ein Weg: die Vielecke, durch die er führt, und die Ecken, an denen er abbiegt.
use super::{
    Filter, Scratch,
    search::Order,
};
use crate::{
    mesh::{Mesh, NONE, Ref, Spot},
    side,
    tile::Jump,
};
use glam::Vec3;

/// Wie ein Weg ein Vieleck betritt
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Via {
    Start,
    /// Durch die Öffnung a–b. Das vorige Vieleck liegt links von a → b.
    Walk(Vec3, Vec3),
    Jump(Jump),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub poly: Ref,
    pub via: Via,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub legs: Vec<Leg>,
    pub end: Vec3,
    /// Führt bis ans Ziel, sonst nur so nah wie möglich
    pub whole: bool,
    pub cost: f32,
}
/// Ort, auf den man geradewegs zugeht
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub at: Vec3,
    /// Nummer des Vielecks im Weg, in dem oder an dessen Rand er liegt
    pub leg: usize,
    /// Hier beginnt ein Sprung
    pub jump: Option<Jump>,
}

/// Mehr Vielecke öffnet eine Suche nicht
const MOST: usize = 6000;

impl Mesh {
    /// Weg von `from` nach `to`, `None` nur, wenn er schon am Anfang nicht losgehen kann
    pub fn path(&self, s: &mut Scratch, from: Spot, to: Spot, f: &Filter) -> Option<Path> {
        self.get(from.poly)?;
        self.get(to.poly)?;
        let joined = self.parts[self.isle(from.poly)] == self.parts[self.isle(to.poly)];
        // Ohne Verbindung lohnt keine lange Suche
        let mut o = Order { goal: Some(to), far: f32::MAX, most: if joined { MOST } else { 400 }, narrow: false };
        let far = from.at.distance(to.at) > self.raster.size() * 4.0;
        o.narrow = joined && far && self.route(s, from, to);
        let mut last = self.search(s, from, f, &o);
        if o.narrow && last != to.poly {
            o.narrow = false;
            last = self.search(s, from, f, &o);
        }
        Some(self.trail(s, last, to))
    }
    /// Weg aus der letzten Suche ablesen
    fn trail(&self, s: &Scratch, last: Ref, to: Spot) -> Path {
        let mut legs = vec![];
        let mut r = last;
        while let Some(n) = s.known(self, r) {
            legs.push(Leg { poly: r, via: n.via });
            r = n.from;
            if r == NONE {
                break;
            }
        }
        legs.reverse();
        let whole = last == to.poly;
        let end = if whole {
            to.at
        } else {
            self.get(last).map_or(to.at, |(t, p)| {
                let q = t.clamp(p, to.at);
                Vec3::new(q.x, self.height(Spot { at: q, poly: last }), q.z)
            })
        };
        Path { legs, end, whole, cost: s.known(self, last).map_or(0.0, |n| n.cost) }
    }
    /// Die nächsten `most` Ecken des straff gezogenen Wegs, wenn man bei `at` im Vieleck Nummer `leg` steht. Nach
    /// einem Sprung ist Schluss, mit `on` geht es dahinter weiter.
    pub fn corners(&self, p: &Path, leg: usize, at: Vec3, most: usize, on: bool) -> Vec<Corner> {
        let mut out: Vec<Corner> = vec![];
        let (mut apex, mut from) = (at, leg);
        while out.len() < most {
            let jump = p.legs.iter().enumerate().skip(from + 1).find_map(|(i, l)| match l.via {
                Via::Jump(j) => Some((i, j)),
                _ => None,
            });
            let (stop, goal) = jump.map_or((p.legs.len(), p.end), |(i, j)| (i, j.from));
            pull(&p.legs[..stop], from, apex, goal, most, &mut out);
            let Some((i, j)) = jump else { break };
            if out.len() < most || out.last().is_some_and(|c| c.at == goal) {
                if let Some(c) = out.last_mut() {
                    c.jump = Some(j);
                }
            }
            if !on {
                break;
            }
            out.push(Corner { at: j.to, leg: i, jump: None });
            (apex, from) = (j.to, i);
        }
        out.truncate(most);
        for c in &mut out {
            if let Some(l) = p.legs.get(c.leg) {
                c.at.y = self.height(Spot { at: c.at, poly: l.poly });
            }
        }
        out
    }
    /// Länge des straff gezogenen Wegs
    pub fn length(&self, p: &Path, at: Vec3) -> f32 {
        let c = self.corners(p, 0, at, 256, true);
        let mut last = at;
        c.iter().map(|c| std::mem::replace(&mut last, c.at).distance(c.at)).sum()
    }
}
/// Trichter: links und rechts so eng ziehen, bis sich die Seiten kreuzen. Dort liegt eine Ecke.
fn pull(legs: &[Leg], from: usize, at: Vec3, goal: Vec3, most: usize, out: &mut Vec<Corner>) {
    let (mut apex, mut left, mut right) = (at, at, at);
    let (mut li, mut ri) = (from, from);
    let mut i = from + 1;
    while i <= legs.len() {
        let (r, l) = match legs.get(i).map(|l| l.via) {
            Some(Via::Walk(a, b)) => (a, b),
            _ => (goal, goal),
        };
        if side(apex, right, r) >= 0.0 {
            if same(apex, right) || side(apex, left, r) < 0.0 {
                (right, ri) = (r, i);
            } else {
                out.push(Corner { at: left, leg: li.min(legs.len() - 1), jump: None });
                if out.len() >= most {
                    return;
                }
                (apex, right) = (left, left);
                (ri, i) = (li, li + 1);
                continue;
            }
        }
        if side(apex, left, l) <= 0.0 {
            if same(apex, left) || side(apex, right, l) > 0.0 {
                (left, li) = (l, i);
            } else {
                out.push(Corner { at: right, leg: ri.min(legs.len() - 1), jump: None });
                if out.len() >= most {
                    return;
                }
                (apex, left) = (right, right);
                (li, i) = (ri, ri + 1);
                continue;
            }
        }
        i += 1;
    }
    if out.last().is_none_or(|c| !same(c.at, goal)) {
        out.push(Corner { at: goal, leg: legs.len() - 1, jump: None });
    }
}
fn same(a: Vec3, b: Vec3) -> bool {
    crate::flat(a - b).length_squared() < 1e-8
}
