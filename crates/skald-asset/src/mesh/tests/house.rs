use super::{
    closed::{fence, rock},
    cut, errors,
    thick::made,
};
use crate::mesh::{
    Mesh, RawMesh, Vertex,
    hierarchy::{Care, Surface},
    holes::hole,
    pack_normal, unpack_normal,
};
use glam::Vec3;
use meshopt::VertexDataAdapter;

const SIZE: Vec3 = Vec3::new(22.0, 10.0, 11.0);

fn quad(m: &mut RawMesh, p: [Vec3; 4], material: u32) {
    let i = m.vertices.len() as u32;
    let normal = pack_normal((p[1] - p[0]).cross(p[2] - p[0]).normalize());
    m.vertices.extend(p.map(|p| Vertex { pos: p.into(), normal, ..Default::default() }));
    m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    m.tri_material.extend([material; 2]);
}

fn facade(m: &mut RawMesh, along: Vec3, columns: usize, pane: u32) {
    let (out, half) = (along.cross(Vec3::Y), SIZE * 0.5);
    let (long, deep) = (along.abs().dot(SIZE), out.abs().dot(half));
    let (wide, high) = (long / columns as f32, SIZE.y / 3.0);
    let at = |x: f32, y: f32, z: f32| along * (x - long * 0.5) + Vec3::Y * y + out * (deep + z);
    for k in 0..columns * 3 {
        let (x, y) = ((k % columns) as f32 * wide, (k / columns) as f32 * high);
        let (x1, y1) = (x + wide, y + high);
        let (a, b, low, top) = (x + (wide - 1.3) * 0.5, x + (wide + 1.3) * 0.5, y + 0.9, y + 2.6);
        let mut flat = |x: f32, y: f32, x1: f32, y1: f32, z: f32| {
            let material = if z < 0.0 { pane } else { 0 };
            quad(m, [at(x, y, z), at(x1, y, z), at(x1, y1, z), at(x, y1, z)], material);
        };
        flat(x, y, x1, low, 0.0);
        flat(x, top, x1, y1, 0.0);
        flat(x, low, a, top, 0.0);
        flat(b, low, x1, top, 0.0);
        flat(a, low, b, top, -0.16);
        let round = [(a, low), (b, low), (b, top), (a, top)];
        for i in 0..4 {
            let ((p, q), (r, s)) = (round[i], round[(i + 1) % 4]);
            quad(m, [at(p, q, 0.0), at(r, s, 0.0), at(r, s, -0.16), at(p, q, -0.16)], 0);
        }
    }
}

fn open(tris: &[[[f32; 3]; 3]]) -> f32 {
    let front: Vec<[Vec3; 3]> = tris
        .iter()
        .map(|t| t.map(Vec3::from))
        .filter(|t| t[0].z + t[1].z + t[2].z > 0.0 && (t[1] - t[0]).cross(t[2] - t[0]).z > 1e-6)
        .collect();
    let (mut all, mut open) = (0, 0);
    for k in 0..100 * 46 {
        let p = Vec3::new((k % 100) as f32 * 0.21 - 10.4, (k / 100) as f32 * 0.2 + 0.4, 0.0);
        let inside = |t: &[Vec3; 3]| (0..3).all(|k| (t[(k + 1) % 3] - t[k]).cross(p - t[k]).z > -1e-3);
        all += 1;
        open += !front.iter().any(inside) as usize;
    }
    open as f32 / all as f32
}

fn house(pane: u32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["wall".into(), "pane".into()], ..Default::default() };
    facade(&mut m, Vec3::X, 9, pane);
    facade(&mut m, Vec3::NEG_X, 9, pane);
    facade(&mut m, Vec3::Z, 4, pane);
    facade(&mut m, Vec3::NEG_Z, 4, pane);
    let (x, y, z) = (SIZE.x * 0.5, SIZE.y, SIZE.z * 0.5);
    quad(&mut m, [Vec3::new(-x, y, z), Vec3::new(x, y, z), Vec3::new(x, y, -z), Vec3::new(-x, y, -z)], 0);
    m
}

