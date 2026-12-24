//! Geschlossene Flächen in Cluster zerlegen und stufenweise vergröbern. Jede Stufe fasst Gruppen benachbarter Cluster
//! zusammen, halbiert ihre Dreiecke und zerlegt sie neu. Gruppenränder bleiben fest, so entstehen keine Risse.
use super::{
    Cluster, MAX_T, MAX_V, Mesh, Vertex,
    keep::{Keeper, Moved},
    parts::missing,
    seam::torn,
};
use glam::Vec3;
use meshopt::{SimplifyOptions, VertexDataAdapter};
use rayon::prelude::*;

/// Aus weniger Dreiecken wird nichts Gröberes mehr
const FEW: usize = 10;

/// Alle Ecken des Netzes. Beim Vergröbern kommen hinten neue dazu
pub(super) struct Surface {
    pub verts: Vec<Vertex>,
    /// Eigenschaften je Ecke, deren Änderung als Fehler zählt
    pub attrs: Vec<f32>,
    /// Erste Ecke am selben Ort
    pub pos_id: Vec<u32>,
    /// Ecken, die auf allen Stufen stehen bleiben
    pub fixed: Vec<bool>,
}
/// Wie ein Material vergröbert wird
pub(super) struct Rules<'a> {
    pub mat: u32,
    /// Gewicht jeder Eigenschaft in Metern
    pub weight: &'a [f32],
    /// Seine Texturen liegen nach den UV: Über deren Nähte hinweg fällt es auf
    pub mapped: bool,
    /// Körper dürfen keine Teile verlieren und keine Löcher bekommen
    pub figure: bool,
    /// Es dürfen neue Ecken entstehen
    pub free: bool,
}
/// Neue Ecke: eine alte an einem anderen Ort
pub(super) struct Fresh {
    pub of: u32,
    pub pos: [f32; 3],
    pub color: [u8; 4],
    /// Die erste neue derselben Gruppe an diesem Ort
    pub first: u32,
}

/// Ein geschriebener Cluster mit den Angaben, nach denen seine Stufe gewählt wird
#[derive(Clone)]
struct Node {
    idx: Vec<u32>,
    slot: usize,
    sphere: [f32; 4],
    err: f32,
}

/// Bis zu `MAX_V` Ecken und die Dreiecke daraus
struct Meshlet {
    verts: Vec<u32>,
    tris: Vec<u8>,
}

/// Gröberer Ersatz für eine Gruppe. Die Nummern neuer Ecken beginnen hinter denen aller alten
struct Coarse {
    idx: Vec<u32>,
    fresh: Vec<Fresh>,
    sphere: [f32; 4],
    err: f32,
}

impl Surface {
    /// Neue Ecken anhängen, `from`: ab hier zählen sie in `c`
    fn take(&mut self, c: &mut Coarse, from: u32) {
        let (n, each) = (self.verts.len() as u32, self.attrs.len() / self.verts.len());
        for f in c.fresh.drain(..) {
            let of = f.of as usize;
            self.verts.push(Vertex { pos: f.pos, color: f.color, ..self.verts[of] });
            self.attrs.extend_from_within(of * each..(of + 1) * each);
            self.pos_id.push(n + f.first);
            self.fixed.push(false);
        }
        c.idx.iter_mut().filter(|i| **i >= from).for_each(|i| *i += n - from);
    }
}
fn places(v: &[Vertex]) -> VertexDataAdapter<'_> {
    VertexDataAdapter::new(bytemuck::cast_slice(v), size_of::<Vertex>(), 0).expect("whole vertices")
}

