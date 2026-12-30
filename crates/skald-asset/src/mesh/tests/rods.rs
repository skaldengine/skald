use super::{cut, errors, thick::made, thick::sums};
use crate::mesh::{Mesh, RawMesh, Vertex, hierarchy::Care, pack_normal};
use glam::Vec3;
use std::{collections::BTreeMap, f32::consts::TAU};

const RINGS: u32 = 16;
const SIDES: u32 = 6;

fn tube(m: &mut RawMesh, name: f32, root: Vec3, way: Vec3, [long, lift]: [f32; 2], wide: [f32; 2]) -> [Vec3; 3] {
    let side = way.cross(if way.y.abs() < 0.95 { Vec3::Y } else { Vec3::Z }).normalize();
    let up = side.cross(way);
    let mid = |t: f32| root + way * t * long + up * t * t * lift;
    let first = m.vertices.len() as u32;
    for (r, s) in (0..RINGS).flat_map(|r| (0..SIDES).map(move |s| (r, s))) {
        let t = r as f32 / (RINGS - 1) as f32;
        let (sin, cos) = (s as f32 / SIDES as f32 * TAU).sin_cos();
        let n = side * cos + up * sin;
        let pos = (mid(t) + n * (wide[0] + (wide[1] - wide[0]) * t)).into();
        let uv = [name, 0.0];
        m.vertices.push(Vertex { pos, normal: pack_normal(n), uv, color: [255; 4], ..Default::default() });
    }
    for (r, s) in (0..RINGS - 1).flat_map(|r| (0..SIDES).map(move |s| (r, s))) {
        let (a, b) = (first + r * SIDES + s, first + r * SIDES + (s + 1) % SIDES);
        m.indices.extend([a, a + SIDES, b, b, a + SIDES, b + SIDES]);
    }
    m.tri_material.resize(m.indices.len() / 3, 0);
    [0.4, 0.6, 0.8].map(mid)
}

fn way(b: u32) -> Vec3 {
    let (sin, cos) = (b as f32 * 2.4).sin_cos();
    Vec3::new(cos, 0.3 + (b % 7) as f32 * 0.1, sin).normalize()
}

fn branch(m: &mut RawMesh, name: f32, b: u32) -> [Vec3; 3] {
    let root = Vec3::Y * (1.0 + b as f32 * 0.1);
    tube(m, name, root, way(b), [1.0 + (b % 5) as f32 * 0.4, 0.2], [0.011, 0.0055])
}

fn tree(branches: u32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["bark".into()], ..Default::default() };
    for b in 0..branches {
        branch(&mut m, 0.0, b);
    }
    m
}

const TRUNK: u32 = 1000;
pub(super) fn whole_tree() -> RawMesh {
    let mut m = RawMesh { materials: vec!["bark".into()], ..Default::default() };
    tube(&mut m, TRUNK as f32, Vec3::ZERO, Vec3::Y, [8.0, 0.0], [0.1, 0.01]);
    for b in 0..60 {
        for (n, at) in branch(&mut m, (b * 4) as f32, b).into_iter().enumerate() {
            let k = b * 4 + n as u32 + 1;
            tube(&mut m, k as f32, at, way(k * 5 + 3), [0.4, 0.05], [0.004, 0.002]);
        }
    }
    m
}

fn both(raw: &RawMesh) -> [Mesh; 2] {
    [false, true].map(|rods| made(raw, Care { thick: true, turned: true, rods, sticks: false }, true))
}

fn seen(m: &Mesh, error: f32) -> (usize, f32) {
    let all = cut(m, error);
    let area = |v: &[[f32; 3]; 3]| {
        let [a, b, c] = v.map(Vec3::from);
        (b - a).cross(c - a).length() * 0.5
    };
    (all.len(), all.iter().map(area).sum())
}

fn shaken(mut m: RawMesh, shift: usize) -> RawMesh {
    for (i, v) in m.vertices.iter_mut().enumerate() {
        v.pos[i % 3] += ((i * 7 + shift * 13) % 11) as f32 * shift as f32 * 1e-7;
    }
    m
}

#[test]
fn many_thin_branches_keep_their_area_on_every_level() {
    for shift in 0..8 {
        branches_keep_their_area(&shaken(tree(60), shift), shift);
    }
}

