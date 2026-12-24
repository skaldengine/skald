//! Geschlossene Flächen in Cluster zerlegen und stufenweise vergröbern. Jede Stufe fasst Gruppen benachbarter Cluster
//! zusammen, halbiert ihre Dreiecke und zerlegt sie neu. Gruppenränder bleiben fest, so entstehen keine Risse.
//! Vereinfacht wird immer mit den ursprünglichen Ecken. Gezeichnet werden die, die `fill` dafür eingesetzt hat.
use super::{Cluster, MAX_T, MAX_V, Mesh, Vertex, fill::Fill, parts::missing};
use glam::Vec3;
use meshopt::{SimplifyOptions, VertexDataAdapter};
use rayon::prelude::*;

/// Aus weniger Dreiecken wird nichts Gröberes mehr
const FEW: usize = 10;

/// Was der Vereinfacher über alle Ecken des Netzes wissen muss
pub(super) struct Surface<'a> {
    pub verts: &'a [Vertex],
    pub vd: &'a VertexDataAdapter<'a>,
    /// Eigenschaften je Ecke, deren Änderung als Fehler zählt, und ihr Gewicht in Metern
    pub attrs: &'a [f32],
    pub weight: &'a [f32],
    /// Erste Ecke am selben Ort
    pub pos_id: &'a [u32],
    /// Ecken, die auf allen Stufen stehen bleiben
    pub fixed: &'a [bool],
}

/// Ein geschriebener Cluster mit den Angaben, nach denen seine Stufe gewählt wird
#[derive(Clone)]
struct Node {
    /// Ursprüngliche Ecken, auch wenn andere gezeichnet werden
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
impl Meshlet {
    fn idx(&self) -> impl Iterator<Item = u32> + '_ {
        self.tris.iter().map(|k| self.verts[*k as usize])
    }
}

/// Gröberer Ersatz für eine Gruppe
struct Coarse {
    parts: Vec<Meshlet>,
    sphere: [f32; 4],
    err: f32,
    /// Neue Orte für ursprüngliche Ecken
    moved: Vec<(u32, Vec3)>,
}

/// `thick`: Dünnes behält seine Dicke, siehe [`Fill`]
pub(super) fn hierarchy(idx: &[u32], mat: u32, s: &Surface, thick: bool, out: &mut Mesh) {
    // Welche Ecke in `out` gerade für eine ursprüngliche steht
    let mut now: Vec<u32> = (0..s.verts.len() as u32).collect();
    let mut level = emit(split(idx, s.vd), None, mat, (s.vd, &now[..]), out);
    let figure = !out.skin.is_empty();
    let fill = Fill::new(idx, s, thick && !figure && out.morph_of.is_empty());
    // Auch der letzte Cluster schrumpft weiter: Von einem Baum am Horizont bleiben ein paar Dreiecke
    let more = |l: &[Node]| l.len() > 1 || !figure && l.iter().any(|n| n.idx.len() > FEW * 3);
    while more(&level) {
        let groups = if level.len() > 1 { neighbours(&level, s) } else { vec![vec![0]] };
        let locks = borders(&level, &groups, s);
        let all = fill.count(level.iter().map(|n| n.idx.as_slice()));
        let made: Vec<Option<Coarse>> = groups
            .par_iter()
            .map(|g| {
                let from: Vec<u32> = g.iter().flat_map(|m| level[*m].idx.iter().copied()).collect();
                let mut c = coarser(&g.iter().map(|m| &level[*m]).collect::<Vec<_>>(), &from, &locks, s, figure)?;
                let to: Vec<u32> = c.parts.iter().flat_map(Meshlet::idx).collect();
                c.moved = fill.group(&from, &to, &all, c.err);
                Some(c)
            })
            .collect();
        let size = |l: &[Node]| l.iter().map(|n| n.idx.len()).sum::<usize>();
        let before = size(&level);
        let mut next = vec![];
        for (g, made) in groups.iter().zip(made) {
            let Some(c) = made else {
                // Diese Gruppe sperrt sich. In der nächsten Runde bekommt sie andere Nachbarn
                next.extend(g.iter().map(|m| level[*m].clone()));
                continue;
            };
            for m in g {
                let old = &mut out.clusters[level[*m].slot];
                (old.parent_sphere, old.parent_error) = (c.sphere, c.err);
            }
            for (i, p) in c.moved {
                let v = s.verts[i as usize];
                now[i as usize] = if p == Vec3::from(v.pos) { i } else { out.vertices.len() as u32 };
                if now[i as usize] != i {
                    out.vertices.push(Vertex { pos: p.into(), ..v });
                }
            }
            next.extend(emit(c.parts, Some((c.sphere, c.err)), mat, (s.vd, &now[..]), out));
        }
        // Kein Fortschritt mehr: diese Stufe bleibt die gröbste.
        let stuck = size(&next) * 100 > before * 97;
        level = next;
        if stuck {
            break;
        }
    }
}

fn split(idx: &[u32], vd: &VertexDataAdapter) -> Vec<Meshlet> {
    let ms = meshopt::build_meshlets(idx, vd, MAX_V, MAX_T, 0.4);
    ms.iter().map(|m| Meshlet { verts: m.vertices.to_vec(), tris: m.triangles.to_vec() }).collect()
}