pub(super) fn hierarchy(idx: &[u32], r: &Rules, s: &mut Surface, out: &mut Mesh) {
    let vd = places(&s.verts);
    let mut level = emit(split(idx, &vd), None, r.mat, &vd, out);
    // Auch der letzte Cluster schrumpft weiter: Von einem Baum am Horizont bleiben ein paar Dreiecke
    let more = |l: &[Node]| l.len() > 1 || !r.figure && l.iter().any(|n| n.idx.len() > FEW * 3);
    while more(&level) {
        let from = s.verts.len() as u32;
        let (groups, mut made) = coarsened(&level, r, s);
        made.iter_mut().flatten().for_each(|c| s.take(c, from));
        let vd = places(&s.verts);
        let parts: Vec<Vec<Meshlet>> =
            made.par_iter().map(|c| c.as_ref().map_or(vec![], |c| split(&c.idx, &vd))).collect();
        let size = |l: &[Node]| l.iter().map(|n| n.idx.len()).sum::<usize>();
        let before = size(&level);
        let mut next = vec![];
        for ((g, made), parts) in groups.iter().zip(made).zip(parts) {
            let Some(c) = made else {
                // Diese Gruppe sperrt sich. In der nächsten Runde bekommt sie andere Nachbarn
                next.extend(g.iter().map(|m| level[*m].clone()));
                continue;
            };
            for m in g {
                let old = &mut out.clusters[level[*m].slot];
                (old.parent_sphere, old.parent_error) = (c.sphere, c.err);
            }
            next.extend(emit(parts, Some((c.sphere, c.err)), r.mat, &vd, out));
        }
        // Kein Fortschritt mehr: diese Stufe bleibt die gröbste.
        let stuck = size(&next) * 100 > before * 97;
        level = next;
        if stuck {
            break;
        }
    }
}
/// Gruppen einer Stufe und was aus ihnen wird
fn coarsened(level: &[Node], r: &Rules, s: &Surface) -> (Vec<Vec<usize>>, Vec<Option<Coarse>>) {
    let vd = places(&s.verts);
    let groups = if level.len() > 1 { neighbours(level, s, &vd) } else { vec![vec![0]] };
    let locks = borders(level, &groups, s);
    let one = |g: &Vec<usize>| coarser(&g.iter().map(|m| &level[*m]).collect::<Vec<_>>(), &locks, s, &vd, r);
    let made = groups.par_iter().map(one).collect();
    (groups, made)
}

fn split(idx: &[u32], vd: &VertexDataAdapter) -> Vec<Meshlet> {
    let ms = meshopt::build_meshlets(idx, vd, MAX_V, MAX_T, 0.4);
    ms.iter().map(|m| Meshlet { verts: m.vertices.to_vec(), tris: m.triangles.to_vec() }).collect()
}

/// Cluster an das Netz hängen. `lod`: Hülle und Fehler der Stufe, sonst die eigene Hülle ohne Fehler.
fn emit(
    parts: Vec<Meshlet>,
    lod: Option<([f32; 4], f32)>,
    mat: u32,
    vd: &VertexDataAdapter,
    out: &mut Mesh,
) -> Vec<Node> {
    parts
        .into_iter()
        .map(|Meshlet { verts, tris }| {
            let idx: Vec<u32> = tris.iter().map(|k| verts[*k as usize]).collect();
            let b = meshopt::compute_cluster_bounds(&idx, vd);
            let own = [b.center[0], b.center[1], b.center[2], b.radius];
            let (sphere, err) = lod.unwrap_or((own, 0.0));
            out.clusters.push(Cluster {
                sphere: own,
                cone: [b.cone_axis_s8[0], b.cone_axis_s8[1], b.cone_axis_s8[2], b.cone_cutoff_s8],
                vert_off: out.cluster_verts.len() as u32,
                tri_off: out.cluster_tris.len() as u32,
                counts: Cluster::pack_counts(verts.len(), tris.len() / 3, mat),
                lod_sphere: sphere,
                parent_sphere: sphere,
                lod_error: err,
                parent_error: f32::MAX,
                grow: 0,
            });
            out.cluster_verts.extend_from_slice(&verts);
            out.cluster_tris
                .extend(tris.chunks_exact(3).map(|t| t[0] as u32 | (t[1] as u32) << 8 | (t[2] as u32) << 16));
            Node { idx, slot: out.clusters.len() - 1, sphere, err }
        })
        .collect()
}

/// Benachbarte Cluster zu Gruppen von etwa acht zusammenfassen
fn neighbours(level: &[Node], s: &Surface, vd: &VertexDataAdapter) -> Vec<Vec<usize>> {
    let flat: Vec<u32> = level.iter().flat_map(|n| n.idx.iter().map(|i| s.pos_id[*i as usize])).collect();
    let counts: Vec<u32> = level.iter().map(|n| n.idx.len() as u32).collect();
    let mut part = vec![0u32; level.len()];
    // Lose Teile wie Zweige haben keine gemeinsamen Ecken, sie finden über ihre Lage zusammen
    let np = meshopt::partition_clusters_with_positions(&mut part, &flat, &counts, vd, 8);
    let mut groups: Vec<Vec<usize>> = vec![vec![]; np];
    for (i, g) in part.iter().enumerate() {
        groups[*g as usize].push(i);
    }
    groups
}

