use super::{Vertex, hierarchy::Surface, parts::loose};
use glam::Vec3;
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::OnceLock,
};

const LARGE: usize = 200_000;
const ENOUGH: f32 = 0.985;
const RING: f32 = 0.25;
const NONE: u32 = u32::MAX;

pub(super) struct Fill<'a> {
    pub verts: &'a [Vertex],
    pub pos_id: &'a [u32],
    pub parts: Vec<Part>,
    of: Vec<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
}

pub(super) struct Part {
    pub idx: Vec<u32>,
    pub size: Size,
    rings: HashMap<u32, Vec3>,
    pub mid: Vec3,
    reach: f32,
    deep: f32,
    ways: OnceLock<HashMap<u32, Vec3>>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Size {
    pub area: f32,
    pub volume: f32,
    open: Vec3,
}
impl Size {
    fn of(tris: impl Iterator<Item = [Vec3; 3]>, mid: Vec3) -> Self {
        tris.fold(Self::default(), |s, t| {
            let [a, b, c] = t.map(|p| p - mid);
            let n = (b - a).cross(c - a) * 0.5;
            Self { area: s.area + n.length(), volume: s.volume + a.dot(b.cross(c)) / 6.0, open: s.open + n }
        })
    }
}

impl Part {
    fn of(idx: Vec<u32>, s: &Surface) -> Option<Self> {
        let at = |i: &u32| Vec3::from(s.verts[*i as usize].pos);
        let (lo, hi) = idx.iter().map(at).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let mid = (lo + hi) * 0.5;
        let reach = idx.iter().map(at).map(|p| p.distance(mid)).fold(0.0, f32::max);
        let place = |i: u32| at(&i);
        let rings = rings(&open(&idx, s.pos_id), place, reach * RING)?;
        let lids = lids(&idx, s.pos_id, &rings);
        let size = Size::of(corners(&idx, s.verts).chain(lids.iter().map(|l| l.corners(place))), mid);
        let deep = size.volume * 2.0 / size.area.max(1e-12);
        let solid = size.open.length() < size.area * 0.01 && deep > reach * 1e-4;
        solid.then(|| Self { idx, size, rings, mid, reach, deep, ways: OnceLock::new() })
    }
    fn ways(&self, places: &[u32], s: &Fill) -> HashMap<u32, Vec3> {
        let mut out: HashMap<u32, Vec3> = places.iter().map(|p| (*p, Vec3::ZERO)).collect();
        let tris: Vec<([Vec3; 3], Vec3)> =
            corners(&self.idx, s.verts).map(|t| (t, (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero())).collect();
        for (i, (t, n)) in self.idx.chunks_exact(3).zip(&tris) {
            for k in 0..3 {
                if let Some(sum) = out.get_mut(&s.pos_id[i[k] as usize]) {
                    let (a, b) = (t[(k + 1) % 3] - t[k], t[(k + 2) % 3] - t[k]);
                    *sum += *n * a.normalize_or_zero().dot(b.normalize_or_zero()).clamp(-1.0, 1.0).acos();
                }
            }
        }
        out.into_par_iter()
            .map(|(p, sum)| {
                let n = sum.normalize_or_zero();
                (p, n * ball(s.verts[p as usize].pos.into(), n, self.deep, &tris) * 0.5)
            })
            .collect()
    }
}

impl<'a> Fill<'a> {
    pub fn new(idx: &[u32], s: &Surface<'a>, on: bool) -> Self {
        let mut out =
            Self { verts: s.verts, pos_id: s.pos_id, parts: vec![], of: vec![], lo: Vec3::MAX, hi: Vec3::MIN };
        if !on {
            return out;
        }
        let free = |p: &Vec<u32>| p.len() <= LARGE * 3 && !p.iter().any(|i| s.fixed[s.pos_id[*i as usize] as usize]);
        let parts = loose(idx, s.pos_id).into_par_iter().filter(free);
        out.parts = parts.filter_map(|p| Part::of(p, s)).collect();
        if out.parts.is_empty() {
            return out;
        }
        out.of = vec![NONE; s.verts.len()];
        for (k, p) in out.parts.iter().enumerate() {
            p.idx.iter().for_each(|i| out.of[s.pos_id[*i as usize] as usize] = k as u32);
        }
        for v in s.verts {
            (out.lo, out.hi) = (out.lo.min(v.pos.into()), out.hi.max(v.pos.into()));
        }
        out
    }

