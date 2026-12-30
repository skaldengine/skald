use super::{MAX_V, Vertex};
use glam::Vec3;
use std::collections::{HashMap, HashSet};

pub(super) fn part_size(idx: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let sum: f32 = loose(idx, pos_id).iter().map(|p| reach(p, verts) * p.len() as f32).sum();
    sum / idx.len().max(1) as f32
}

fn reach(part: &[u32], verts: &[Vertex]) -> f32 {
    let all = part.iter().map(|i| Vec3::from(verts[*i as usize].pos));
    let (lo, hi) = all.fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    lo.distance(hi) * 0.5
}

pub(super) fn limbs(idx: &[u32], verts: &[Vertex], pos_id: &[u32], least: f32) -> Option<[Vec<u32>; 2]> {
    let (large, small): (Vec<_>, Vec<_>) = loose(idx, pos_id).into_iter().partition(|p| reach(p, verts) > least);
    (large.len() > 1).then(|| [large.concat(), small.concat()])
}

pub(super) fn tufts(idx: &[u32], pos_id: &[u32]) -> Option<Vec<Vec<u32>>> {
    let parts = loose(idx, pos_id);
    let fits = |p: &Vec<u32>| p.len() <= MAX_V || p.iter().collect::<HashSet<_>>().len() <= MAX_V;
    let small = parts.iter().all(|p| p.len() / 3 <= 60 && fits(p));
    (parts.len() > 200 && small).then_some(parts)
}

pub(super) fn set_in(parts: &[Vec<u32>], pos_id: &[u32], fixed: &[bool]) -> bool {
    let held = |p: &&Vec<u32>| p.iter().all(|i| fixed[pos_id[*i as usize] as usize]);
    parts.iter().filter(held).count() * 2 > parts.len()
}

pub(super) fn loose(idx: &[u32], pos_id: &[u32]) -> Vec<Vec<u32>> {
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    let mut up: Vec<u32> = (0..pos_id.len() as u32).collect();
    for t in idx.chunks_exact(3) {
        let a = root(&mut up, pos_id[t[0] as usize]);
        for k in [1, 2] {
            let b = root(&mut up, pos_id[t[k] as usize]);
            up[b as usize] = a;
        }
    }
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut parts: Vec<Vec<u32>> = vec![];
    for t in idx.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        let s = *slot.entry(r).or_insert_with(|| {
            parts.push(vec![]);
            parts.len() - 1
        });
        parts[s].extend_from_slice(t);
    }
    parts
}

fn area(idx: &[u32], verts: &[Vertex]) -> f32 {
    idx.chunks_exact(3)
        .map(|t| {
            let v = [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].pos));
            (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5
        })
        .sum()
}

pub(super) fn missing(from: &[u32], to: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let (a, b) = (area(from, verts), area(to, verts));
    if b > a * 0.85 { 0.0 } else { ((a - b) / count(from, pos_id) as f32).sqrt() * 0.5 }
}

pub(super) fn gone(from: &[u32], to: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let of = pieces(from, pos_id);
    let sizes = |idx: &[u32]| {
        let mut all = HashMap::<u32, f32>::new();
        for t in idx.chunks_exact(3) {
            *all.entry(of[&pos_id[t[0] as usize]]).or_default() += area(t, verts);
        }
        all
    };
    let left = sizes(to);
    let lost = sizes(from).into_iter().filter(|(k, a)| left.get(k).copied().unwrap_or(0.0) < a * 0.75);
    lost.map(|(_, a)| a.sqrt() * 0.5).fold(0.0, f32::max)
}

fn count(idx: &[u32], pos_id: &[u32]) -> usize {
    pieces(idx, pos_id).into_values().collect::<HashSet<_>>().len().max(1)
}

pub(super) fn pieces(idx: &[u32], pos_id: &[u32]) -> HashMap<u32, u32> {
    fn root(up: &mut HashMap<u32, u32>, mut i: u32) -> u32 {
        while let Some(&n) = up.get(&i).filter(|n| **n != i) {
            i = n;
        }
        up.insert(i, i);
        i
    }
    let mut up: HashMap<u32, u32> = HashMap::new();
    for t in idx.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        for k in 1..3 {
            let p = pos_id[t[k] as usize];
            let q = root(&mut up, p);
            up.insert(q, r);
            up.insert(p, r);
        }
    }
    let all: Vec<u32> = up.keys().copied().collect();
    all.into_iter().map(|p| (p, root(&mut up, p))).collect()
}
