use super::{
    Cluster, MAX_T, MAX_V, Mesh, Vertex,
    facing::Facing,
    fill::Fill,
    holes::hole,
    parts::{gone, missing},
    rods::Rods,
};
use glam::Vec3;
use meshopt::{SimplifyOptions, VertexDataAdapter};
use rayon::prelude::*;
use std::collections::BTreeMap;

const FEW: usize = 10;
const SEEN: f32 = 3.0;

struct Fewer {
    idx: Vec<u32>,
    err: f32,
    torn: bool,
}

pub(super) struct Surface<'a> {
    pub verts: &'a [Vertex],
    pub vd: &'a VertexDataAdapter<'a>,
    pub attrs: &'a [f32],
    pub weight: &'a [f32],
    pub pos_id: &'a [u32],
    pub fixed: &'a [bool],
    pub open: &'a [bool],
}

#[derive(Clone, Copy)]
pub(super) struct Care {
    pub thick: bool,
    pub turned: bool,
    pub rods: bool,
    pub sticks: bool,
}

#[derive(Clone)]
struct Node {
    idx: Vec<u32>,
    slots: Vec<usize>,
    sphere: [f32; 4],
    err: f32,
}

pub(super) struct Meshlet {
    pub verts: Vec<u32>,
    pub tris: Vec<u8>,
}
impl Meshlet {
    pub fn moved(&self, now: &[u32]) -> Self {
        Self { verts: self.verts.iter().map(|i| now[*i as usize]).collect(), tris: self.tris.clone() }
    }
    pub fn idx(&self) -> impl Iterator<Item = u32> + '_ {
        self.tris.iter().map(|k| self.verts[*k as usize])
    }
}

pub(super) struct Coarse {
    pub parts: Vec<Meshlet>,
    pub sphere: [f32; 4],
    pub err: f32,
    pub moved: Vec<(u32, Vec3)>,
    pub tints: BTreeMap<u32, [u8; 4]>,
    pub stands: Vec<(u32, f32)>,
}
impl Coarse {
    pub fn idx(&self) -> Vec<u32> {
        self.parts.iter().flat_map(Meshlet::idx).collect()
    }
}

pub(super) fn hierarchy(idx: &[u32], mat: u32, s: &Surface, care: Care, out: &mut Mesh) {
    let mut now: Vec<u32> = (0..s.verts.len() as u32).collect();
    let mut level = emit(split(idx, s.vd), None, mat, (s.vd, &now[..], None), out);
    let figure = !out.skin.is_empty();
    let fill = Fill::new(idx, s, care.thick && !figure && out.morph_of.is_empty());
    let mut rods = Rods::new(&fill, s.vd, care.rods);
    let facing = Facing::new(idx, s);
    let way = (care.turned && !figure).then_some(&facing);
    let more = |l: &[Node]| l.len() > 1 || !figure && l.iter().any(|n| n.idx.len() > FEW * 3);
    while more(&level) {
        let groups = if level.len() > 1 { neighbours(&level, s) } else { vec![vec![0]] };
        let locks = borders(&level, &groups, s);
        let all = fill.count(level.iter().map(|n| n.idx.as_slice()));
        let made: Vec<Option<Coarse>> = groups
            .par_iter()
            .map(|g| {
                let from: Vec<u32> = g.iter().flat_map(|m| level[*m].idx.iter().copied()).collect();
                let nodes: Vec<&Node> = g.iter().map(|m| &level[*m]).collect();
                let plain = rods.apart(&from);
                let some = plain.as_ref().unwrap_or(&from);
                let mut made = coarser(&nodes, some, &locks, s, [figure, care.sticks]);
                if let Some(c) = &mut made {
                    let to = c.idx();
                    c.err = c.err.max(rods.lost(some, &to) * 1.0001);
                    c.moved = fill.group(some, &to, &all, c.err);
                }
                rods.instead(&from, &all, made.as_ref(), around(&nodes)).or(made.filter(|_| plain.is_none()))
            })
            .collect();
        let size = |l: &[Node]| l.iter().map(|n| n.idx.len()).sum::<usize>();
        let before = size(&level);
        let mut next = vec![];
        for (g, made) in groups.iter().zip(made) {
            let Some(c) = made else {
                next.extend(g.iter().map(|m| level[*m].clone()));
                continue;
            };
            rods.stand(&c.stands, c.err);
            for k in g.iter().flat_map(|m| &level[*m].slots) {
                let old = &mut out.clusters[*k];
                (old.parent_sphere, old.parent_error) = (c.sphere, c.err);
            }
            for (i, p) in c.moved {
                let v = s.verts[i as usize];
                let color = c.tints.get(&i).copied().unwrap_or(v.color);
                let same = p == Vec3::from(v.pos) && color == v.color;
                now[i as usize] = if same { i } else { out.vertices.len() as u32 };
                if !same {
                    out.vertices.push(Vertex { pos: p.into(), color, ..v });
                }
            }
            next.extend(emit(c.parts, Some((c.sphere, c.err)), mat, (s.vd, &now[..], way), out));
        }
        let stuck = size(&next) * 100 > before * 97;
        level = next;
        if stuck {
            break;
        }
    }
}

