//! Detailstufen für lose Halme, Nadeln und Blätter: jede Stufe hat halb so viele, dafür doppelt so breite Halme.
//! Fläche, Farbe und Umriss bleiben dadurch gleich, die Zahl der Dreiecke sinkt.
mod blade;
mod card;
mod coarse;
mod merge;
#[cfg(test)]
mod tests;
use super::{Cluster, GROW_BLADES, GROW_CARDS, GROW_NOT, MAX_T, MAX_V, Mesh};
use blade::Blade;
pub(super) use coarse::fewer;
use glam::Vec3;
use merge::Merger;
use rayon::prelude::*;

/// Halme und Karten je Cluster
const PER: usize = MAX_V / 3;
const PER_CARDS: usize = MAX_V / 4;
/// So viele Cluster gehen gemeinsam in die nächste Stufe
const GROUP: usize = 4;
/// So wenige bleiben in der Ferne übrig
const FEW: usize = 3;

/// Ein geschriebener Cluster und die Halme darin
struct Pack {
    slot: usize,
    blades: Vec<Blade>,
    sphere: [f32; 4],
    err: f32,
    /// Seine Ecken sind die von [`Blade::draw`], nicht die ursprünglichen
    drawn: bool,
}

/// Was für Teile es sind
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Sort {
    Blades,
    /// Die Textur schneidet den Umriss aus
    Cards,
    /// Einzelne Haare eines Fells
    Hair,
}

pub(super) fn foliage(parts: Vec<Vec<u32>>, mat: u32, sort: Sort, out: &mut Mesh) {
    let mut level = finest(&parts, mat, sort, out);
    let mut merger = Merger { seed: 0x9e37_79b9, skinned: !out.skin.is_empty() };
    // Haare verschmelzen gleich, das spart Ecken: von einem Tier vor der Kamera werden alle Stufen verformt
    let mut first = sort != Sort::Hair;
    let figure = !out.skin.is_empty();
    let count = |l: &[Pack]| l.iter().map(|p| p.blades.len()).sum::<usize>();
    while level.len() > 1 || !figure && count(&level) > FEW {
        let mut next = vec![];
        // Große Blätter füllen allein einen Cluster. Als Karten passen viele zusammen
        let per = level.iter().map(|p| p.blades.len()).sum::<usize>().div_ceil(level.len());
        for g in level.chunks(if first { (MAX_V / per).clamp(GROUP, 16) } else { GROUP }) {
            // Die erste Stufe macht nur flach, danach verschmelzen je zwei Nachbarn. Beide liegen im selben Cluster:
            // Nur so kann der eine wachsen, während der andere schrumpft
            let mut made: Vec<Blade> = vec![];
            for p in g {
                if first {
                    made.extend_from_slice(&p.blades);
                } else {
                    let (some, gone) = merger.halve(&p.blades);
                    grows(p, &some, gone, out);
                    made.extend(some);
                }
            }
            coarser(g, &made, mat, out, &mut next);
        }
        let stuck = !first && next.len() >= level.len() && (level.len() > 1 || count(&next) >= count(&level));
        first = false;
        level = next;
        if stuck {
            break;
        }
    }
}

/// Stufe 0: die unveränderten Halme, zu vollen Clustern gepackt.
fn finest(parts: &[Vec<u32>], mat: u32, sort: Sort, out: &mut Mesh) -> Vec<Pack> {
    let blade = |p: &Vec<u32>| match sort {
        Sort::Hair => Blade::hair(p, &out.vertices),
        _ => Blade::of(p, &out.vertices, sort == Sort::Cards),
    };
    let base: Vec<Blade> = parts.par_iter().map(blade).collect();
    let at: Vec<Vec3> = base.iter().map(|b| (b.root + b.tip) * 0.5).collect();
    let mut order: Vec<u32> = (0..parts.len() as u32).collect();
    by_place(&mut order, &at);

    let mut level: Vec<Pack> = vec![];
    let (mut idx, mut mine, mut nv) = (vec![], vec![], 0);
    let mut flush = |idx: &mut Vec<u32>, mine: &mut Vec<Blade>| {
        let slot = put(out, idx, mat, None);
        let sphere = out.clusters[slot].sphere;
        level.push(Pack { slot, blades: std::mem::take(mine), sphere, err: 0.0, drawn: false });
        idx.clear();
    };
    for i in &order {
        let part = &parts[*i as usize];
        let mut u = part.clone();
        u.sort_unstable();
        u.dedup();
        if !mine.is_empty() && (nv + u.len() > MAX_V || (idx.len() + part.len()) / 3 > MAX_T) {
            flush(&mut idx, &mut mine);
            nv = 0;
        }
        idx.extend_from_slice(part);
        mine.push(base[*i as usize]);
        nv += u.len();
    }
    if !mine.is_empty() {
        flush(&mut idx, &mut mine);
    }
    level
}

