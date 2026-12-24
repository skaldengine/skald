//! Der schnellste Weg durch das Netz, als Ecken für einen Fahrer.
use super::net::Net;
use glam::{Vec3, Vec3Swizzles};
use std::{cmp::Reverse, collections::BinaryHeap};

/// Abstand der Ecken, m
const STEP: f32 = 8.0;

impl Net {
    /// Von hier nach dort auf den Spuren, die in diese Richtung führen. `None`, wenn keine Straße dorthin führt
    pub fn route(&self, from: Vec3, to: Vec3, dir: Option<Vec3>) -> Option<Vec<Vec3>> {
        let (a, sa, _) = self.nearest(from, dir.map(|d| d.xz())).or_else(|| self.nearest(from, None))?;
        let (b, sb, _) = self.nearest(to, None)?;
        // Millisekunden bis zum Anfang jedes Glieds: ganze Zahlen, damit die Reihenfolge eindeutig ist
        let cost = |l: u32| {
            let p = &self.links[l as usize].path;
            (p.len / p.most(p.len * 0.5).max(1.0) * 1000.0) as u64 + 1
        };
        let mut best = vec![(u64::MAX, u32::MAX); self.links.len()];
        let mut heap = BinaryHeap::new();
        if a == b && sb >= sa {
            return Some(self.corners(&[a], sa, sb));
        }
        // Der Anfang zählt erst, wenn man im Kreis wieder dorthin kommt
        for n in &self.links[a as usize].next {
            best[*n as usize] = (0, a);
            heap.push(Reverse((0, *n)));
        }
        while let Some(Reverse((t, l))) = heap.pop() {
            if t > best[l as usize].0 {
                continue;
            }
            if l == b {
                let mut all = vec![b];
                let mut at = best[b as usize].1;
                while at != a {
                    if all.len() > self.links.len() {
                        return None;
                    }
                    all.push(at);
                    at = best[at as usize].1;
                }
                all.push(a);
                all.reverse();
                return Some(self.corners(&all, sa, sb));
            }
            let t = t + cost(l);
            for n in &self.links[l as usize].next {
                if t < best[*n as usize].0 {
                    best[*n as usize] = (t, l);
                    heap.push(Reverse((t, *n)));
                }
            }
        }
        None
    }
    fn corners(&self, all: &[u32], from: f32, to: f32) -> Vec<Vec3> {
        let mut out = vec![];
        for (k, l) in all.iter().enumerate() {
            let p = &self.links[*l as usize].path;
            let a = if k == 0 { from } else { 0.0 };
            let b = if k + 1 == all.len() { to } else { p.len };
            let n = ((b - a) / STEP).ceil().max(1.0) as usize;
            // Das Ende eines Glieds ist der Anfang des nächsten
            out.extend((0..n).map(|i| p.at(a + (b - a) * i as f32 / n as f32).0));
        }
        if let Some(l) = all.last() {
            out.push(self.links[*l as usize].path.at(to).0);
        }
        out
    }
}
