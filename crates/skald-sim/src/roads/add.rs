//! Straßen bauen und abreißen. Wo eine neue eine alte trifft, entsteht eine Kreuzung.
use super::{Curve, Node, Roads, Seg};
use anyhow::{Result, bail, ensure};
use glam::Vec2;

/// Näher als das an einer Kreuzung oder Straße: Man meint sie
pub const SNAP: f32 = 4.0;

/// Ein altes Stück wurde geteilt: Was hinter `at` lag, liegt jetzt auf `new`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub seg: u32,
    pub at: f32,
    pub new: u32,
}
impl Roads {
    /// Neue Stücke und was dabei geteilt wurde
    pub fn add(&mut self, kind: u32, line: &Curve) -> Result<(Vec<u32>, Vec<Split>)> {
        let mut splits = vec![];
        let line = self.snapped(line);
        ensure!(line.len() > 2.0, "too short for a street");
        let before = self.clone();
        let mut cuts: Vec<(f32, Vec2)> = vec![(0.0, line.at(0.0)), (line.len(), line.at(line.len()))];
        for (_, s) in self.live() {
            cuts.extend(s.curve.crossings(&line).into_iter().map(|c| (c.1, line.at(c.1))));
        }
        // Auch wo sie eine Kreuzung nur streift
        for n in self.nodes.iter().filter(|n| !n.out.is_empty()) {
            let (s, d) = line.nearest(n.at.into());
            if d < SNAP * 0.6 {
                cuts.push((s, n.at.into()));
            }
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.dedup_by(|b, a| b.0 - a.0 < SNAP * 0.6);
        // Neue Kreuzungen haben noch keine Straße und sehen darum aus wie freie Plätze
        let mut mine = vec![];
        let nodes: Vec<u32> = cuts.iter().map(|c| self.node(c.1, &mut mine, &mut splits)).collect();
        let mut new = vec![];
        for k in 1..cuts.len() {
            let (a, b) = (nodes[k - 1], nodes[k]);
            if a == b {
                continue;
            }
            let mut part = line.part(cuts[k - 1].0, cuts[k].0);
            let last = part.pts.len() - 1;
            (part.pts[0], part.pts[last]) = (self.nodes[a as usize].at, self.nodes[b as usize].at);
            if !self.exists(a, b, &part) {
                new.push(self.join(kind, a, b, part));
            }
        }
        if new.is_empty() {
            *self = before;
            bail!("there is a street already");
        }
        self.version += 1;
        Ok((new, splits))
    }
    /// Enden auf vorhandene Straßen gezogen
    pub fn snapped(&self, line: &Curve) -> Curve {
        let mut c = line.clone();
        let last = c.pts.len() - 1;
        for i in [0, last] {
            let p = Vec2::from(c.pts[i]);
            let near = |n: &&Node| !n.out.is_empty() && p.distance(n.at.into()) < SNAP;
            if let Some(n) = self.nodes.iter().find(near) {
                c.pts[i] = n.at;
            } else if let Some(h) = self.nearest(p, SNAP + 2.0) {
                c.pts[i] = h.at.into();
            }
        }
        let pts: Vec<Vec2> = c.pts.iter().map(|p| Vec2::from(*p)).collect();
        Curve::along(&pts)
    }
    fn exists(&self, a: u32, b: u32, c: &Curve) -> bool {
        let mid = c.at(c.len() * 0.5);
        self.nodes[a as usize].out.iter().any(|e| {
            let near = self.segs[*e as usize / 2].curve.nearest(mid).1 < SNAP;
            self.head(*e) == b && near
        })
    }
    /// Kreuzung an dieser Stelle: vorhandene, ein geteiltes Stück oder eine neue
    fn node(&mut self, p: Vec2, mine: &mut Vec<usize>, splits: &mut Vec<Split>) -> u32 {
        let near = |n: &Node| !n.out.is_empty() && p.distance(n.at.into()) < SNAP * 0.6;
        if let Some(i) = self.nodes.iter().position(near) {
            return i as u32;
        }
        let h = self.nearest(p, 0.5);
        let free = self.nodes.iter().enumerate().position(|(i, n)| n.out.is_empty() && !mine.contains(&i));
        let n = free.unwrap_or_else(|| {
            self.nodes.push(Node::default());
            self.nodes.len() - 1
        });
        mine.push(n);
        self.nodes[n] = Node { at: p.into(), out: vec![] };
        if let Some(h) = h {
            self.split(h.spot.seg, h.spot.s, n as u32, splits);
        }
        n as u32
    }
    fn split(&mut self, seg: u32, at: f32, n: u32, splits: &mut Vec<Split>) {
        let old = self.segs[seg as usize].clone();
        self.unbin(seg as usize);
        let (mut a, mut b) = (old.curve.part(0.0, at), old.curve.part(at, old.curve.len()));
        let last = a.pts.len() - 1;
        (a.pts[last], b.pts[0]) = (self.nodes[n as usize].at, self.nodes[n as usize].at);
        let s = &mut self.segs[seg as usize];
        (s.curve, s.ends[1]) = (a, n);
        self.bin(seg as usize);
        self.nodes[old.ends[1] as usize].out.retain(|e| *e != seg * 2 + 1);
        self.nodes[n as usize].out.push(seg * 2 + 1);
        let new = self.join(old.kind, n, old.ends[1], b);
        splits.push(Split { seg, at, new });
    }
    fn join(&mut self, kind: u32, a: u32, b: u32, curve: Curve) -> u32 {
        let i = self.segs.iter().position(|s| !s.live).unwrap_or_else(|| {
            self.segs.push(Seg::default());
            self.segs.len() - 1
        });
        self.segs[i] = Seg { kind, ends: [a, b], curve, live: true };
        self.bin(i);
        self.nodes[a as usize].out.push(i as u32 * 2);
        self.nodes[b as usize].out.push(i as u32 * 2 + 1);
        i as u32
    }
    pub fn remove(&mut self, seg: u32) {
        self.unbin(seg as usize);
        let s = &mut self.segs[seg as usize];
        s.live = false;
        for n in s.ends {
            self.nodes[n as usize].out.retain(|e| *e / 2 != seg);
        }
        self.version += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::grid;
    use super::*;
    #[test]
    fn a_street_that_ends_on_another_divides_it() {
        let mut r = grid(2);
        let (new, splits) = r.add(0, &Curve::along(&[Vec2::new(31.0, 2.5), Vec2::new(31.0, 40.0)])).unwrap();
        assert_eq!((new.len(), splits.len()), (1, 1));
        let s = splits[0];
        assert!((r.len(s.seg) + r.len(s.new) - 60.0).abs() < 0.1 && (s.at - 31.0).abs() < 0.2);
        assert!(r.parts().iter().all(|p| *p == 0));
        let err = r.add(0, &Curve::along(&[Vec2::new(31.0, 0.0), Vec2::new(31.0, 40.0)])).unwrap_err();
        assert!(err.to_string().contains("already"));
        r.remove(new[0]);
        assert_eq!(r.live().count(), 5);
        assert!(r.nearest(Vec2::new(31.0, 30.0), 5.0).is_none());
    }
}