pub(super) fn split(idx: &[u32], vd: &VertexDataAdapter) -> Vec<Meshlet> {
    let ms = meshopt::build_meshlets(idx, vd, MAX_V, MAX_T, 0.4);
    ms.iter().map(|m| Meshlet { verts: m.vertices.to_vec(), tris: m.triangles.to_vec() }).collect()
}

fn bounds(m: &Meshlet, vd: &VertexDataAdapter, verts: &[Vertex]) -> meshopt::Bounds {
    if m.verts.iter().all(|i| (*i as usize) < vd.vertex_count) {
        return meshopt::compute_cluster_bounds(&m.idx().collect::<Vec<_>>(), vd);
    }
    let own: Vec<Vertex> = m.verts.iter().map(|i| verts[*i as usize]).collect();
    let idx: Vec<u32> = m.tris.iter().map(|k| *k as u32).collect();
    let vd = VertexDataAdapter::new(bytemuck::cast_slice(&own), size_of::<Vertex>(), 0).unwrap();
    meshopt::compute_cluster_bounds(&idx, &vd)
}

fn emit(
    parts: Vec<Meshlet>,
    lod: Option<([f32; 4], f32)>,
    mat: u32,
    (vd, now, way): (&VertexDataAdapter, &[u32], Option<&Facing>),
    out: &mut Mesh,
) -> Vec<Node> {
    let mut nodes = vec![];
    for m in parts {
        let drawn = way.map_or_else(|| vec![m.moved(now)], |w| w.drawn(&m, now, &mut out.vertices));
        let mut node = Node { idx: m.idx().collect(), slots: vec![], sphere: [0.0; 4], err: 0.0 };
        for d in drawn {
            let b = bounds(&d, vd, &out.vertices);
            let own = [b.center[0], b.center[1], b.center[2], b.radius];
            (node.sphere, node.err) = lod.unwrap_or((own, 0.0));
            node.slots.push(out.clusters.len());
            out.clusters.push(Cluster {
                sphere: own,
                cone: [b.cone_axis_s8[0], b.cone_axis_s8[1], b.cone_axis_s8[2], b.cone_cutoff_s8],
                vert_off: out.cluster_verts.len() as u32,
                tri_off: out.cluster_tris.len() as u32,
                counts: Cluster::pack_counts(d.verts.len(), d.tris.len() / 3, mat),
                lod_sphere: node.sphere,
                parent_sphere: node.sphere,
                lod_error: node.err,
                parent_error: f32::MAX,
                grow: 0,
            });
            out.cluster_verts.extend_from_slice(&d.verts);
            out.cluster_tris
                .extend(d.tris.chunks_exact(3).map(|t| t[0] as u32 | (t[1] as u32) << 8 | (t[2] as u32) << 16));
        }
        nodes.push(node);
    }
    nodes
}