fn turned(m: &Mesh, error: f32) -> f32 {
    let (mut all, mut wrong) = (0.0, 0.0);
    for c in m.clusters.iter().filter(|c| c.in_cut(error)) {
        for v in (0..c.tris()).map(|t| m.corners(c, t).map(|i| m.vertices[i as usize])) {
            let p = v.map(|v| Vec3::from(v.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let off = v.iter().any(|v| unpack_normal(v.normal).dot(n.normalize_or_zero()) < 0.5);
            all += n.length();
            wrong += if off { n.length() } else { 0.0 };
        }
    }
    wrong / all
}

#[test]
fn many_panes_of_their_own_material_are_no_leaves() {
    let (mut m, one) = (house(1), house(1));
    for k in 1..4 {
        let first = m.vertices.len() as u32;
        let moved = |v: &Vertex| Vertex { pos: [v.pos[0] + 40.0 * k as f32, v.pos[1], v.pos[2]], ..*v };
        m.vertices.extend(one.vertices.iter().map(moved));
        m.indices.extend(one.indices.iter().map(|i| i + first));
        m.tri_material.extend(&one.tri_material);
    }
    let m = m.cook(&[], &[]).unwrap();
    for error in [0.4, 0.8, 1.2, 1.6, 2.0] {
        let far = open(&cut(&m, error));
        assert!(far < 0.02, "{error} m allowed: {:.1} % open", far * 100.0);
    }
}

#[test]
fn a_house_far_away_has_no_holes_where_its_windows_are() {
    let m = house(0).cook(&[], &[]).unwrap();
    let whole = cut(&m, 0.0);
    assert_eq!(open(&whole), 0.0);
    for error in [0.4, 0.8, 1.2, 1.6, 2.0] {
        let far = cut(&m, error);
        let open = open(&far);
        assert!(open < 0.02, "{error} m allowed: {:.1} % open, {} triangles", open * 100.0, far.len());
        let turned = turned(&m, error);
        assert!(turned < 0.02, "{error} m allowed: {:.1} % of the walls are lit from the side", turned * 100.0);
    }
    let last = cut(&m, m.info.radius * 4.0).len();
    assert!(last * 2 < whole.len(), "{last} of {} triangles from very far away", whole.len());
}

#[test]
fn corners_that_differ_by_a_rounding_error_are_one() {
    let wide = 22.0f32 / 9.0;
    let (one, two) = (5.0 * wide + wide, 6.0 * wide);
    assert!(one != two, "the walls of the house meet with a rounding error");
    let mut m = RawMesh::default();
    m.vertices.extend([one, two, two + 1e-3, -22.0].map(|x| Vertex { pos: [x, 3.0, 5.5], ..Default::default() }));
    m.join_corners();
    let x: Vec<f32> = m.vertices.iter().map(|v| v.pos[0]).collect();
    assert_eq!(x, [one, one, two + 1e-3, -22.0]);
}

#[test]
fn only_corners_at_an_open_edge_are_joined() {
    let mut m = rock();
    let (a, b) = (10 * 49 + 20, 10 * 49 + 21);
    m.vertices[b].pos = m.vertices[a].pos.map(|x| x + 4e-7);
    let places = |m: &RawMesh| m.vertices.iter().map(|v| v.pos).collect::<Vec<_>>();
    let before = places(&m);
    m.join_corners();
    assert!(places(&m) == before, "a closed surface has no slit that joining could close");
    let gone = m.indices.chunks_exact(3).position(|t| [a, b].iter().all(|i| t.contains(&(*i as u32)))).unwrap();
    m.indices.drain(gone * 3..gone * 3 + 3);
    m.tri_material.remove(gone);
    m.join_corners();
    assert_eq!(m.vertices[a].pos, m.vertices[b].pos);
}

#[test]
fn turning_corners_to_the_light_changes_no_shape() {
    let mut walls = house(0);
    walls.join_corners();
    walls.clean();
    for (name, raw) in [("house", walls), ("fence", fence())] {
        let [plain, right] =
            [false, true].map(|turned| made(&raw, Care { thick: true, turned, rods: false, sticks: false }, true));
        let mut steps = errors(&plain);
        steps.dedup();
        let shape = |m: &Mesh, e: f32| {
            let mut all: Vec<_> = cut(m, e).into_iter().map(|t| t.map(|p| p.map(f32::to_bits))).collect();
            all.sort_unstable();
            all
        };
        for e in &steps {
            assert!(shape(&plain, *e) == shape(&right, *e), "{name}: another shape where {e} m are allowed");
        }
        let worst = |m: &Mesh| steps.iter().map(|e| turned(m, *e)).fold(0.0, f32::max);
        assert!(worst(&right) <= worst(&plain), "{name}: {} became {}", worst(&plain), worst(&right));
        assert!(name != "house" || worst(&plain) > 0.02, "nothing was turned: {}", worst(&plain));
    }
}

#[test]
fn a_wall_of_many_tiles_that_nearly_touch_stays_closed() {
    let mut m = RawMesh { materials: vec!["tile".into()], ..Default::default() };
    let (wide, high) = (SIZE.x / 24.0, SIZE.y / 12.0);
    for k in 0..24 * 12 {
        let off = |step: usize| ((k * step) % 7) as f32 * 8e-7;
        let (x, y) = ((k % 24) as f32 * wide - 11.0 + off(3), (k / 24) as f32 * high + off(2));
        let at = |x: f32, y: f32| Vec3::new(x, y, 5.5);
        quad(&mut m, [at(x, y), at(x + wide, y), at(x + wide, y + high), at(x, y + high)], 0);
    }
    assert!(m.has_leaves(), "before anything is joined the tiles are as loose as leaves");
    let m = m.cook(&[], &[]).unwrap();
    for error in [0.1, 0.4, 0.8, 1.2, 2.0] {
        let far = cut(&m, error);
        assert!(open(&far) < 0.02, "{error} m allowed: {:.1} % open, {} triangles", open(&far) * 100.0, far.len());
    }
}

#[test]
fn a_hole_is_as_wide_as_what_one_sees_through_it() {
    let mut m = RawMesh::default();
    let mut tile = |x: f32, y: f32, z: f32| {
        let p = Vec3::new(x, y, z);
        quad(&mut m, [p, p + Vec3::X, p + Vec3::X + Vec3::Y, p + Vec3::Y], 0);
    };
    for k in 0..64 {
        tile((k % 8) as f32, (k / 8) as f32, 0.0);
    }
    tile(3.0, 4.0, -0.1);
    tile(10.0, 4.0, 0.0);
    let vd = VertexDataAdapter::new(bytemuck::cast_slice(&m.vertices), size_of::<Vertex>(), 0).unwrap();
    let pos_id = meshopt::generate_position_remap(&vd);
    let s = Surface { verts: &m.vertices, vd: &vd, attrs: &[], weight: &[], pos_id: &pos_id, fixed: &[], open: &[] };
    let of = |tiles: std::ops::Range<usize>| &m.indices[tiles.start * 6..tiles.end * 6];
    let all = of(0..66);
    let mut locks = vec![false; m.vertices.len()];
    let look = |tiles: &[&[u32]], locks: &[bool]| hole(all, &tiles.concat(), &s, locks, 0.2);
    assert_eq!(look(&[all], &locks), 0.0);
    assert_eq!(look(&[of(0..35), of(36..66)], &locks), 0.0, "something close behind closes it");
    assert_eq!(look(&[of(0..64)], &locks), 0.0, "a loose piece that is gone tears nothing");
    let found = look(&[of(0..35), of(36..64)], &locks);
    assert!((found - 1.0).abs() < 0.3, "{found}");
    locks[m.vertices.len() - 1] = true;
    let found = look(&[of(0..65)], &locks);
    assert!((found - 1.0).abs() < 0.3, "a pane whose wall lies in the next group is no loose piece: {found}");
}