    pub fn count<'b>(&self, level: impl Iterator<Item = &'b [u32]>) -> Vec<u32> {
        let mut n = vec![0; self.parts.len()];
        if n.is_empty() {
            return n;
        }
        for t in level.flat_map(|l| l.chunks_exact(3)) {
            if let Some(n) = n.get_mut(self.part(t) as usize) {
                *n += 1;
            }
        }
        n
    }
    pub fn part(&self, t: &[u32]) -> u32 {
        self.of[self.pos_id[t[0] as usize] as usize]
    }

    pub fn group(&self, from: &[u32], to: &[u32], all: &[u32], err: f32) -> Vec<(u32, Vec3)> {
        if self.parts.is_empty() {
            return vec![];
        }
        let mut here: BTreeMap<u32, u32> = BTreeMap::new();
        from.chunks_exact(3).for_each(|t| *here.entry(self.part(t)).or_default() += 1);
        let mut kept: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for t in to.chunks_exact(3) {
            let k = self.part(t);
            if k != NONE && here.get(&k) == Some(&all[k as usize]) {
                kept.entry(k).or_default().extend_from_slice(t);
            }
        }
        kept.iter().flat_map(|(k, idx)| self.filled(&self.parts[*k as usize], idx, err)).collect()
    }

    fn filled(&self, p: &Part, idx: &[u32], err: f32) -> Vec<(u32, Vec3)> {
        let mine: BTreeSet<u32> = idx.iter().copied().collect();
        let still = || mine.iter().map(|i| (*i, Vec3::from(self.verts[*i as usize].pos))).collect::<Vec<_>>();
        let lids = lids(idx, self.pos_id, &p.rings);
        let ends = lids.iter().map(|l| l.corners(|i| self.verts[i as usize].pos.into()));
        let plain = Size::of(corners(idx, self.verts).chain(ends), p.mid);
        if plain.area > p.size.area * ENOUGH || plain.volume > p.size.volume * ENOUGH {
            return still();
        }
        let ways = p.ways.get_or_init(|| {
            let places: BTreeSet<u32> = mine.iter().map(|i| self.pos_id[*i as usize]).collect();
            p.ways(&places.into_iter().collect::<Vec<_>>(), self)
        });
        let at = |i: u32, share: f32| {
            let way = ways.get(&self.pos_id[i as usize]).copied().unwrap_or(Vec3::ZERO);
            let q = Vec3::from(self.verts[i as usize].pos) + way.clamp_length_max(err) * share;
            (p.mid + (q - p.mid).clamp_length_max(p.reach)).clamp(self.lo, self.hi)
        };
        let full = |share: f32| {
            let ends = lids.iter().map(|l| l.corners(|i| at(i, share)));
            let s = Size::of(idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| at(t[k], share))).chain(ends), p.mid);
            s.area > p.size.area || s.volume > p.size.volume
        };
        let (mut low, mut high) = (0.0, 1.0);
        if !full(high) {
            low = high;
        }
        while high - low > 0.01 {
            let half = (low + high) * 0.5;
            if full(half) { high = half } else { low = half }
        }
        mine.iter().map(|i| (*i, at(*i, low))).collect()
    }
}

pub(super) fn corners(idx: &[u32], verts: &[Vertex]) -> impl Iterator<Item = [Vec3; 3]> {
    idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| verts[t[k] as usize].pos.into()))
}

struct Lid {
    from: u32,
    to: u32,
    mid: Vec3,
}
impl Lid {
    fn corners(&self, at: impl Fn(u32) -> Vec3) -> [Vec3; 3] {
        [at(self.to), at(self.from), self.mid]
    }
}

