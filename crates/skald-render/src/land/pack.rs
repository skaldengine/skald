use glam::{Vec2, Vec3};
use skald_asset::{FAN, FINEST, HERE, LEAF, Node, PageCluster as Cluster, Vertex, hull, tree};
use skald_land::tile::{Corner, QUADS, SIDE, SKIRT, Tile, Topology, rim, topology};

pub const VERTS: usize = SIDE * SIDE + SKIRT;
const HALF: usize = QUADS / 2;
const GROUP: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub clusters: u64,
    pub nodes: u64,
    pub size: u64,
}
pub fn shape(clusters: usize) -> Shape {
    shape_of(VERTS, clusters)
}
fn shape_of(verts: usize, clusters: usize) -> Shape {
    let up = |n: usize| n.next_multiple_of(64) as u64;
    let c = up(verts * size_of::<Vertex>());
    let k = c + up(clusters * size_of::<Cluster>());
    Shape { clusters: c, nodes: k, size: k + up(nodes(clusters) * size_of::<Node>()) }
}
pub fn nodes(clusters: usize) -> usize {
    let mut row = clusters.div_ceil(GROUP);
    let mut all = row + 1;
    while row > FAN {
        row = row.div_ceil(FAN);
        all += row;
    }
    all
}

pub struct Tris {
    pub data: Vec<u8>,
    pub off: [u64; 4],
    pub rt: u32,
}
fn hem(a: u32, b: u32, below_a: u32, below_b: u32) -> [u32; 6] {
    [a, below_a, b, b, below_b, below_a]
}
pub fn tris(t: &Topology, holes: bool) -> Tris {
    let small: Vec<u32> = t.tris.iter().map(|c| c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16).collect();
    let mut rt = vec![];
    if holes {
        for c in &t.clusters[..t.ground] {
            for f in &t.tris[c[2] as usize..][..c[3] as usize] {
                rt.extend(f.map(|i| t.verts[c[0] as usize + i as usize]));
            }
        }
    } else {
        for j in 0..HALF {
            for i in 0..HALF {
                let a = (j * 2 * SIDE + i * 2) as u32;
                let (b, c, d) = (a + 2, a + 2 * SIDE as u32, a + 2 * SIDE as u32 + 2);
                rt.extend([a, d, b, a, c, d]);
            }
        }
    }
    let ground = rt.len() / 3;
    if holes {
        for c in &t.clusters[t.ground..] {
            for f in t.tris[c[2] as usize..][..c[3] as usize].chunks_exact(2) {
                let [a, b, down] = f[0].map(|i| t.verts[c[0] as usize + i as usize]);
                rt.extend(hem(a, b, down, t.verts[c[0] as usize + f[1][1] as usize]));
            }
        }
    } else {
        for (side, k) in (0..4).flat_map(|s| (0..QUADS).step_by(2).map(move |k| (s, k))) {
            let down = (SIDE * SIDE + side * SIDE + k) as u32;
            rt.extend(hem(rim(side, k) as u32, rim(side, k + 2) as u32, down, down + 2));
        }
    }
    let n = rt.len() / 3;
    let kinds: Vec<u32> = (0..n).map(|k| (k >= ground) as u32).collect();
    let parts: [&[u8]; 4] = [
        bytemuck::cast_slice(&t.verts),
        bytemuck::cast_slice(&small),
        bytemuck::cast_slice(&rt),
        bytemuck::cast_slice(&kinds),
    ];
    let (mut data, mut off) = (vec![], [0; 4]);
    for (o, p) in off.iter_mut().zip(parts) {
        data.resize(data.len().next_multiple_of(64), 0);
        *o = data.len() as u64;
        data.extend_from_slice(p);
    }
    Tris { data, off, rt: n as u32 }
}
pub fn own(t: &Tile) -> Option<Topology> {
    (!t.holes.is_empty()).then(|| topology(&t.holes))
}

