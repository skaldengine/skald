//! Was es in einer Stadt nur einmal gibt und sich selten ändert: Straßen, Zonen und die Bücher.
use super::DAMAGED;
use crate::{
    Sim,
    roads::{Node, Seg},
    town::{Books, Town},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// So viele Kreuzungen und Stücke Straße nimmt ein Gast höchstens an
const MOST: usize = 1 << 15;

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct TownNews {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    roads: Option<RoadNews>,
    /// Zone und wie viele Zellen am Stück
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zones: Option<Vec<(u8, u32)>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    books: Option<Books>,
}
#[derive(Debug, Serialize, Deserialize)]
struct RoadNews {
    version: u32,
    /// So viele gibt es jetzt
    count: [u32; 2],
    nodes: Vec<(u32, Node)>,
    segs: Vec<(u32, Seg)>,
}
/// Wann sich beim Server etwas davon zuletzt änderte
#[derive(Default)]
pub(super) struct Watch {
    version: Option<u32>,
    nodes: Vec<(u32, u32)>,
    segs: Vec<(u32, u32)>,
    zones: (Vec<u8>, u32),
    books: (Vec<u8>, u32),
}
fn number(all: impl Iterator<Item = u32>) -> u32 {
    let h = all.fold(1, |h: u64, v| (h ^ v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29));
    (h ^ h >> 32) as u32
}
/// Alles, was an einer Kreuzung und an einem Stück Straße anders werden kann
fn node(n: &Node) -> u32 {
    number(n.at.iter().map(|v| v.to_bits()).chain(n.out.iter().copied()))
}
fn seg(g: &Seg) -> u32 {
    let own = [g.kind, g.ends[0], g.ends[1], g.live as u32, g.curve.step.to_bits()];
    number(own.into_iter().chain(g.curve.pts.iter().flatten().map(|v| v.to_bits())))
}
/// Fingerabdruck und Zeit nachführen
fn mark<T>(marks: &mut Vec<(u32, u32)>, all: &[T], frame: u32, print: fn(&T) -> u32) {
    marks.resize(all.len(), (0, 0));
    for (m, v) in marks.iter_mut().zip(all) {
        let n = print(v);
        if m.1 == 0 || m.0 != n {
            *m = (n, frame);
        }
    }
}
fn since<T: Clone>(marks: &[(u32, u32)], all: &[T], seen: u32) -> Vec<(u32, T)> {
    let new = marks.iter().zip(all).enumerate().filter(|(_, (m, _))| m.1 > seen);
    new.map(|(k, (_, v))| (k as u32, v.clone())).collect()
}
impl Watch {
    /// `slow`: Auch in die Bücher sehen, dort ändert sich immer etwas
    pub fn look(&mut self, t: &Town, frame: u32, slow: bool) {
        if self.version != Some(t.roads.version) {
            self.version = Some(t.roads.version);
            mark(&mut self.nodes, &t.roads.nodes, frame, node);
            mark(&mut self.segs, &t.roads.segs, frame, seg);
        }
        if self.zones.1 == 0 || self.zones.0 != t.zones {
            self.zones = (t.zones.clone(), frame);
        }
        if slow || self.books.1 == 0 {
            let now = serde_json::to_vec(&t.books).unwrap_or_default();
            if self.books.1 == 0 || self.books.0 != now {
                self.books = (now, frame);
            }
        }
    }
    /// Alles, was jemand noch nicht weiß, der zuletzt bei `seen` dran war
    pub fn news(&self, t: &Town, seen: u32) -> Option<TownNews> {
        let (nodes, segs) = (since(&self.nodes, &t.roads.nodes, seen), since(&self.segs, &t.roads.segs, seen));
        let count = [t.roads.nodes.len() as u32, t.roads.segs.len() as u32];
        let roads = (!nodes.is_empty() || !segs.is_empty() || seen == 0).then_some(RoadNews {
            version: t.roads.version,
            count,
            nodes,
            segs,
        });
        let zones = (self.zones.1 > seen).then(|| {
            let runs = t.zones.chunk_by(|a, b| a == b);
            runs.map(|c| (c[0], c.len() as u32)).collect()
        });
        let books = (self.books.1 > seen).then(|| t.books.clone());
        (roads.is_some() || zones.is_some() || books.is_some()).then_some(TownNews { roads, zones, books })
    }
}
impl TownNews {
    /// Beim Gast
    pub fn take(self, s: &mut Sim) -> Result<()> {
        let cells = s.stage.ground.cells();
        let Some(t) = &mut s.town else { return Ok(()) };
        if let Some(r) = self.roads {
            let [nodes, segs] = r.count.map(|n| n as usize);
            // Weniger werden es nie: Auf jedes kann noch jemand unterwegs sein
            let (mut ends, mut all) = (t.roads.nodes.clone(), t.roads.segs.clone());
            ensure!((ends.len()..=MOST).contains(&nodes) && (all.len()..=MOST).contains(&segs), DAMAGED);
            ends.resize(nodes, Node::default());
            all.resize(segs, Seg::default());
            for (k, n) in r.nodes {
                ensure!((k as usize) < nodes, DAMAGED);
                ends[k as usize] = n;
            }
            for (k, g) in r.segs {
                ensure!((k as usize) < segs, DAMAGED);
                all[k as usize] = g;
            }
            ensure!(all.iter().all(|g| g.curve.is_sound()), DAMAGED);
            sound(&ends, &all, t.roads.kinds.len())?;
            t.lay(&mut s.stage, ends, all, r.version);
        }
        if let Some(z) = self.zones {
            let all = z.into_iter().flat_map(|(z, n)| std::iter::repeat_n(z, n as usize));
            t.zones = all.map(|z| if z as usize <= t.list.zones.len() { z } else { 0 }).take(cells).collect();
            t.zones.resize(cells, 0);
        }
        if let Some(b) = self.books {
            // Das bringt auch jede Reihe auf ihre Länge
            t.books = b.sorted(&t.list.goods, &t.list);
        }
        Ok(())
    }
}
/// Zeigt alles auf etwas, das es gibt?
pub(super) fn sound(nodes: &[Node], segs: &[Seg], kinds: usize) -> Result<()> {
    let (ends, edges) = (nodes.len() as u32, segs.len() as u32 * 2);
    for n in nodes {
        ensure!(n.out.iter().all(|e| *e < edges) && n.at.iter().all(|v| v.is_finite()), DAMAGED);
    }
    for g in segs {
        let real = !g.live || g.curve.is_sound();
        let known = g.ends.iter().all(|e| *e < ends) && (g.kind as usize) < kinds;
        ensure!(real && known, DAMAGED);
    }
    Ok(())
}