fn lids(idx: &[u32], pos_id: &[u32], rings: &HashMap<u32, Vec3>) -> Vec<Lid> {
    if rings.is_empty() {
        return vec![];
    }
    let edges = open(idx, pos_id).into_iter();
    let same = |(from, to): (u32, u32)| {
        let mid = *rings.get(&from)?;
        (rings.get(&to) == Some(&mid)).then_some(Lid { from, to, mid })
    };
    edges.filter_map(same).collect()
}

fn rings(edges: &[(u32, u32)], at: impl Fn(u32) -> Vec3, most: f32) -> Option<HashMap<u32, Vec3>> {
    let next: HashMap<u32, u32> = edges.iter().copied().collect();
    let ends: HashSet<u32> = edges.iter().map(|e| e.1).collect();
    if next.len() < edges.len() || ends.len() < edges.len() {
        return None;
    }
    let mut out = HashMap::new();
    for (first, _) in edges {
        if out.contains_key(first) {
            continue;
        }
        let (mut ring, mut p) = (vec![*first], *next.get(first)?);
        while p != *first {
            ring.push(p);
            p = *next.get(&p)?;
        }
        let mid = ring.iter().map(|i| at(*i)).sum::<Vec3>() / ring.len() as f32;
        if ring.iter().any(|i| at(*i).distance(mid) > most) {
            return None;
        }
        out.extend(ring.into_iter().map(|i| (i, mid)));
    }
    Some(out)
}

fn open(idx: &[u32], pos_id: &[u32]) -> Vec<(u32, u32)> {
    let mut turns: HashMap<(u32, u32), i32> = HashMap::new();
    for t in idx.chunks_exact(3) {
        for k in 0..3 {
            let (a, b) = (pos_id[t[k] as usize], pos_id[t[(k + 1) % 3] as usize]);
            *turns.entry((a.min(b), a.max(b))).or_default() += (a < b) as i32 - (a > b) as i32;
        }
    }
    let edge = |((a, b), n): ((u32, u32), i32)| {
        std::iter::repeat_n(if n > 0 { (a, b) } else { (b, a) }, n.unsigned_abs() as usize)
    };
    let mut out: Vec<(u32, u32)> = turns.into_iter().flat_map(edge).collect();
    out.sort_unstable();
    out
}

fn ball(p: Vec3, n: Vec3, most: f32, tris: &[([Vec3; 3], Vec3)]) -> f32 {
    let mut r = most;
    for (t, _) in tris.iter().filter(|(_, m)| m.dot(n) < -0.2) {
        for _ in 0..4 {
            let mid = p - n * r;
            let q = closest(mid, t);
            let (d, deep) = (p - q, (p - q).dot(n));
            if q.distance(mid) > r * 0.999 || deep <= 0.0 {
                break;
            }
            r = d.length_squared() / (deep * 2.0);
        }
    }
    r
}

fn closest(p: Vec3, [a, b, c]: &[Vec3; 3]) -> Vec3 {
    let (ab, ac) = (b - a, c - a);
    let on = |q: &Vec3| (ab.dot(p - q), ac.dot(p - q));
    let ((a1, a2), (b1, b2), (c1, c2)) = (on(a), on(b), on(c));
    if a1 <= 0.0 && a2 <= 0.0 {
        return *a;
    }
    if b1 >= 0.0 && b2 <= b1 {
        return *b;
    }
    if c2 >= 0.0 && c1 <= c2 {
        return *c;
    }
    let (u, v, w) = (b1 * c2 - c1 * b2, c1 * a2 - a1 * c2, a1 * b2 - b1 * a2);
    if w <= 0.0 && a1 >= 0.0 && b1 <= 0.0 {
        return a + ab * (a1 / (a1 - b1));
    }
    if v <= 0.0 && a2 >= 0.0 && c2 <= 0.0 {
        return a + ac * (a2 / (a2 - c2));
    }
    if u <= 0.0 && b2 >= b1 && c1 >= c2 {
        return b + (c - b) * ((b2 - b1) / ((b2 - b1) + (c1 - c2)));
    }
    a + (ab * v + ac * w) / (u + v + w)
}