fn byte(x: f32) -> u32 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32
}
fn oct(n: Vec3) -> Vec2 {
    let n = n / n.abs().element_sum();
    let e = if n.z >= 0.0 { n.truncate() } else { (1.0 - Vec2::new(n.y, n.x).abs()) * Vec2::new(sign(n.x), sign(n.y)) };
    e * 0.5 + 0.5
}
fn sign(x: f32) -> f32 {
    if x >= 0.0 { 1.0 } else { -1.0 }
}

fn vertex(c: &Corner, x: f32, z: f32, down: f32) -> Vertex {
    let (n, m) = (oct(c.normal) * 65535.0, (oct(c.coarse_normal) * 4095.0).round());
    Vertex {
        pos: [x, c.y - down, z],
        normal: n.x.round() as u32 | (n.y.round() as u32) << 16,
        tangent: byte(c.light) | byte(c.moist) << 8 | byte(c.canopy) << 16 | byte(c.water) << 24,
        uv: [c.coarse - down, m.x * 4096.0 + m.y],
        color: c.ground.to_le_bytes(),
    }
}
pub fn tile(t: &Tile, cell: f32, topo: &Topology) -> Vec<u8> {
    let step = t.key.cell(cell);
    let skirt = t.skirt(cell);
    let at = |k: usize, down: f32| vertex(&t.v[k], (k % SIDE) as f32 * step, (k / SIDE) as f32 * step, down);
    let mut v: Vec<Vertex> = (0..SIDE * SIDE).map(|k| at(k, 0.0)).collect();
    v.extend((0..SKIRT).map(|k| at(rim(k / SIDE, k % SIDE), skirt)));
    bytes(&v, topo, shape(topo.clusters.len())).0
}
pub fn ray_points(t: &Tile, cell: f32) -> impl Iterator<Item = [f32; 3]> {
    let step = t.key.cell(cell);
    let below = (0..SKIRT).map(|k| rim(k / SIDE, k % SIDE));
    let at = move |k: usize| ((k % SIDE) as f32 * step, (k / SIDE) as f32 * step);
    (0..SIDE * SIDE).chain(below).map(at).zip(&t.rays).map(|((x, z), y)| [x, *y, z])
}
fn bytes(v: &[Vertex], topo: &Topology, s: Shape) -> (Vec<u8>, [u32; 2]) {
    let clusters: Vec<Cluster> = topo.clusters.iter().map(|c| cluster(c, topo, v)).collect();
    let groups = clusters.chunks(GROUP).enumerate().map(|(k, c)| group(k, c)).collect();
    let (nodes, depth) = tree(vec![groups]);
    let mut out = vec![0u8; s.size as usize];
    let mut put = |at: u64, d: &[u8]| out[at as usize..at as usize + d.len()].copy_from_slice(d);
    put(0, bytemuck::cast_slice(v));
    put(s.clusters, bytemuck::cast_slice(&clusters));
    put(s.nodes, bytemuck::cast_slice(&nodes));
    (out, [nodes.len() as u32, depth])
}
pub fn body(points: &[Vec3], skin: &[Corner], topo: &Topology) -> (Vec<u8>, Shape, Tris, [u32; 2]) {
    let v: Vec<Vertex> = points.iter().zip(skin).map(|(p, c)| vertex(c, p.x, p.z, 0.0)).collect();
    let s = shape_of(v.len(), topo.clusters.len());
    let (mut data, tree) = bytes(&v, topo, s);
    let mut t = tris(topo, true);
    t.off.iter_mut().for_each(|o| *o += data.len() as u64);
    data.append(&mut t.data);
    (data, s, t, tree)
}
fn cluster(c: &[u32; 4], t: &Topology, v: &[Vertex]) -> Cluster {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for i in &t.verts[c[0] as usize..][..c[1] as usize] {
        let p = &v[*i as usize];
        for y in [p.pos[1], p.uv[0]] {
            let q = Vec3::new(p.pos[0], y, p.pos[2]);
            (lo, hi) = (lo.min(q), hi.max(q));
        }
    }
    let m = (lo + hi) * 0.5;
    let sphere = [m.x, m.y, m.z, m.distance(hi)];
    Cluster {
        sphere,
        cone: [0, 0, 0, 127],
        vert_off: c[0],
        tri_off: c[2],
        counts: c[1] | c[3] << 8,
        lod_sphere: sphere,
        lod_error: 0.0,
        parent_error: 1e30,
        child: FINEST,
        ..Cluster::default()
    }
}
fn group(k: usize, c: &[Cluster]) -> Node {
    let sphere = hull(c.iter().map(|c| &c.sphere));
    let (first, count) = ((k * GROUP) as u32, LEAF | c.len() as u32);
    Node { sphere, lod_sphere: sphere, error: 1e30, first, count, page: HERE }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::tile::Key;
    fn bowl() -> Tile {
        let v = (0..SIDE * SIDE)
            .map(|k| {
                let y = ((k % SIDE) as f32 - 28.0).abs() * 0.1;
                Corner { y, coarse: y + 0.2, normal: Vec3::Y, coarse_normal: Vec3::Y, ground: 15, ..Default::default() }
            })
            .collect();
        let rays = vec![0.0; VERTS];
        Tile { key: Key { level: 0, x: 0, z: 0 }, v, lo: 0.0, hi: 3.0, error: 0.2, holes: vec![], rays }
    }
    #[test]
    fn everything_lies_inside_its_hull() {
        let (t, topo) = (bowl(), topology(&[]));
        let s = shape(topo.clusters.len());
        let d = tile(&t, 0.25, &topo);
        assert_eq!(d.len() as u64, s.size);
        let v: &[Vertex] = bytemuck::cast_slice(&d[..VERTS * 32]);
        let c: &[Cluster] =
            bytemuck::cast_slice(&d[s.clusters as usize..][..topo.clusters.len() * size_of::<Cluster>()]);
        let k: &[Node] = bytemuck::cast_slice(&d[s.nodes as usize..][..nodes(topo.clusters.len()) * size_of::<Node>()]);
        assert_eq!((k.len(), k[0].first, k[0].count), (10, 1, 9));
        assert_eq!((k[1].count, k[2].first, k[9].first), (LEAF | 8, 8, 64));
        for (n, (c, q)) in c.iter().zip(&topo.clusters).enumerate() {
            let m = Vec3::from_slice(&c.sphere[..3]);
            for i in &topo.verts[q[0] as usize..][..q[1] as usize] {
                let p = Vec3::from(v[*i as usize].pos);
                assert!(
                    m.distance(p) <= c.sphere[3] + 1e-3
                        && m.distance(p.with_y(v[*i as usize].uv[0])) <= c.sphere[3] + 1e-3
                );
            }
            let big = &k[1 + n / GROUP];
            assert!(m.distance(Vec3::from_slice(&big.sphere[..3])) + c.sphere[3] <= big.sphere[3] + 1e-3);
        }
    }
    #[test]
    fn shared_triangles_cover_the_tile() {
        let t = tris(&topology(&[]), false);
        assert_eq!(t.rt, 28 * 28 * 2 + 4 * 28 * 2);
        let i: &[u32] = bytemuck::cast_slice(&t.data[t.off[2] as usize..][..t.rt as usize * 12]);
        assert!(
            i.iter().all(|i| (*i as usize) < VERTS) && i[..28 * 28 * 6].iter().all(|i| (*i as usize) < SIDE * SIDE)
        );
        assert_eq!(tris(&topology(&[3]), true).rt, 56 * 56 * 2 - 2 + 4 * 56 * 2 - 2);
        assert_eq!(oct(Vec3::Z), Vec2::splat(0.5));
    }
}