/// Ecken, die sich mehrere Gruppen teilen, dürfen sich nicht bewegen.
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

/// Eine Gruppe auf die Hälfte der Dreiecke bringen. Liefert nichts, wenn sie sich kaum vereinfachen lässt.
fn coarser(group: &[&Node], locks: &[bool], s: &Surface, vd: &VertexDataAdapter, r: &Rules) -> Option<Coarse> {
    let merged: Vec<u32> = group.iter().flat_map(|n| n.idx.iter().copied()).collect();
    let less = |idx: &[u32], how: SimplifyOptions| {
        let (mut err, stride) = (0.0, r.weight.len() * 4);
        let how = SimplifyOptions::Sparse | SimplifyOptions::ErrorAbsolute | how;
        let goal = idx.len() / 3 / 2 * 3;
        let made = meshopt::simplify_with_attributes_and_locks(
            idx,
            vd,
            &s.attrs,
            r.weight,
            stride,
            locks,
            goal,
            f32::MAX,
            how,
            Some(&mut err),
        );
        (made, err)
    };
    let enough = |n: usize| n > 0 && n as f32 <= merged.len() as f32 * 0.85;
    if r.figure {
        let (idx, err) = less(&merged, SimplifyOptions::empty());
        let err = err.max(missing(&merged, &idx, &s.verts, &s.pos_id));
        return enough(idx.len()).then(|| bound(group, idx, vec![], err));
    }
    let keeper = r.free.then(|| Keeper::new(&merged, locks, s));
    let rest = keeper.as_ref().map_or(&merged, |k| &k.rest);
    let halved = keeper.as_ref().and_then(Keeper::halve);
    // Erst ohne etwas zu verlieren, dann über Texturnähte hinweg. Zuletzt darf wegfallen, was kleiner ist als der Fehler
    let (across, prune) = (SimplifyOptions::Permissive, SimplifyOptions::Prune);
    let (free, bound_up) = ([SimplifyOptions::empty(), across, across | prune], [prune, across | prune]);
    for how in if r.free { &free[..] } else { &bound_up[..] } {
        let (mut idx, mut err) = if rest.is_empty() { (vec![], 0.0) } else { less(rest, *how) };
        if how.contains(across) && !rest.is_empty() {
            let seam = if r.mapped { torn(rest, &idx, &s.verts) * 0.35 } else { 0.0 };
            err = err.max(group[0].sphere[3] * 0.012).max(seam);
        }
        // Kleine Teile warten, solange ihr Verschwinden mehr auffiele als alles andere
        let all = merged.len() - rest.len();
        let half = halved.as_ref().filter(|h| h.err <= err * 1.5 || !enough(idx.len() + all));
        if !enough(idx.len() + half.map_or(all, |h| h.idx.len())) {
            continue;
        }
        let mut moved = Moved::default();
        if let Some(k) = &keeper {
            k.fill(&idx, err, &mut moved);
            idx.extend(k.small().filter(|_| half.is_none()));
        }
        if let Some(h) = half {
            idx.extend(&h.idx);
            moved.join(&h.moved);
            err = err.max(h.err);
        }
        let fresh = moved.fresh(&mut idx, s.verts.len() as u32, s);
        return Some(bound(group, idx, fresh, err));
    }
    None
}
/// Hülle und Fehler wachsen nach oben immer an, so ist der Schnitt eindeutig.
fn bound(group: &[&Node], idx: Vec<u32>, fresh: Vec<Fresh>, err: f32) -> Coarse {
    let mid = |n: &Node| Vec3::new(n.sphere[0], n.sphere[1], n.sphere[2]);
    let c = group.iter().map(|n| mid(n)).sum::<Vec3>() / group.len() as f32;
    let radius = group.iter().map(|n| c.distance(mid(n)) + n.sphere[3]).fold(0.0, f32::max);
    let err = group.iter().map(|n| n.err).fold(err, f32::max) * 1.0001 + 1e-7;
    Coarse { idx, fresh, sphere: [c.x, c.y, c.z, radius], err }
}