/// Hülle und Kegel eines Clusters, der `drawn` statt seiner ursprünglichen Ecken zeichnet
fn bounds(m: &Meshlet, drawn: &[u32], vd: &VertexDataAdapter, verts: &[Vertex]) -> meshopt::Bounds {
    if m.verts == drawn {
        return meshopt::compute_cluster_bounds(&m.idx().collect::<Vec<_>>(), vd);
    }
    let own: Vec<Vertex> = drawn.iter().map(|i| verts[*i as usize]).collect();
    let idx: Vec<u32> = m.tris.iter().map(|k| *k as u32).collect();
    let vd = VertexDataAdapter::new(bytemuck::cast_slice(&own), size_of::<Vertex>(), 0).unwrap();
    meshopt::compute_cluster_bounds(&idx, &vd)
}

/// Cluster an das Netz hängen. `lod`: Hülle und Fehler der Stufe, sonst die eigene Hülle ohne Fehler. `now`: welche
/// Ecke gerade für eine ursprüngliche steht
fn emit(
    parts: Vec<Meshlet>,
    lod: Option<([f32; 4], f32)>,
    mat: u32,
    (vd, now): (&VertexDataAdapter, &[u32]),
    out: &mut Mesh,
) -> Vec<Node> {
    parts
        .into_iter()
        .map(|m| {
            let drawn: Vec<u32> = m.verts.iter().map(|i| now[*i as usize]).collect();
            let b = bounds(&m, &drawn, vd, &out.vertices);
            let own = [b.center[0], b.center[1], b.center[2], b.radius];
            let (sphere, err) = lod.unwrap_or((own, 0.0));
            out.clusters.push(Cluster {
                sphere: own,
                cone: [b.cone_axis_s8[0], b.cone_axis_s8[1], b.cone_axis_s8[2], b.cone_cutoff_s8],
                vert_off: out.cluster_verts.len() as u32,
                tri_off: out.cluster_tris.len() as u32,
                counts: Cluster::pack_counts(drawn.len(), m.tris.len() / 3, mat),
                lod_sphere: sphere,
                parent_sphere: sphere,
                lod_error: err,
                parent_error: f32::MAX,
                grow: 0,
            });
            out.cluster_verts.extend_from_slice(&drawn);
            out.cluster_tris
                .extend(m.tris.chunks_exact(3).map(|t| t[0] as u32 | (t[1] as u32) << 8 | (t[2] as u32) << 16));
            Node { idx: m.idx().collect(), slot: out.clusters.len() - 1, sphere, err }
        })
        .collect()
}

/// Benachbarte Cluster zu Gruppen von etwa acht zusammenfassen
fn neighbours(level: &[Node], s: &Surface) -> Vec<Vec<usize>> {
    let flat: Vec<u32> = level.iter().flat_map(|n| n.idx.iter().map(|i| s.pos_id[*i as usize])).collect();
    let counts: Vec<u32> = level.iter().map(|n| n.idx.len() as u32).collect();
    let mut part = vec![0u32; level.len()];
    // Lose Teile wie Zweige haben keine gemeinsamen Ecken, sie finden über ihre Lage zusammen
    let np = meshopt::partition_clusters_with_positions(&mut part, &flat, &counts, s.vd, 8);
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
/// `merged`: alle Dreiecke der Gruppe. `figure`: Körper dürfen keine Teile verlieren und keine Löcher bekommen
fn coarser(group: &[&Node], merged: &[u32], locks: &[bool], s: &Surface, figure: bool) -> Option<Coarse> {
    let mut err = 0.0;
    let base = SimplifyOptions::Sparse | SimplifyOptions::ErrorAbsolute;
    let mut less = |how| {
        meshopt::simplify_with_attributes_and_locks(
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
        )
    };
    let enough = |r: &[u32]| !r.is_empty() && r.len() as f32 <= merged.len() as f32 * 0.85;
    // Was kleiner ist als der Fehler, darf in der Ferne ganz verschwinden
    let mut r = less(if figure { base } else { base | SimplifyOptions::Prune });
    if !enough(&r) && !figure {
        // Zu viele Texturnähte: darüber hinweg vereinfachen. Der Fehler zählt dafür mehr, so kommt es erst weit
        // weg vor
        r = less(base | SimplifyOptions::Prune | SimplifyOptions::Permissive);
        err = err.max(group[0].sphere[3] * 0.012);
    }
    if !enough(&r) {
        return None;
    }
    if figure {
        err = err.max(missing(merged, &r, s.verts, s.pos_id));
    }
    // Hülle und Fehler wachsen nach oben immer an, so ist der Schnitt eindeutig.
    let mid = |n: &Node| Vec3::new(n.sphere[0], n.sphere[1], n.sphere[2]);
    let c = group.iter().map(|n| mid(n)).sum::<Vec3>() / group.len() as f32;
    let radius = group.iter().map(|n| c.distance(mid(n)) + n.sphere[3]).fold(0.0, f32::max);
    let err = group.iter().map(|n| n.err).fold(err, f32::max) * 1.0001 + 1e-7;
    Some(Coarse { parts: split(&r, s.vd), sphere: [c.x, c.y, c.z, radius], err, moved: vec![] })
}
