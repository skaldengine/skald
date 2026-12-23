//! Aus dem fertigen Netz werden ein Block, der immer auf der Karte liegt, und Seiten, die nach Bedarf kommen.
use super::{
    Blob, Corner, FINEST, GROW_BLADES, GROW_CARDS, Grid, HERE, Node, PAGE, PageCluster, cluster_size,
    groups::{Group, Groups, groups},
    seams::seams,
    tree::{LEAF, ball, hull, tree},
    uv_range,
};
use crate::mesh::{Cluster, Mesh};
use rayon::prelude::*;

/// Netze bis zu dieser Größe kommen am Stück
const SMALL: usize = 256 << 10;
/// So viel Grobes liegt von großen Netzen immer auf der Karte
const COARSE: usize = 128 << 10;
/// Eine Seite muss jeden Cluster mit 8 Bit benennen können
const CROWD: usize = 255;

/// Was aus einem Netz wird, siehe [`super::Model`]
pub struct Parts {
    pub grid: Grid,
    pub nodes: Vec<Node>,
    pub depth: u32,
    pub root: Blob,
    pub pages: Vec<Blob>,
    /// Zu jeder Seite die gröberen, ohne die sie nicht gezeichnet werden darf
    pub needs: Vec<Vec<u32>>,
}

/// Figuren verformen gemeinsame Ecken, deshalb bleiben ihre Listen ganz. Nur die Reihenfolge der Cluster ändert sich.
pub fn whole(m: &Mesh) -> (Vec<Node>, u32, Vec<PageCluster>) {
    let g = groups(&m.clusters);
    let (mut out, mut place) = (vec![], vec![]);
    for x in &g.all {
        place.push((out.len() as u32, HERE));
        let one = |c: &u32| {
            let old = &m.clusters[*c as usize];
            PageCluster { vert_off: old.vert_off, tri_off: old.tri_off, grow: 0, ..record(old, FINEST, [0.0; 4]) }
        };
        out.extend(x.members.iter().map(one));
    }
    let (nodes, depth) = nodes(m, &g, &place);
    (nodes, depth, out)
}

pub fn build(m: &Mesh) -> Parts {
    let grid = Grid::new(m.info.min, m.info.max);
    let g = groups(&m.clusters);
    let (pages, first) = share(m, &g.all);
    // Seite und Platz jeder Gruppe
    let mut place = vec![(0u32, HERE); g.all.len()];
    let mut n = 0;
    for (k, x) in g.all[..first].iter().enumerate() {
        place[k].0 = n;
        n += x.members.len() as u32;
    }
    for (p, r) in pages.iter().enumerate() {
        let mut n = 0;
        for k in r.clone() {
            place[k] = (n, p as u32);
            n += g.all[k].members.len() as u32;
        }
    }
    let fixed = seams(m);
    let make = |r: std::ops::Range<usize>| blob(m, &g, &g.all[r], &grid, &place, &fixed);
    let root = make(0..first);
    let (nodes, depth) = nodes(m, &g, &place);
    let needs = needs(&g, &place, pages.len());
    Parts { grid, nodes, depth, root, needs, pages: pages.into_par_iter().map(make).collect() }
}

/// Gruppen auf Seiten verteilen. Liefert die Seiten und wie viele Gruppen vorn immer da sind
fn share(m: &Mesh, all: &[Group]) -> (Vec<std::ops::Range<usize>>, usize) {
    let size = |g: &Group| -> usize {
        g.members.iter().map(|c| &m.clusters[*c as usize]).map(|c| cluster_size(c.verts(), c.tris())).sum()
    };
    if all.iter().map(size).sum::<usize>() <= SMALL {
        return (vec![], all.len());
    }
    let (mut first, mut sum) = (0, 0);
    while first < all.len() && (all[first].level == 0 || sum + size(&all[first]) <= COARSE) {
        sum += size(&all[first]);
        first += 1;
    }
    let (mut pages, mut from, mut full, mut count) = (vec![], first, 0, 0);
    for (k, g) in all.iter().enumerate().skip(first) {
        let s = size(g);
        assert!(s <= PAGE && g.members.len() <= 64, "a group of clusters does not fit into a page");
        if full + s > PAGE || count + g.members.len() > CROWD {
            pages.push(from..k);
            (from, full, count) = (k, 0, 0);
        }
        (full, count) = (full + s, count + g.members.len());
    }
    if from < all.len() {
        pages.push(from..all.len());
    }
    (pages, first)
}

