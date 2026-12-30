use super::{cut, errors};
use crate::mesh::{
    Mesh, RawMesh, Vertex,
    hierarchy::{Care, Surface, hierarchy},
    holes::open_edges,
    pack_normal,
};
use glam::Vec3;
use meshopt::VertexDataAdapter;
use std::collections::{HashMap, HashSet};

const ROWS: u32 = 12;
type Tris = Vec<[Vec3; 3]>;

pub(super) struct Blade {
    axes: [Vec3; 3],
    sheet: bool,
    bent: bool,
}

pub(super) fn grass() -> (RawMesh, Vec<Blade>) {
    let mut m = RawMesh { materials: vec!["grass".into()], ..Default::default() };
    let mut blades = vec![];
    for b in 0..200u32 {
        let (turn, lean) = (b as f32 * 2.4, 0.1 + (b % 7) as f32 * 0.08);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let up = (Vec3::Y + out * lean).normalize();
        let side = up.cross(out).normalize();
        let axes = [up, side, side.cross(up)];
        let (sheet, bent) = (b % 5 > 2, b % 2 == 1);
        let root = Vec3::new((b / 5 % 8) as f32 * 0.4, 0.0, (b / 40) as f32 * 0.4) + out * 0.03;
        let first = m.vertices.len() as u32;
        let ring: &[(f32, f32)] =
            if sheet { &[(-1.0, 0.0), (1.0, 0.0)] } else { &[(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)] };
        let mut put = |p: Vec3| {
            let normal = pack_normal(axes[2]);
            m.vertices.push(Vertex {
                pos: p.into(),
                normal,
                uv: [b as f32, 0.0],
                color: [255; 4],
                ..Default::default()
            })
        };
        for r in 0..ROWS {
            let t = r as f32 / ROWS as f32;
            let mid = root + up * t * 0.5 + axes[2] * if bent { t * t * 0.1 } else { 0.0 };
            for (x, y) in ring {
                put(mid + (side * *x * 0.006 + axes[2] * *y * 0.003) * (1.0 - t * 0.8));
            }
        }
        put(root + up * 0.5 + axes[2] * if bent { 0.1 } else { 0.0 });
        let n = ring.len() as u32;
        let mut tri = |t: [u32; 3]| {
            m.indices.extend(t.map(|i| first + i));
            m.tri_material.push(0);
        };
        for k in 0..if sheet { 1 } else { n } {
            let next = (k + 1) % n;
            for r in 0..ROWS - 1 {
                let (a, b) = (r * n + k, r * n + next);
                tri([a, a + n, b]);
                tri([b, a + n, b + n]);
            }
            tri([(ROWS - 1) * n + k, ROWS * n, (ROWS - 1) * n + next]);
        }
        if !sheet {
            tri([0, 1, 2]);
        }
        blades.push(Blade { axes, sheet, bent });
    }
    (m, blades)
}

fn both(raw: &RawMesh) -> [Mesh; 2] {
    [false, true].map(|thick| levels(raw, thick, true))
}

pub(super) fn levels(raw: &RawMesh, thick: bool, holes: bool) -> Mesh {
    made(raw, Care { thick, turned: true, rods: false, sticks: false }, holes)
}

pub(super) fn made(raw: &RawMesh, care: Care, holes: bool) -> Mesh {
    let vd = VertexDataAdapter::new(bytemuck::cast_slice(&raw.vertices), size_of::<Vertex>(), 0).unwrap();
    let pos_id = meshopt::generate_position_remap(&vd);
    let (fixed, attrs, weight) = (raw.material_borders(&pos_id), raw.attributes(), raw.weights());
    let open = if holes { open_edges(&raw.indices, &pos_id) } else { vec![] };
    let s = Surface {
        verts: &raw.vertices,
        vd: &vd,
        attrs: &attrs,
        weight: &weight,
        pos_id: &pos_id,
        fixed: &fixed,
        open: &open,
    };
    let mut out = Mesh { vertices: raw.vertices.clone(), ..Default::default() };
    hierarchy(&raw.indices, 0, &s, care, &mut out);
    out
}

pub(super) fn sums(m: &Mesh) -> Vec<(u32, f32, f32)> {
    m.clusters.iter().map(|c| (c.counts, c.lod_error, c.parent_error)).collect()
}

fn same_levels([plain, thick]: &[Mesh; 2]) {
    assert!(sums(plain) == sums(thick), "keeping things thick must not change triangles or errors");
}

