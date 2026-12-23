//! Baum über allen Gruppen eines Netzes. Die Karte steigt nur dort hinab, wo etwas zu sehen und fein genug ist: Ein Netz
//! aus Millionen Dreiecken kostet so viel wie sein sichtbarer Teil.
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// Kinder je Knoten: so viele prüft eine Rechengruppe
pub const FAN: usize = 32;
/// Kennung in `count`: Die Kinder sind Cluster
pub const LEAF: u32 = 1 << 31;

/// Knoten oder Gruppe. Gegenstück: `Node` in shaders/common.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct Node {
    /// Hülle von allem darunter
    pub sphere: [f32; 4],
    /// Hülle und Fehler, ab denen die gröbere Fassung genügt
    pub lod_sphere: [f32; 4],
    pub error: f32,
    /// Erstes Kind: Knoten, oder Cluster des Blocks
    pub first: u32,
    pub count: u32,
    /// Gruppen: ihre Seite, [`super::HERE`] = liegt immer auf der Karte
    pub page: u32,
}

pub fn ball(s: &[f32; 4]) -> (Vec3, f32) {
    (Vec3::new(s[0], s[1], s[2]), s[3])
}
/// Kugel um Kugeln
pub fn hull<'a>(all: impl Iterator<Item = &'a [f32; 4]> + Clone) -> [f32; 4] {
    let (lo, hi) = all.clone().map(ball).fold((Vec3::MAX, Vec3::MIN), |(l, h), (c, r)| (l.min(c - r), h.max(c + r)));
    let c = (lo + hi) * 0.5;
    let r = all.map(ball).map(|(o, r)| c.distance(o) + r).fold(0.0, f32::max);
    // Rundung darf nichts herausragen lassen
    [c.x, c.y, c.z, r * 1.0001]
}

struct Tree {
    node: Node,
    kids: Vec<Tree>,
}
impl Tree {
    fn over(kids: Vec<Tree>) -> Self {
        let node = Node {
            sphere: hull(kids.iter().map(|k| &k.node.sphere)),
            lod_sphere: hull(kids.iter().map(|k| &k.node.lod_sphere)),
            error: kids.iter().map(|k| k.node.error).fold(0.0, f32::max),
            ..Default::default()
        };
        Self { node, kids }
    }
}

/// `levels`: Gruppen je Stufe, benachbarte hintereinander. Liefert alle Knoten, die Wurzel zuerst, und die Zahl der
/// Schritte von ihr bis zu den Gruppen.
pub fn tree(levels: Vec<Vec<Node>>) -> (Vec<Node>, u32) {
    let leaf = |node| Tree { node, kids: vec![] };
    let mut rows: Vec<Vec<Tree>> = levels.into_iter().map(|l| l.into_iter().map(leaf).collect()).collect();
    // Stufen bleiben getrennt, solange es geht: Ferne Dinge schneiden damit alles Feine auf einmal ab
    while rows.iter().map(Vec::len).sum::<usize>() > FAN {
        let most = rows.iter().map(Vec::len).max().unwrap();
        if most == 1 {
            rows = vec![rows.into_iter().flatten().collect()];
            continue;
        }
        for r in rows.iter_mut().filter(|r| r.len() * 4 > most && r.len() > 1) {
            let mut old = std::mem::take(r).into_iter();
            loop {
                let kids: Vec<_> = old.by_ref().take(FAN).collect();
                if kids.is_empty() {
                    break;
                }
                r.push(if kids.len() == 1 { kids.into_iter().next().unwrap() } else { Tree::over(kids) });
            }
        }
    }
    flatten(Tree::over(rows.into_iter().flatten().collect()))
}

fn flatten(root: Tree) -> (Vec<Node>, u32) {
    let mut out = vec![root.node];
    let mut row = vec![(0usize, root.kids)];
    let mut depth = 0;
    while !row.is_empty() {
        depth += 1;
        let mut next = vec![];
        for (at, kids) in row {
            (out[at].first, out[at].count) = (out.len() as u32, kids.len() as u32);
            for k in kids {
                if !k.kids.is_empty() {
                    next.push((out.len(), k.kids));
                }
                out.push(k.node);
            }
        }
        row = next;
    }
    (out, depth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_hangs_in_the_tree_once() {
        for n in [1usize, 20, 33, 5000] {
            let mut levels = vec![];
            let mut k = 0;
            let mut m = n;
            while m > 0 {
                levels.push(
                    (0..m)
                        .map(|i| {
                            k += 1;
                            let s = [i as f32, (i % 7) as f32, 0.0, 1.0];
                            Node { sphere: s, lod_sphere: s, error: m as f32, first: k, count: LEAF | 3, page: 0 }
                        })
                        .collect::<Vec<_>>(),
                );
                m /= 2;
            }
            let (all, depth) = tree(levels);
            let mut seen = vec![0; k as usize + 1];
            let mut todo = vec![(0usize, 1)];
            while let Some((i, d)) = todo.pop() {
                let p = all[i];
                assert!(p.count as usize <= FAN && d <= depth);
                for c in p.first as usize..(p.first + p.count) as usize {
                    let q = all[c];
                    assert!(q.error <= p.error);
                    assert!(ball(&p.sphere).0.distance(ball(&q.sphere).0) + q.sphere[3] <= p.sphere[3] * 1.001);
                    if q.count & LEAF != 0 { seen[q.first as usize] += 1 } else { todo.push((c, d + 1)) }
                }
            }
            assert!(seen[1..].iter().all(|s| *s == 1), "{n}");
            assert!(depth <= 4, "{n}: depth {depth}");
        }
    }
}