fn record(c: &Cluster, child: u32, uv: [f32; 4]) -> PageCluster {
    PageCluster {
        sphere: c.sphere,
        lod_sphere: c.lod_sphere,
        uv,
        cone: c.cone,
        counts: c.counts,
        lod_error: c.lod_error,
        parent_error: c.parent_error,
        child,
        grow: c.grow,
        ..Default::default()
    }
}

fn blob(m: &Mesh, g: &Groups, some: &[Group], grid: &Grid, place: &[(u32, u32)], fixed: &[bool]) -> Blob {
    let mut b = Blob::default();
    for i in some.iter().flat_map(|x| &x.members) {
        let c = &m.clusters[*i as usize];
        let mut v = m.cluster_verts[c.vert_off as usize..][..c.verts()].to_vec();
        let mut t: Vec<u8> = m.cluster_tris[c.tri_off as usize..][..c.tris()]
            .iter()
            .flat_map(|t| [*t as u8, (t >> 8) as u8, (t >> 16) as u8])
            .collect();
        // Was wächst, findet die Ecken seines Nachbarn an ihrer Nummer
        if c.grow & (GROW_BLADES | GROW_CARDS) == 0 {
            meshopt::optimize_meshlet_level(&mut v, &mut t, 3);
        }
        let ids = v;
        let v: Vec<_> = ids.iter().map(|k| m.vertices[*k as usize]).collect();
        let uv = uv_range(v.iter().map(|v| v.uv));
        b.corners.extend(v.iter().zip(&ids).map(|(v, k)| {
            let mut c = Corner::pack(v, grid, &uv);
            c.frame |= if fixed[*k as usize] { Corner::FIXED } else { 0 };
            c
        }));
        b.tris.extend_from_slice(bytemuck::cast_slice(&t));
        let child = g.child[*i as usize].map_or(FINEST, |k| place[k as usize].1);
        b.clusters.push(record(c, child, uv));
    }
    b.link();
    b
}

fn nodes(m: &Mesh, g: &Groups, place: &[(u32, u32)]) -> (Vec<Node>, u32) {
    let mut levels: Vec<Vec<Node>> = vec![];
    for (x, (first, page)) in g.all.iter().zip(place) {
        let own = hull(x.members.iter().map(|c| &m.clusters[*c as usize].sphere));
        // Wurzeln ersetzt nichts: Ihr Fehler ist nie klein genug
        let root = x.error == f32::MAX;
        let node = Node {
            sphere: own,
            lod_sphere: if root { own } else { x.sphere },
            error: if root { 1e30 } else { x.error },
            first: *first,
            count: LEAF | x.members.len() as u32,
            page: *page,
        };
        debug_assert!(ball(&own).1.is_finite());
        levels.resize(levels.len().max(x.level as usize + 1), vec![]);
        levels[x.level as usize].push(node);
    }
    tree(levels)
}

/// Eine Seite braucht jede, in der etwas aus ihr Vereinfachtes liegt: Sonst wüsste dort niemand, dass es Feineres gibt.
fn needs(g: &Groups, place: &[(u32, u32)], pages: usize) -> Vec<Vec<u32>> {
    let mut out = vec![vec![]; pages];
    for (c, k) in g.child.iter().enumerate() {
        let Some(k) = k else { continue };
        let (fine, coarse) = (place[*k as usize].1, place[g.of[c] as usize].1);
        if fine != HERE && coarse != HERE && fine != coarse {
            out[fine as usize].push(coarse);
        }
    }
    for v in &mut out {
        v.sort_unstable();
        v.dedup();
    }
    out
}
