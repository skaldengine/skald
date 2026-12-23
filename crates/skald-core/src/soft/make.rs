//! Stoff anlegen: Kanten, Massen, Halt. Festmachen und lösen.
use super::{Cloth, Edge, Pin};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_asset::weave::Weave;
use std::{
    collections::{BTreeMap, BinaryHeap},
    sync::Arc,
};

/// Wo ein Tuch festgemacht ist
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PinDesc {
    /// Name zum Lösen mit `cloth:unpin(name)`
    pub name: String,
    /// "top", "bottom", "left", "right", "front", "back": dieser Rand. "corners": die vier oberen und unteren Ecken
    pub edge: String,
    /// Stelle in den Achsen des Modells, wenn kein Rand genannt ist
    pub at: Vec3,
    /// Alle Punkte in diesem Umkreis in m, bei Rändern die Breite des Streifens
    pub radius: f32,
    /// Ding oder `ding/knochen`, leer = die Welt
    pub to: String,
}
impl Default for PinDesc {
    fn default() -> Self {
        Self { name: String::new(), edge: String::new(), at: Vec3::ZERO, radius: 0.05, to: String::new() }
    }
}
impl PinDesc {
    pub fn check(&self) -> anyhow::Result<()> {
        let known = ["", "top", "bottom", "left", "right", "front", "back", "corners"];
        anyhow::ensure!(known.contains(&&self.edge[..]), "pin: unknown edge '{}'. Allowed: {known:?}", self.edge);
        Ok(())
    }
    /// Punkte des Netzes, die diese Beschreibung meint
    pub fn knots(&self, w: &Weave) -> Vec<u32> {
        let all = 0..w.knots.len();
        let (lo, hi) = all.clone().map(|k| w.at(k)).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let r = self.radius;
        let near = |p: Vec3| match &self.edge[..] {
            "" => p.distance(self.at) <= r,
            "top" => p.y >= hi.y - r,
            "bottom" => p.y <= lo.y + r,
            "left" => p.x <= lo.x + r,
            "right" => p.x >= hi.x - r,
            "front" => p.z <= lo.z + r,
            "back" => p.z >= hi.z - r,
            _ => {
                // Ecken in den beiden längsten Richtungen
                let side = (p - lo).min(hi - p);
                let flat = (hi - lo).min_position();
                (0..3).filter(|k| *k != flat).all(|k| side[k] <= r.max(w.desc.spacing))
            }
        };
        let mut out: Vec<u32> = all.clone().filter(|k| near(w.at(*k))).map(|k| k as u32).collect();
        // Liegt kein Punkt nah genug, gilt der nächste
        if out.is_empty() && self.edge.is_empty() {
            let far = |k: &usize| w.at(*k).distance_squared(self.at);
            out.extend(all.min_by(|a, b| far(a).total_cmp(&far(b))).map(|k| k as u32));
        }
        out
    }
}

