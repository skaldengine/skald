//! Rechennetz: Punkte mit gleichmäßigem Abstand auf der Oberfläche. Doppelt gelegter Stoff wird dabei eine Lage.
use super::Knot;
use crate::{RawMesh, Vertex};
use glam::Vec3;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Punkte im Raum schnell finden
pub(super) struct Grid {
    size: f32,
    cells: HashMap<[i32; 3], Vec<u32>>,
}
impl Grid {
    pub fn new(size: f32) -> Self {
        Self { size, cells: HashMap::new() }
    }
    fn cell(&self, p: Vec3) -> [i32; 3] {
        (p / self.size).floor().to_array().map(|x| x as i32)
    }
    pub fn put(&mut self, p: Vec3, k: u32) {
        self.cells.entry(self.cell(p)).or_default().push(k);
    }
    /// Alle in den 27 Zellen um `p`
    pub fn near(&self, p: Vec3) -> impl Iterator<Item = u32> + '_ {
        let c = self.cell(p);
        (0..27).flat_map(move |k| {
            let at = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
            self.cells.get(&at).into_iter().flatten().copied()
        })
    }
}

/// Mehr Teile hat kein Stoff, dessen Punkte noch erlaubt sind, auch nicht in vielen Lagen
const PARTS: usize = 6_000_000;

/// Dreiecke so weit teilen, dass keine Kante länger ist als `most`. `None`: Es wären zu viele, etwa weil das Modell in
/// Zentimetern statt Metern kam. Ohne diese Grenze füllten sie den ganzen Speicher
fn dense(raw: &RawMesh, of: impl Fn(u32) -> bool, most: f32) -> Option<Vec<[(Vec3, u32); 3]>> {
    let corner = |i: u32| (Vec3::from(raw.vertices[i as usize].pos), i);
    let tris = raw.indices.chunks_exact(3).zip(&raw.tri_material).filter(|(_, m)| of(**m));
    let mut todo: Vec<[(Vec3, u32); 3]> = tris.map(|(t, _)| [corner(t[0]), corner(t[1]), corner(t[2])]).collect();
    let mut out = vec![];
    while let Some(t) = todo.pop() {
        if out.len() + todo.len() > PARTS {
            return None;
        }
        let len = |k: usize| t[k].0.distance_squared(t[(k + 1) % 3].0);
        let k = (0..3).max_by(|a, b| len(*a).total_cmp(&len(*b))).unwrap();
        if len(k) <= most * most {
            out.push(t);
            continue;
        }
        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
        // Die Knochen kommen von der ersten Ecke, das ist fein genug
        let m = ((a.0 + b.0) * 0.5, a.1);
        todo.push([a, m, c]);
        todo.push([m, b, c]);
    }
    Some(out)
}

/// Punkte und Dreiecke des Rechennetzes. `None`: Der Stoff ist viel zu groß für diesen Abstand
pub(super) fn knots(raw: &RawMesh, of: impl Fn(u32) -> bool, spacing: f32) -> Option<(Vec<Knot>, Vec<[u32; 3]>)> {
    let tris = dense(raw, of, spacing * 0.34)?;
    let key = |p: Vec3| (p * 1e4).round().to_array().map(|x| x as i32);
    // Ränder zuerst, sonst wird der Saum krumm
    let mut edges: HashMap<_, u32> = HashMap::new();
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (key(t[k].0), key(t[(k + 1) % 3].0));
            *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += 1;
        }
    }
    let rim: HashSet<[i32; 3]> = edges.iter().filter(|e| *e.1 == 1).flat_map(|e| [e.0.0, e.0.1]).collect();
    let mut all: BTreeMap<[i32; 3], (Vec3, u32)> = BTreeMap::new();
    for (p, i) in tris.iter().flatten() {
        all.entry(key(*p)).or_insert((*p, *i));
    }
    let (first, rest): (Vec<_>, Vec<_>) = all.iter().partition(|(k, _)| rim.contains(*k));
    let mut grid = Grid::new(spacing);
    let mut knots: Vec<Knot> = vec![];
    for (_, (p, i)) in first.into_iter().chain(rest) {
        let free = grid.near(*p).all(|k| Vec3::from(knots[k as usize].pos).distance(*p) > spacing * 0.8);
        if free {
            grid.put(*p, knots.len() as u32);
            let s = raw.skin.get(*i as usize).copied().unwrap_or_default();
            knots.push(Knot { pos: (*p).into(), joints: s.joints, weights: s.weights });
        }
    }
    // Jede Ecke gehört zum nächsten Punkt. Wo drei Gebiete zusammenstoßen, entsteht ein Dreieck.
    let nearest = |p: Vec3| {
        let far = |k: &u32| Vec3::from(knots[*k as usize].pos).distance_squared(p);
        grid.near(p).min_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b))).unwrap_or(0)
    };
    let owner: HashMap<[i32; 3], u32> = all.iter().map(|(k, (p, _))| (*k, nearest(*p))).collect();
    let mut have = HashSet::new();
    let mut out = vec![];
    for t in &tris {
        let k = t.map(|c| owner[&key(c.0)]);
        if k[0] == k[1] || k[1] == k[2] || k[0] == k[2] {
            continue;
        }
        let mut s = k;
        s.sort();
        if have.insert(s) {
            out.push(k);
        }
    }
    Some((knots, out))
}

/// Lage eines Punktes auf einem Dreieck, auf seine Fläche geklemmt
pub(super) fn bary(p: Vec3, [a, b, c]: [Vec3; 3]) -> [f32; 3] {
    let (u, v, w) = (b - a, c - a, p - a);
    let (uu, uv, vv, wu, wv) = (u.dot(u), u.dot(v), v.dot(v), w.dot(u), w.dot(v));
    let d = (uu * vv - uv * uv).max(1e-12);
    let (y, z) = ((vv * wu - uv * wv) / d, (uu * wv - uv * wu) / d);
    let k = [1.0 - y - z, y, z].map(|x| x.max(0.0));
    let s: f32 = k.iter().sum();
    k.map(|x| x / s.max(1e-6))
}
pub(super) fn place(v: &Vertex) -> Vec3 {
    v.pos.into()
}
