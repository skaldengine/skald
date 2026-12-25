use super::{Cluster, Mesh};

pub(super) fn add_ray_meshes(
    out: &mut Mesh,
    radius: f32,
    total: usize,
    floor: usize,
    fur: &[u32],
    cards: &[bool],
    loose: &[u32],
) -> (f32, u32) {
    let mut errs: Vec<f32> = out.clusters.iter().map(|c| c.lod_error).collect();
    errs.sort_by(f32::total_cmp);
    errs.dedup();
    let real = |m: u32| !fur.contains(&m);
    let is_card = |m: u32| cards[m as usize];
    let error = if !out.morph_of.is_empty() && radius < 9.0 {
        if cards.contains(&true) {
            cut(out, &errs, 36_000, |m| is_card(m) && real(m));
        }
        cut(out, &errs, 110_000, |m| !is_card(m) && real(m))
    } else {
        let most = budget(radius, total, floor);
        let thin = |m: u32| real(m) && loose.contains(&m);
        let tris = |out: &Mesh, of: &dyn Fn(u32) -> bool| {
            let fine = out.clusters.iter().filter(|c| c.in_cut(0.0) && of(c.material()));
            fine.map(|c| c.tris()).sum::<usize>()
        };
        let (hair, body) = (tris(out, &thin), tris(out, &|m| real(m) && !thin(m)));
        if radius < 9.0 && hair > 0 && body > 0 && hair + body > most {
            cut(out, &errs, most / 2, thin);
            close_cut(out, &errs, most, |m| real(m) && !thin(m))
        } else {
            close_cut(out, &errs, most, real)
        }
    };
    let far = out.rt_materials.len() as u32;
    cut(out, &errs, if radius > 9.0 { 24_000 } else { 3_500 }, real);
    (error, far)
}

fn budget(radius: f32, total: usize, floor: usize) -> usize {
    if radius > 9.0 { 180_000 } else { (total / 4).clamp(floor, 60_000) }
}

const CLOSE: f32 = 0.005;

fn close_cut(out: &mut Mesh, errs: &[f32], most: usize, only: impl Fn(u32) -> bool) -> f32 {
    let tris_at = |e: f32| {
        let of = out.clusters.iter().filter(|c| only(c.material()) && c.in_cut(e));
        of.map(|c| c.tris()).sum::<usize>()
    };
    let good = errs.iter().rfind(|e| **e <= CLOSE).map_or(0, |e| tris_at(*e));
    cut(out, errs, most.max(good.min(60_000)), only)
}

fn cut(out: &mut Mesh, errs: &[f32], target: usize, only: impl Fn(u32) -> bool) -> f32 {
    let of = |c: &Cluster| only(c.material());
    let tris_at = |e: f32| out.clusters.iter().filter(|c| of(c) && c.in_cut(e)).map(|c| c.tris()).sum::<usize>();
    let (mut a, mut b) = (0, errs.len() - 1);
    while a < b {
        let mid = (a + b) / 2;
        if tris_at(errs[mid]) <= target { b = mid } else { a = mid + 1 }
    }
    let error = errs[a];
    let (mut indices, mut materials) = (vec![], vec![]);
    for c in out.clusters.iter().filter(|c| of(c) && c.in_cut(error)) {
        for t in 0..c.tris() {
            indices.extend(out.corners(c, t));
            materials.push(c.material());
        }
    }
    out.rt_indices.extend(indices);
    out.rt_materials.extend(materials);
    error
}