fn neighbours(level: &[Node], s: &Surface) -> Vec<Vec<usize>> {
    let flat: Vec<u32> = level.iter().flat_map(|n| n.idx.iter().map(|i| s.pos_id[*i as usize])).collect();
    let counts: Vec<u32> = level.iter().map(|n| n.idx.len() as u32).collect();
    let mut part = vec![0u32; level.len()];
    let np = meshopt::partition_clusters_with_positions(&mut part, &flat, &counts, s.vd, 8);
    let mut groups: Vec<Vec<usize>> = vec![vec![]; np];
    for (i, g) in part.iter().enumerate() {
        groups[*g as usize].push(i);
    }
    groups
}

fn borders(level: &[Node], groups: &[Vec<usize>], s: &Surface) -> Vec<bool> {
    let mut seen = vec![u32::MAX; s.verts.len()];
    let mut lock = s.fixed.to_vec();
    for (g, ms) in groups.iter().enumerate() {
        for i in ms.iter().flat_map(|m| &level[*m].idx) {
            let q = s.pos_id[*i as usize] as usize;
            if seen[q] == u32::MAX {
                seen[q] = g as u32;
            } else if seen[q] != g as u32 {
                lock[q] = true;
            }
        }
    }
    s.pos_id.iter().map(|p| lock[*p as usize]).collect()
}

fn around(group: &[&Node]) -> ([f32; 4], f32) {
    let mid = |n: &Node| Vec3::new(n.sphere[0], n.sphere[1], n.sphere[2]);
    let c = group.iter().map(|n| mid(n)).sum::<Vec3>() / group.len() as f32;
    let radius = group.iter().map(|n| c.distance(mid(n)) + n.sphere[3]).fold(0.0, f32::max);
    ([c.x, c.y, c.z, radius], group.iter().map(|n| n.err).fold(0.0, f32::max))
}

fn coarser(
    group: &[&Node],
    merged: &[u32],
    locks: &[bool],
    s: &Surface,
    [figure, sticks]: [bool; 2],
) -> Option<Coarse> {
    if merged.is_empty() {
        return None;
    }
    let (sphere, before) = around(group);
    let radius = sphere[3];
    let base = SimplifyOptions::Sparse | SimplifyOptions::ErrorAbsolute;
    let open = !figure && merged.iter().any(|i| s.open.get(s.pos_id[*i as usize] as usize) == Some(&true));
    let (prune, rough) = (base | SimplifyOptions::Prune, SimplifyOptions::Permissive);
    let less = |how: SimplifyOptions| -> Option<Fewer> {
        let mut err = 0.0;
        let idx = meshopt::simplify_with_attributes_and_locks(
            merged,
            s.vd,
            s.attrs,
            s.weight,
            s.weight.len() * 4,
            locks,
            merged.len() / 3 / 2 * 3,
            f32::MAX,
            how,
            Some(&mut err),
        );
        if idx.is_empty() || idx.len() as f32 > merged.len() as f32 * 0.85 {
            return None;
        }
        if how.contains(rough) {
            err = err.max(group[0].sphere[3] * 0.012);
        }
        let hole = if open { hole(merged, &idx, s, locks, err * 2.0) } else { 0.0 };
        let seen = (hole * SEEN).min(radius * 0.5);
        Some(Fewer { idx, err: err.max(seen), torn: seen > err })
    };
    let whole = figure || sticks;
    let mut best = less(if whole { base } else { prune });
    if best.is_none() && !whole {
        best = less(prune | rough);
    }
    let mut best = best?;
    if best.torn && !sticks {
        best = less(base | rough).filter(|o| o.err < best.err).unwrap_or(best);
    }
    let Fewer { idx: r, mut err, .. } = best;
    if figure {
        err = err.max(missing(merged, &r, s.verts, s.pos_id));
    }
    if sticks {
        err = err.max(gone(merged, &r, s.verts, s.pos_id));
    }
    let err = err.max(before) * 1.0001 + 1e-7;
    Some(Coarse { parts: split(&r, s.vd), sphere, err, moved: vec![], tints: BTreeMap::new(), stands: vec![] })
}
