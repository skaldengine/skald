use super::{
    bones::Bones,
    creature::{back, joints, skeleton, up},
    source::{Place, Source},
};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Skeleton};
use skald_read::gltf::Doc;

const LEAST: f32 = 0.001;

pub fn turns(s: &Source, used: &[usize], f: &[Place]) -> Vec<Quat> {
    let turn = |i: &usize| (back() * f[*i].0 * s.rest[*i].0.inverse() * back().inverse()).normalize();
    used.iter().map(turn).collect()
}
pub fn apart(used: &[usize], skel: &Skeleton, turn: &[Quat], f: &[Place]) -> Vec<Vec3> {
    let from = |k: usize| match skel.parent[k] {
        p if p < 0 => Vec3::ZERO,
        p => turn[p as usize].inverse() * (back() * (f[used[k]].1 - f[used[p as usize]].1)),
    };
    (0..used.len()).map(from).collect()
}
pub fn size(skel: &Skeleton) -> f32 {
    let rest = skel.rest();
    let lo = rest.iter().fold(Vec3::MAX, |a, p| a.min(*p));
    let hi = rest.iter().fold(Vec3::MIN, |a, p| a.max(*p));
    (hi - lo).max_element().max(1e-6)
}
pub fn put(poses: &mut [BonePose], seen: Vec<Vec<Vec3>>, still: &[Vec3], skel: &Skeleton, carrier: &[usize]) {
    let n = skel.len();
    let unit = grown(still, &skel.offset);
    let free: Vec<bool> = (0..n).map(|k| skel.parent[k] >= 0 && !carrier.contains(&k)).collect();
    let slides = |v: Vec<Vec3>| -> Vec<Vec3> {
        let by = grown(&v, still);
        (0..n).map(|k| if free[k] { (v[k] / by - still[k]) / unit } else { Vec3::ZERO }).collect()
    };
    let mut all: Vec<Vec<Vec3>> = seen.into_iter().map(slides).collect();
    let least = LEAST * size(skel);
    let moves: Vec<bool> = (0..n).map(|k| all.iter().any(|v| v[k].length() > least)).collect();
    if !moves.contains(&true) {
        return;
    }
    for (p, v) in poses.iter_mut().zip(&mut all) {
        v.iter_mut().zip(&moves).filter(|(_, m)| !**m).for_each(|(s, _)| *s = Vec3::ZERO);
        p.slide = std::mem::take(v);
    }
}
fn grown(now: &[Vec3], was: &[Vec3]) -> f32 {
    let long = was.iter().map(|v| v.length()).fold(0.0, f32::max);
    let pairs = now.iter().zip(was).filter(|(_, w)| w.length() > 0.01 * long);
    let mut all: Vec<f32> = pairs.map(|(n, w)| n.length() / w.length()).collect();
    all.sort_by(f32::total_cmp);
    let Some(mid) = all.get(all.len() / 2).copied().filter(|m| all.len() > 3 && *m > 1e-6) else { return 1.0 };
    let same = all.iter().filter(|x| (**x / mid - 1.0).abs() < 0.01).count();
    if same * 5 < all.len() * 4 || (mid - 1.0).abs() < 1e-4 { 1.0 } else { mid }
}
pub fn gap(poses: &[BonePose]) -> f32 {
    let (Some(a), Some(b)) = (poses.first(), poses.last()) else { return 0.0 };
    a.slide.iter().zip(&b.slide).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}
pub fn lost(s: &Source, d: &Doc, b: &Bones) -> Vec<String> {
    let used = joints(d);
    let skel = skeleton(s, &used);
    let Some(hips) = b[H::HIPS].and_then(|h| used.iter().position(|u| *u == h)) else { return vec![] };
    let body = |k: usize| {
        let mut above = std::iter::successors(up(s, &used, used[k]), |p| up(s, &used, used[*p]));
        above.any(|p| p == hips)
    };
    let see = |f: &Vec<Place>| apart(&used, &skel, &turns(s, &used, f), f);
    let first = see(&s.frames[0]);
    let least = 3.0 * LEAST * size(&skel);
    let mut moves = vec![false; used.len()];
    for f in &s.frames {
        let now = see(f);
        let by = grown(&now, &first);
        moves.iter_mut().enumerate().for_each(|(k, m)| *m |= (now[k] / by).distance(first[k]) > least);
    }
    (0..used.len()).filter(|k| moves[*k] && body(*k)).map(|k| s.names[used[k]].clone()).collect()
}