fn branches_keep_their_area(raw: &RawMesh, shift: usize) {
    let [plain, rods] = both(raw);
    let (tris, full) = seen(&plain, 0.0);
    assert_eq!(tris, raw.tri_material.len());
    let mut levels = [errors(&plain), errors(&rods)].concat();
    levels.sort_by(f32::total_cmp);
    levels.dedup();
    let least = levels.iter().map(|e| seen(&plain, *e).1).fold(f32::MAX, f32::min);
    assert!(least < full * 0.1, "without the rule {least} of {full} m² are left, so this tests nothing");
    for e in levels {
        let ((before, _), (now, area)) = (seen(&plain, e * 0.999), seen(&rods, e));
        let at = format!("shift {shift}, error {e}");
        assert!(area > full * 0.7 && area < full * 1.2, "{at}: {area} of {full} m² with {now} triangles");
        assert!(now as f32 <= before as f32 * 1.1 + tris as f32 * 0.03, "{at}: {now} triangles, before {before}");
    }
    let sum = |m: &Mesh| m.clusters.iter().map(|c| c.tris()).sum::<usize>();
    assert!(sum(&rods) as f32 <= sum(&plain) as f32 * 1.1, "{} triangles, before {}", sum(&rods), sum(&plain));
}

fn with_a_broom(mut m: RawMesh) -> (RawMesh, f32) {
    let (root, before) = (Vec3::Y * 0.5, m.vertices.len() as u32);
    let uv = [1.0, 0.0];
    let mut put = |p: Vec3, n: Vec3| {
        m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(n), uv, color: [255; 4], ..Default::default() });
        m.vertices.len() as u32 - 1
    };
    let top = put(root, Vec3::Y);
    for b in 0..40 {
        let (sin, cos) = (b as f32 * 2.4).sin_cos();
        let lean = 0.1 + (b % 8) as f32 * 0.03;
        let way = Vec3::new(cos * lean, -1.0, sin * lean).normalize();
        let side = way.cross(Vec3::Z).normalize();
        let up = side.cross(way);
        let long = 0.4 + (b % 5) as f32 * 0.025;
        let mut last = [top; SIDES as usize];
        for r in 1..=12 {
            let ring: [u32; SIDES as usize] = std::array::from_fn(|s| {
                let (sin, cos) = (s as f32 / SIDES as f32 * TAU).sin_cos();
                let n = side * cos + up * sin;
                put(root + way * long * r as f32 / 12.0 + n * 0.004, n)
            });
            for (s, t) in (0..SIDES as usize).map(|s| (s, (s + 1) % SIDES as usize)) {
                if r > 1 {
                    m.indices.extend([last[s], ring[s], last[t]]);
                }
                m.indices.extend([last[t], ring[s], ring[t]]);
            }
            last = ring;
        }
    }
    m.tri_material = vec![0; m.indices.len() / 3];
    let area = |t: &[u32]| {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(m.vertices[t[k] as usize].pos));
        (b - a).cross(c - a).length() * 0.5
    };
    let full: f32 = m.indices.chunks_exact(3).filter(|t| t[0] >= before).map(area).sum();
    (m, full)
}

#[test]
fn a_broom_among_loose_twigs_is_lost_only_where_nobody_sees_it() {
    let (raw, full) = with_a_broom(tree(30));
    for shift in 0..8 {
        broom_stays(&shaken(raw.clone(), shift), full, shift);
    }
}

fn broom_stays(raw: &RawMesh, full: f32, shift: usize) {
    let m = made(raw, Care { thick: true, turned: true, rods: true, sticks: false }, true);
    for e in errors(&m) {
        let mut area = 0.0;
        for c in m.clusters.iter().filter(|c| c.in_cut(e)) {
            for v in (0..c.tris()).map(|t| m.corners(c, t).map(|i| m.vertices[i as usize])) {
                let [a, b, c] = v.map(|v| Vec3::from(v.pos));
                area += if v[0].uv[0] > 0.5 { (b - a).cross(c - a).length() * 0.5 } else { 0.0 };
            }
        }
        assert!(
            area + 12.0 * e * e > full * 0.15,
            "shift {shift}, error {e}: {area} of {full} m² are left of the broom"
        );
    }
}

#[test]
fn a_few_thin_parts_stay_as_they_were() {
    let [plain, rods] = both(&tree(10));
    assert!(sums(&plain) == sums(&rods), "ten branches are no crowd");
}