fn area(t: &[[Vec3; 3]]) -> f32 {
    t.iter().map(|v| (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5).sum()
}

fn standing(m: &Mesh, error: f32) -> HashMap<usize, Tris> {
    let mut out: HashMap<usize, Tris> = HashMap::new();
    for c in m.clusters.iter().filter(|c| c.in_cut(error)) {
        for t in 0..c.tris() {
            let v = m.corners(c, t).map(|i| m.vertices[i as usize]);
            out.entry(v[0].uv[0] as usize).or_default().push(v.map(|v| v.pos.into()));
        }
    }
    out
}

#[test]
fn blades_never_outgrow_the_original() {
    let (raw, blades) = grass();
    let made = both(&raw);
    same_levels(&made);
    let m = &made[1];
    let at_first = standing(m, 0.0);
    assert_eq!(at_first.len(), blades.len());
    let bits = |p: Vec3| p.to_array().map(f32::to_bits);
    let given: HashSet<_> = raw.vertices.iter().map(|v| v.pos.map(f32::to_bits)).collect();
    let mut levels = errors(m);
    levels.dedup();
    assert!(levels.len() > 3, "only {} levels", levels.len());
    for e in levels {
        let mut whole = (0.0, 0.0);
        for (b, now) in standing(m, e) {
            let (blade, was) = (&blades[b], &at_first[&b]);
            let points = |t: &Tris| t.iter().flatten().copied().collect::<Vec<Vec3>>();
            let wide = |t: &Tris, axis: Vec3| {
                let on = points(t).into_iter().map(|p| p.dot(axis));
                let (lo, hi) = on.fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(x), h.max(x)));
                hi - lo
            };
            let grown = |k: usize| wide(&now, blade.axes[k]) / wide(was, blade.axes[k]).max(1e-6);
            assert!(grown(0) < 1.01, "error {e}, blade {b}: {} times as long", grown(0));
            assert!(grown(1) < 1.505, "error {e}, blade {b}: {} times as wide", grown(1));
            assert!(blade.bent || blade.sheet || grown(2) < 1.505, "error {e}, blade {b}: {} times as thick", grown(2));
            whole = (whole.0 + area(&now), whole.1 + area(was));
            let (lo, hi) = points(was).into_iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
            let mid = (lo + hi) * 0.5;
            let reach = |t: &Tris| points(t).into_iter().map(|p| p.distance(mid)).fold(0.0, f32::max);
            assert!(reach(&now) < reach(was) * 1.0001 + 1e-6, "error {e}, blade {b} leaves its hull");
            assert!(!blade.sheet || points(&now).into_iter().all(|p| given.contains(&bits(p))), "a sheet moved");
        }
        assert!(whole.0 < whole.1 * 1.03, "error {e}: {} times the area of the original", whole.0 / whole.1);
    }
}

pub(super) fn rail() -> RawMesh {
    let mut m = RawMesh { materials: vec!["iron".into()], ..Default::default() };
    let (rings, sides) = (240u32, 12u32);
    for r in 0..=rings {
        let t = r as f32 / rings as f32 * 6.0;
        let mid = Vec3::new(t, (t * 1.3).sin() * 0.4, (t * 0.9).cos() * 0.3);
        for s in 0..sides {
            let (y, z) = (s as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            let n = Vec3::new(0.0, y, z);
            let pos = (mid + n * 0.03).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), color: [200; 4], ..Default::default() });
        }
    }
    let last = rings * sides;
    for s in 0..sides {
        let next = (s + 1) % sides;
        for r in 0..rings {
            let (a, b) = (r * sides + s, r * sides + next);
            m.indices.extend([a, a + sides, b, b, a + sides, b + sides]);
        }
        if s > 0 && next > 0 {
            m.indices.extend([0, s, next, last, last + next, last + s]);
        }
    }
    m.tri_material = vec![0; m.indices.len() / 3];
    m
}

fn tube() -> RawMesh {
    let mut m = rail();
    let last = m.vertices.len() as u32 - 12;
    let lid = |t: &[u32]| t.iter().all(|i| *i < 12) || t.iter().all(|i| *i >= last);
    m.indices = m.indices.chunks_exact(3).filter(|t| !lid(t)).flatten().copied().collect();
    m.tri_material = vec![0; m.indices.len() / 3];
    m
}

#[test]
fn a_rail_stays_as_thick() {
    stays_as_thick(rail());
}
#[test]
fn a_rail_without_lids_stays_as_thick() {
    let raw = tube();
    assert_eq!(rail().tri_material.len() - raw.tri_material.len(), 20, "the lids are gone");
    stays_as_thick(raw);
}

fn stays_as_thick(raw: RawMesh) {
    let made = both(&raw);
    same_levels(&made);
    let volume = |t: &[[Vec3; 3]]| t.iter().map(|v| v[0].dot(v[1].cross(v[2])) / 6.0).sum::<f32>();
    let level = |m: &Mesh, e: f32| cut(m, e).into_iter().map(|t| t.map(Vec3::from)).collect::<Tris>();
    let full = level(&made[0], 0.0);
    assert!(volume(&full) > 0.0, "the rail is inside out");
    let mut best = 0.0f32;
    for e in errors(&made[0]) {
        let [plain, thick] = [0, 1].map(|k| area(&level(&made[k], e)) / area(&full));
        assert!(thick > plain - 0.01 && thick < plain.max(1.0) + 0.01, "error {e}: {plain} became {thick}");
        best = best.max(thick - plain);
    }
    assert!(best > 0.03, "no level got back more than {best} of its surface");
    let (lo, hi) =
        raw.vertices.iter().map(|v| Vec3::from(v.pos)).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let inside = |p: Vec3| p.cmpge(lo).all() && p.cmple(hi).all();
    assert!(made[1].vertices.iter().all(|v| inside(v.pos.into())), "the mesh got larger");
}