/// Reihenfolge, in der benachbarte Halme beieinander liegen (rekursive Halbierung).
pub(super) fn by_place(ids: &mut [u32], at: &[Vec3]) {
    if ids.len() <= 8 {
        return;
    }
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for i in ids.iter() {
        lo = lo.min(at[*i as usize]);
        hi = hi.max(at[*i as usize]);
    }
    let d = hi - lo;
    let k = if d.x >= d.y && d.x >= d.z {
        0
    } else if d.y >= d.z {
        1
    } else {
        2
    };
    let m = ids.len() / 2;
    ids.select_nth_unstable_by(m, |a, b| at[*a as usize][k].total_cmp(&at[*b as usize][k]));
    let (l, r) = ids.split_at_mut(m);
    rayon::join(|| by_place(l, at), || by_place(r, at));
}

/// Am Cluster vermerken, welche Halme bis zum Wechsel der Stufe schrumpfen und welche zu `made` wachsen. Gemischtes
/// wechselt weiter auf einmal
fn grows(p: &Pack, made: &[Blade], gone: u32, out: &mut Mesh) {
    let cards = p.blades.iter().filter(|b| b.card.is_some()).count();
    let mixed = cards > 0 && cards < p.blades.len();
    if !p.drawn || mixed || p.blades.len() > PER {
        return;
    }
    let c = &mut out.clusters[p.slot];
    c.grow = gone | if cards > 0 { GROW_CARDS } else { GROW_BLADES };
    // Die Hülle fasst auch die gewachsenen
    let [x, y, z, r] = c.sphere;
    let mid = Vec3::new(x, y, z);
    c.sphere[3] = made.iter().flat_map(Blade::corners).map(|q| q.distance(mid)).fold(r, f32::max);
}

/// Eine Gruppe von Clustern bekommt gröbere Eltern aus den verschmolzenen Halmen `made`
fn coarser(group: &[Pack], made: &[Blade], mat: u32, out: &mut Mesh, next: &mut Vec<Pack>) {
    let mid = |p: &Pack| Vec3::new(p.sphere[0], p.sphere[1], p.sphere[2]);
    let mut c = Vec3::ZERO;
    for p in group {
        c += mid(p) / group.len() as f32;
    }
    let r = group.iter().map(|p| c.distance(mid(p)) + p.sphere[3]).fold(0.0, f32::max);
    let sphere = [c.x, c.y, c.z, r];
    let mean = made.iter().map(|b| b.err).sum::<f32>() / made.len() as f32;
    let err = group.iter().map(|p| p.err).fold(mean, f32::max) * 1.0001 + 1e-7;
    for p in group {
        out.clusters[p.slot].parent_sphere = sphere;
        out.clusters[p.slot].parent_error = err;
    }
    for part in made.chunks(if made.iter().any(|b| b.card.is_some()) { PER_CARDS } else { PER }) {
        let mut idx = vec![];
        for b in part {
            b.draw(out, &mut idx);
        }
        let slot = put(out, &idx, mat, Some((sphere, err)));
        next.push(Pack { slot, blades: part.to_vec(), sphere, err, drawn: true });
    }
}

/// Dreiecke als Cluster anhängen. `lod`: Hülle und Fehler der Stufe, sonst die eigene Hülle ohne Fehler.
fn put(out: &mut Mesh, idx: &[u32], mat: u32, lod: Option<([f32; 4], f32)>) -> usize {
    let mut v: Vec<u32> = vec![];
    let (vert_off, tri_off) = (out.cluster_verts.len() as u32, out.cluster_tris.len() as u32);
    for t in idx.chunks_exact(3) {
        let k = [0, 1, 2].map(|k| {
            v.iter().position(|x| *x == t[k]).unwrap_or_else(|| {
                v.push(t[k]);
                v.len() - 1
            }) as u32
        });
        out.cluster_tris.push(k[0] | k[1] << 8 | k[2] << 16);
    }
    let points: Vec<Vec3> = v.iter().map(|i| out.vertices[*i as usize].pos.into()).collect();
    let own = hull(&points);
    let (sphere, error) = lod.unwrap_or((own, 0.0));
    out.clusters.push(Cluster {
        sphere: own,
        cone: [0, 0, 0, 127],
        vert_off,
        tri_off,
        counts: Cluster::pack_counts(v.len(), idx.len() / 3, mat),
        lod_sphere: sphere,
        parent_sphere: sphere,
        lod_error: error,
        parent_error: f32::MAX,
        grow: GROW_NOT,
    });
    out.cluster_verts.extend(v);
    out.clusters.len() - 1
}

/// Kugel um Punkte: Mitte und Halbmesser
fn hull(points: &[Vec3]) -> [f32; 4] {
    let (lo, hi) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
    let c = (lo + hi) * 0.5;
    let r = points.iter().map(|p| p.distance(c)).fold(0.0, f32::max);
    [c.x, c.y, c.z, r]
}