fn standing(m: &Mesh, error: f32) -> BTreeMap<u32, Vec<[Vec3; 3]>> {
    let mut out: BTreeMap<u32, Vec<[Vec3; 3]>> = BTreeMap::new();
    for c in m.clusters.iter().filter(|c| c.in_cut(error)) {
        for t in 0..c.tris() {
            let v = m.corners(c, t).map(|i| m.vertices[i as usize]);
            out.entry(v[0].uv[0] as u32).or_default().push(v.map(|v| v.pos.into()));
        }
    }
    out
}

#[test]
fn far_branches_are_thin_hang_on_the_tree_and_leave_the_trunk_alone() {
    let m = made(&whole_tree(), Care { thick: true, turned: true, rods: true, sticks: false }, true);
    let (mut twigs, mut alone) = (0, 0);
    let mut levels = errors(&m);
    levels.dedup();
    for e in levels {
        let now = standing(&m, e);
        for p in now.get(&TRUNK).into_iter().flatten().flatten() {
            let most = (0.1 - 0.09 * p.y / 8.0) * 1.505 + 0.002;
            let from = Vec3::new(p.x, 0.0, p.z).length();
            assert!(from < most, "error {e}: the trunk is {from} m wide at {} m, more than {most}", p.y);
        }
        for (k, tris) in now.iter().filter(|(k, _)| **k != TRUNK) {
            let long = |v: &[Vec3; 3]| (0..3).map(|i| v[i].distance(v[(i + 1) % 3])).fold(1e-9, f32::max);
            let wide = |v: &[Vec3; 3]| (v[1] - v[0]).cross(v[2] - v[0]).length() / long(v);
            let most = tris.iter().map(wide).fold(0.0, f32::max);
            assert!(most < 0.045 + e * 0.3, "error {e}: branch {k} is {most} m wide");
            if k % 4 > 0 {
                (twigs, alone) = (twigs + 1, alone + usize::from(!now.contains_key(&(k - k % 4))));
            }
        }
        assert!(now.len() > 1, "error {e}: only {:?} is left", now.keys());
    }
    assert!(twigs > 1000 && alone * 100 <= twigs, "{alone} of {twigs} twigs float in the air");
}

#[test]
fn wind_moves_the_corners_of_a_far_branch_as_much_as_the_places_they_stand_at() {
    let mut raw = RawMesh { materials: vec!["bark".into()], ..Default::default() };
    for b in 0..60 {
        let (root, long) = (Vec3::Y * (1.0 + b as f32 * 0.1), 1.0 + (b % 5) as f32 * 0.4);
        tube(&mut raw, b as f32, root, way(b), [long, 0.8], [0.011, 0.0055]);
    }
    for (i, v) in raw.vertices.iter_mut().enumerate() {
        v.color[3] = (i as u32 % (RINGS * SIDES) / SIDES * 17) as u8;
    }
    raw.indices.clear();
    for (b, r, s) in (0..60).flat_map(|b| (0..3).flat_map(move |r| (0..3).map(move |s| (b, r, s)))) {
        let at = |r: u32, s: u32| b * RINGS * SIDES + r * 5 * SIDES + s % 3 * 2;
        raw.indices.extend([at(r, s), at(r + 1, s), at(r, s + 1), at(r, s + 1), at(r + 1, s), at(r + 1, s + 1)]);
    }
    raw.tri_material = vec![0; raw.indices.len() / 3];
    let m = made(&raw, Care { thick: true, turned: true, rods: true, sticks: false }, true);
    let mut between = 0;
    for c in m.clusters.iter().filter(|c| c.lod_error < 0.4) {
        for v in (0..c.tris()).flat_map(|t| m.corners(c, t)).map(|i| m.vertices[i as usize]) {
            let b = v.uv[0] as u32;
            let t = (Vec3::from(v.pos) - Vec3::Y * (1.0 + b as f32 * 0.1)).dot(way(b)) / (1.0 + (b % 5) as f32 * 0.4);
            let blows = v.color[3] as f32 / 255.0;
            assert!((blows - t).abs() < 0.1, "error {}: branch {b} blows by {blows} at {t} of its length", c.lod_error);
            between += usize::from((t - 0.5).abs() < 0.1);
        }
    }
    assert!(between > 0, "no rod has a corner between the rings of its branch, so this tests nothing");
}
