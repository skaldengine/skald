//! Straßen: Kreuzungen und glatte Stücke dazwischen. Jedes Stück hat zwei gerichtete Kanten, `Stück * 2` vom Anfang
//! zum Ende und `Stück * 2 + 1` zurück.
mod add;
mod curve;
mod pose;
mod routes;
mod traffic;

pub use add::Split;
pub use curve::Curve;
pub use pose::Leg;
pub use routes::{Round, Routes};
pub use traffic::Traffic;

use crate::{desc::RoadDesc, ground::Ground};
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Kantenlänge der Suchzellen
const BIN: f32 = 16.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Node {
    pub at: [f32; 2],
    /// Kanten, die hier beginnen
    pub out: Vec<u32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Seg {
    pub kind: u32,
    /// Kreuzung am Anfang und am Ende
    pub ends: [u32; 2],
    pub curve: Curve,
    pub live: bool,
}
/// Eine Stelle an einer Straße
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub seg: u32,
    /// Meter vom Anfang des Stücks
    pub s: f32,
}
/// Was in der Nähe gefunden wurde
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub spot: Spot,
    pub at: Vec2,
    /// Vom Anfang zum Ende
    pub dir: Vec2,
    pub dist: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Roads {
    pub nodes: Vec<Node>,
    pub segs: Vec<Seg>,
    #[serde(skip)]
    pub kinds: Vec<RoadDesc>,
    #[serde(skip)]
    pub names: Vec<String>,
    /// Stücke je Suchzelle
    #[serde(skip)]
    bins: Vec<Vec<u32>>,
    #[serde(skip)]
    from: Vec2,
    #[serde(skip)]
    size: (usize, usize),
    /// Zählt Änderungen
    pub version: u32,
}
impl Roads {
    pub fn new(g: &Ground, kinds: Vec<(String, RoadDesc)>) -> Self {
        let mut r = Self::default();
        (r.names, r.kinds) = kinds.into_iter().unzip();
        r.sort_in(g);
        r
    }
    /// Suchzellen neu füllen, nach dem Laden
    pub fn sort_in(&mut self, g: &Ground) {
        let size = (g.to() - g.from) / BIN;
        (self.from, self.size) = (g.from, (size.x as usize + 1, size.y as usize + 1));
        self.bins = vec![vec![]; self.size.0 * self.size.1];
        (0..self.segs.len()).filter(|s| self.segs[*s].live).collect::<Vec<_>>().into_iter().for_each(|s| self.bin(s));
    }
    /// Nach dem Laden: `old` sind die Namen der Arten von damals. Was es nicht mehr gibt, wird zur ersten und kommt
    /// hier heraus
    pub(crate) fn rename(&mut self, old: &[String]) -> Vec<String> {
        let mut lost = vec![];
        for s in &mut self.segs {
            let k = s.kind as usize;
            let now = old.get(k).map_or(Some(k), |n| self.names.iter().position(|o| o == n));
            s.kind = now.filter(|k| *k < self.kinds.len()).unwrap_or(0) as u32;
            if let (true, None, Some(n)) = (s.live, now, old.get(k))
                && !lost.contains(n)
            {
                lost.push(n.clone());
            }
        }
        lost
    }
    fn bin(&mut self, seg: usize) {
        let mut last = usize::MAX;
        for p in self.segs[seg].curve.pts.clone() {
            let b = self.bin_at(p.into());
            if b != last && !self.bins[b].contains(&(seg as u32)) {
                self.bins[b].push(seg as u32);
            }
            last = b;
        }
    }
    fn unbin(&mut self, seg: usize) {
        for p in self.segs[seg].curve.pts.clone() {
            let b = self.bin_at(p.into());
            self.bins[b].retain(|s| *s != seg as u32);
        }
    }
    fn bin_at(&self, p: Vec2) -> usize {
        let q = (p - self.from) / BIN;
        let (i, j) = ((q.x.max(0.0) as usize).min(self.size.0 - 1), (q.y.max(0.0) as usize).min(self.size.1 - 1));
        j * self.size.0 + i
    }
    /// Stücke, die in diesem Umkreis liegen könnten, jedes einmal
    pub fn about(&self, p: Vec2, r: f32) -> Vec<u32> {
        let r = Vec2::splat(r + BIN * 0.25);
        let (a, b) = (self.bin_at(p - r), self.bin_at(p + r));
        let mut out = vec![];
        for j in a / self.size.0..=b / self.size.0 {
            for i in a % self.size.0..=b % self.size.0 {
                out.extend_from_slice(&self.bins[j * self.size.0 + i]);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
    pub fn nearest(&self, p: Vec2, r: f32) -> Option<Hit> {
        let mut best: Option<(f32, u32, f32)> = None;
        for g in self.about(p, r) {
            let (s, d) = self.segs[g as usize].curve.nearest(p);
            if d <= r && best.is_none_or(|b| d < b.0) {
                best = Some((d, g, s));
            }
        }
        let (dist, seg, s) = best?;
        let (at, dir) = self.segs[seg as usize].curve.look(s);
        Some(Hit { spot: Spot { seg, s }, at, dir, dist })
    }
    pub fn len(&self, seg: u32) -> f32 {
        self.segs[seg as usize].curve.len()
    }
    pub fn is_empty(&self) -> bool {
        !self.segs.iter().any(|s| s.live)
    }
    pub fn desc(&self, seg: u32) -> &RoadDesc {
        &self.kinds[self.segs[seg as usize].kind as usize]
    }
    /// Kreuzung, zu der eine Kante führt
    #[inline]
    pub fn head(&self, edge: u32) -> u32 {
        self.segs[edge as usize / 2].ends[1 - (edge & 1) as usize]
    }
    /// Kreuzung, an der sie beginnt
    #[inline]
    pub fn tail(&self, edge: u32) -> u32 {
        self.segs[edge as usize / 2].ends[(edge & 1) as usize]
    }
    pub fn live(&self) -> impl Iterator<Item = (u32, &Seg)> {
        self.segs.iter().enumerate().filter(|s| s.1.live).map(|s| (s.0 as u32, s.1))
    }
    /// Metergleiche Länge: Auf schnellen Straßen ist es kürzer
    pub fn cost(&self, seg: u32) -> f32 {
        self.len(seg) / self.desc(seg).speed.max(0.05)
    }
    /// Zusammenhängende Straßen haben dieselbe Zahl, je Kreuzung
    pub fn parts(&self) -> Vec<u32> {
        let mut own: Vec<u32> = (0..self.nodes.len() as u32).collect();
        fn root(own: &mut [u32], mut i: u32) -> u32 {
            while own[i as usize] != i {
                own[i as usize] = own[own[i as usize] as usize];
                i = own[i as usize];
            }
            i
        }
        for s in self.segs.iter().filter(|s| s.live) {
            let (a, b) = (root(&mut own, s.ends[0]), root(&mut own, s.ends[1]));
            own[a.max(b) as usize] = a.min(b);
        }
        (0..own.len() as u32).map(|i| root(&mut own, i)).collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    /// Ein Gitter aus Straßen mit `n` mal `n` Kreuzungen, 60 m auseinander
    pub fn grid(n: usize) -> Roads {
        let w = n as f32 * 60.0;
        let g = Ground::new([-60.0, -60.0, w, w], 4.0);
        let mut r = Roads::new(&g, vec![("lane".into(), RoadDesc::default())]);
        for i in 0..n {
            let k = i as f32 * 60.0;
            r.add(0, &Curve::along(&[Vec2::new(k, 0.0), Vec2::new(k, w - 60.0)])).unwrap();
        }
        for i in 0..n {
            let k = i as f32 * 60.0;
            r.add(0, &Curve::along(&[Vec2::new(0.0, k), Vec2::new(w - 60.0, k)])).unwrap();
        }
        r
    }
    #[test]
    fn kinds_are_found_again_by_name() {
        let mut r = grid(2);
        (r.names, r.kinds) = (vec!["alley".into(), "lane".into()], vec![RoadDesc::default(); 2]);
        assert!(r.rename(&["lane".into()]).is_empty());
        assert!(r.segs.iter().all(|s| s.kind == 1));
        // Ein alter Stand ohne Namen, und eine Art, die es nicht mehr gibt
        r.kinds.truncate(1);
        assert!(r.rename(&[]).is_empty() && r.segs.iter().all(|s| s.kind == 0));
        assert_eq!(r.rename(&["ditch".into()]), ["ditch"]);
    }
    #[test]
    fn crossings_are_made() {
        let r = grid(4);
        let live = r.live().count();
        assert_eq!((r.nodes.iter().filter(|n| !n.out.is_empty()).count(), live), (16, 24));
        assert!(r.live().all(|s| (s.1.curve.len() - 60.0).abs() < 0.1));
        assert!(r.parts().iter().all(|p| *p == 0));
        let h = r.nearest(Vec2::new(33.0, 64.0), 20.0).unwrap();
        assert!((h.dist - 4.0).abs() < 0.01 && h.at.distance(Vec2::new(33.0, 60.0)) < 0.01);
        assert!(r.nearest(Vec2::new(30.0, 30.0), 10.0).is_none());
    }
}