impl Cloth {
    /// `place` gibt die Lage jedes Punktes der Ruheform in der Welt
    pub fn new(weave: Arc<Weave>, scale: f32, place: impl Fn(Vec3) -> Vec3) -> Self {
        let n = weave.knots.len();
        let p: Vec<Vec3> = (0..n).map(|k| place(weave.at(k))).collect();
        let mut heft = vec![1e-6f32; n];
        let mut wings: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
        for t in &weave.tris {
            let c = t.map(|k| weave.at(k as usize) * scale);
            let m = (c[1] - c[0]).cross(c[2] - c[0]).length() * 0.5 * weave.desc.weight / 3.0;
            for k in 0..3 {
                heft[t[k] as usize] += m;
                let (a, b) = (t[k], t[(k + 1) % 3]);
                wings.entry((a.min(b), a.max(b))).or_default().push(t[(k + 2) % 3]);
            }
        }
        let len = |a: u32, b: u32| weave.at(a as usize).distance(weave.at(b as usize)) * scale;
        let d = &weave.desc;
        let pull = d.stretch * 0.02 / d.weight.max(0.01) * 0.1;
        // Zwei Dreiecke knicken gegen ihre gemeinsame Kante, als Strecke zwischen den Spitzen gerechnet
        let bend = 0.12 * (1.0 - d.stiff).powi(4) + 1e-5;
        let mut edges: Vec<Edge> =
            wings.keys().map(|&(a, b)| Edge { a, b, len: len(a, b), soft: pull, bend: false }).collect();
        for w in wings.values().filter(|w| w.len() == 2 && w[0] != w[1]) {
            edges.push(Edge { a: w[0], b: w[1], len: len(w[0], w[1]), soft: bend, bend: true });
        }
        let tris = super::shape::aligned(&weave);
        let rest = super::shape::rest(&weave, &tris);
        let mut c = Self {
            old: p.clone(),
            v: vec![Vec3::ZERO; n],
            w: heft.iter().map(|m| 1.0 / m).collect(),
            heft,
            edges,
            tris,
            pins: vec![],
            groups: vec![],
            goal: vec![],
            tether: vec![],
            torn: vec![],
            rest,
            scale,
            bones: vec![],
            wind: 1.0,
            tear: weave.desc.tear,
            rips: vec![],
            p,
            weave,
        };
        c.tie();
        c.show();
        c
    }
    /// Punkte festmachen. Das Ziel ist fürs Erste der Ort, an dem sie gerade sind.
    pub fn pin(&mut self, new: impl IntoIterator<Item = Pin>) {
        for p in new {
            if self.pins.iter().any(|q| q.knot == p.knot) {
                continue;
            }
            self.w[p.knot as usize] = 0.0;
            self.goal.push([self.p[p.knot as usize]; 2]);
            self.pins.push(p);
        }
        self.tie();
    }
    /// Alles lösen, was `drop` meint. Zurück kommt, wie viele Punkte das waren.
    pub fn unpin(&mut self, drop: impl Fn(&Pin) -> bool) -> usize {
        let before = self.pins.len();
        let keep: Vec<bool> = self.pins.iter().map(|p| !drop(p)).collect();
        for (p, _) in self.pins.iter().zip(&keep).filter(|(_, k)| !**k) {
            self.w[p.knot as usize] = 1.0 / self.heft[p.knot as usize];
        }
        let mut k = keep.iter();
        self.pins.retain(|_| *k.next().unwrap());
        let mut k = keep.iter();
        self.goal.retain(|_| *k.next().unwrap());
        if self.pins.len() != before {
            self.tie();
        }
        before - self.pins.len()
    }
    /// Eine Gruppe lösen, ohne Namen alle
    pub fn unpin_named(&mut self, name: Option<&str>) -> usize {
        let groups = std::mem::take(&mut self.groups);
        let n = self.unpin(|p| name.is_none_or(|n| groups.get(p.group as usize).is_some_and(|g| g == n)));
        self.groups = groups;
        n
    }
    /// Entfernung zum nächsten festen Punkt auf dem Stoff: So weit darf er höchstens davon weg.
    pub(super) fn tie(&mut self) {
        let n = self.p.len();
        let mut next: Vec<Vec<(u32, f32)>> = vec![vec![]; n];
        for e in self.edges.iter().filter(|e| !e.bend) {
            next[e.a as usize].push((e.b, e.len));
            next[e.b as usize].push((e.a, e.len));
        }
        let mut far = vec![(u32::MAX, f32::MAX); n];
        let mut heap = BinaryHeap::new();
        for p in &self.pins {
            far[p.knot as usize] = (p.knot, 0.0);
            heap.push((std::cmp::Reverse(0u32), p.knot));
        }
        while let Some((_, k)) = heap.pop() {
            let (root, d) = far[k as usize];
            for &(o, l) in &next[k as usize] {
                if d + l < far[o as usize].1 {
                    far[o as usize] = (root, d + l);
                    // Ganze Zahlen ordnen immer gleich
                    heap.push((std::cmp::Reverse(((d + l) * 1e5) as u32), o));
                }
            }
        }
        // Von den festen Punkten nach außen rechnen: So wandert der Zug in einem Durchlauf ganz hindurch
        let order = |e: &Edge| {
            let d = far[e.a as usize].1.min(far[e.b as usize].1);
            (if d == f32::MAX { u32::MAX } else { (d * 1e4) as u32 }, e.a, e.b)
        };
        self.edges.sort_by_key(order);
        self.tether = far;
    }
    /// Alle Punkte versetzen, ohne Schwung
    pub fn put(&mut self, at: &[Vec3]) {
        self.p.clone_from_slice(at);
        self.old.clone_from_slice(at);
        self.v.fill(Vec3::ZERO);
        for (g, p) in self.goal.iter_mut().zip(&self.pins) {
            *g = [self.p[p.knot as usize]; 2];
        }
        self.show();
    }
    /// Neue Ziele der festen Punkte, `None` = der Halt ist fort
    pub fn lead(&mut self, to: impl Fn(&Pin) -> Option<Vec3>) {
        let mut lost = false;
        for (g, p) in self.goal.iter_mut().zip(&self.pins) {
            match to(p) {
                Some(x) => *g = [g[1], x],
                None => lost = true,
            }
        }
        if lost {
            self.unpin(|p| to(p).is_none());
        }
    }
}
