use super::*;
use glam::Vec2;
use std::f32::consts::PI;

const CARDS: usize = 640;
const CROWN: f32 = 3.0;
const ERRORS: [f32; 7] = [1e-3, 0.05, 0.1, 0.2, 0.4, 0.8, 1.6];
const CELL: f32 = 0.25;
const EDGE: f32 = 0.02;
const BENDS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Flat,
    Doubled,
    Trimmed,
    Folded,
    Mirrored,
    Bent,
    Blade,
}
use Shape::*;

impl Shape {
    fn rows(self) -> Vec<(Vec2, f32)> {
        let row = |x: f32, z: f32, u: f32| (Vec2::new(x, z), u);
        match self {
            Folded => vec![row(-0.7, 0.0, 0.0), row(0.0, 0.7, 0.5), row(0.7, 0.0, 1.0)],
            Mirrored => vec![row(-0.7, 0.0, 0.0), row(0.0, 0.7, 1.0), row(0.7, 0.0, 0.0)],
            Bent => (0..=6)
                .map(|k| {
                    let turn = (k as f32 / 6.0 - 0.5) * PI * 0.6;
                    row(turn.sin(), turn.cos(), k as f32 / 6.0)
                })
                .collect(),
            _ => vec![row(-1.0, 0.0, 0.0), row(1.0, 0.0, 1.0)],
        }
    }
    fn outline(self) -> Vec<Vec2> {
        let c =
            [[-0.6, -1.0], [0.6, -1.0], [1.0, -0.5], [1.0, 0.5], [0.6, 1.0], [-0.6, 1.0], [-1.0, 0.5], [-1.0, -0.5]];
        if self == Trimmed { c.map(Vec2::from).to_vec() } else { vec![] }
    }
}

struct Crown {
    raw: RawMesh,
    area: f32,
    least: f32,
}

fn crown(shape: Shape) -> Crown {
    let mut m = RawMesh { materials: vec!["leaf".into()], ..Default::default() };
    let (mut whole, mut least) = (0.0, f32::MAX);
    for k in 0..CARDS {
        let part = |step: f32| (k as f32 * step).fract();
        let (turn, up) = (Vec2::from_angle(k as f32 * 2.399_963), part(0.754_878) * 2.0 - 1.0);
        let out = turn * (1.0 - up * up).sqrt();
        let mid = Vec3::new(out.x, up, out.y) * CROWN * (0.6 + 0.4 * part(0.569_84));
        let lean = Vec3::new(part(0.618_034) - 0.5, part(0.414_214) - 0.5, part(0.732_051) - 0.5).normalize();
        let long = lean * (0.12 + 0.1 * part(0.381_966));
        let side = lean.any_orthonormal_vector() * (0.08 + 0.04 * part(0.236_068));
        let high = long.cross(side).normalize() * side.length();
        let cell = Vec2::new((k % 4) as f32, (k / 4 % 4) as f32) * CELL;
        let first = m.vertices.len() as u32;
        let mut add = |p: Vec3, uv: Vec2| {
            let uv = (cell + EDGE + uv * (CELL - 2.0 * EDGE)).into();
            m.vertices.push(Vertex {
                pos: p.into(),
                normal: pack_normal(Vec3::Y),
                uv,
                color: [255; 4],
                ..Default::default()
            });
        };
        let mut tris: Vec<[u32; 3]> = vec![];
        if shape == Blade {
            for i in 0..=BENDS {
                let t = i as f32 / BENDS as f32 * 2.0 - 1.0;
                let bend = (1.0 - t * t) * 0.35;
                for v in [-0.06, 0.06] {
                    add(mid + long * t + side * (bend + v) + high * bend, Vec2::new((t + 1.0) * 0.5, 0.3 + bend + v));
                }
            }
            tris.extend((0..BENDS).flat_map(|i| [[i * 2, i * 2 + 1, i * 2 + 2], [i * 2 + 1, i * 2 + 3, i * 2 + 2]]));
        } else if shape == Trimmed {
            let line = shape.outline();
            line.iter().for_each(|c| add(mid + long * c.x + side * c.y, (*c + 1.0) * 0.5));
            tris.extend((1..line.len() as u32 - 1).map(|i| [0, i, i + 1]));
        } else {
            let rows = shape.rows();
            for (at, u) in &rows {
                for v in [-1.0, 1.0] {
                    add(mid + side * at.x + high * at.y + long * v, Vec2::new(*u, (v + 1.0) * 0.5));
                }
            }
            tris.extend((0..rows.len() as u32 - 1).flat_map(|i| {
                let i = i * 2;
                [[i, i + 1, i + 2], [i + 1, i + 3, i + 2]]
            }));
        }
        let at = |t: &[u32; 3]| t.map(|i| m.vertices[(first + i) as usize]);
        let mine: f32 = tris.iter().map(|t| size(at(t).map(|v| v.pos))).sum();
        let prints: Vec<f32> = tris.iter().map(|t| shown(at(t).map(|v| v.uv))).collect();
        let part = prints.iter().sum::<f32>() * if shape == Mirrored { 0.15 } else { 0.3 };
        (whole, least) = (whole + mine, prints.iter().fold(least.min(part), |l, p| l.min(p * 0.99)));
        if shape == Doubled {
            tris.extend(tris.clone().iter().map(|t| [t[0], t[2], t[1]]));
        }
        m.tri_material.extend(vec![0; tris.len()]);
        m.indices.extend(tris.as_flattened().iter().map(|i| first + i));
    }
    Crown { raw: m, area: whole, least }
}
fn size(t: [[f32; 3]; 3]) -> f32 {
    let [a, b, c] = t.map(Vec3::from);
    (b - a).cross(c - a).length() * 0.5
}
fn shown(t: [[f32; 2]; 3]) -> f32 {
    let [a, b, c] = t.map(Vec2::from);
    (b - a).perp_dot(c - a).abs() * 0.5
}
fn level(m: &Mesh, error: f32) -> Vec<[Vertex; 3]> {
    let of = |c: &Cluster| (0..c.tris()).map(|t| m.corners(c, t).map(|i| m.vertices[i as usize])).collect::<Vec<_>>();
    m.clusters.iter().filter(|c| c.in_cut(error)).flat_map(of).collect()
}

#[derive(Default, Debug)]
struct Seen {
    area: f32,
    beyond: f32,
    strange: usize,
    plain: usize,
    tris: usize,
}
fn look(m: &Mesh, crown: &Crown, error: f32) -> Seen {
    let far = |v: &Vertex| Vec3::from(v.pos).length();
    let edge = crown.raw.vertices.iter().map(far).fold(0.0, f32::max);
    let tris = level(m, error);
    let mut s = Seen { tris: tris.len(), ..Default::default() };
    for t in &tris {
        s.area += size(t.map(|v| v.pos)) / crown.area;
        s.beyond = t.iter().map(|v| far(v) - edge).fold(s.beyond, f32::max);
        let uv = t.map(|v| Vec2::from(v.uv));
        let cell = ((uv[0] + uv[1] + uv[2]) / 3.0 / CELL).floor() * CELL;
        let inside =
            |u: &Vec2| (*u - cell).min_element() > EDGE - 1e-3 && (*u - cell).max_element() < CELL - EDGE + 1e-3;
        s.strange += !uv.iter().all(inside) as usize;
        s.plain += (shown(t.map(|v| v.uv)) < crown.least) as usize;
    }
    s
}

#[test]
fn a_merged_card_keeps_its_area_its_picture_and_its_place() {
    let mut wrong = vec![];
    for shape in [Flat, Doubled, Trimmed, Folded, Mirrored, Bent, Blade] {
        let crown = crown(shape);
        let m = crown.raw.clone().cook(&["leaf".into()], &[]).unwrap();
        let mut last = usize::MAX;
        for error in ERRORS {
            let s = look(&m, &crown, error);
            let doubled = shape == Doubled && s.area > 1.9 && s.tris == CARDS * 4;
            let whole = (0.9..1.1).contains(&s.area) || doubled;
            let good = whole && s.beyond <= error && s.strange == 0 && s.plain == 0 && s.tris <= last;
            last = s.tris;
            wrong.push((good, format!("{shape:?} at {error} m: {s:?}")));
        }
        assert!(last < CARDS / 20, "{shape:?}: {last} triangles are left of {CARDS} cards");
    }
    let all: Vec<String> =
        wrong.iter().map(|(good, s)| format!("{} {s}", if *good { "good " } else { "WRONG" })).collect();
    assert!(wrong.iter().all(|w| w.0), "\n{}", all.join("\n"));
}

#[test]
fn a_bent_blade_stays_long_and_keeps_its_bend_nearby() {
    let crown = crown(Blade);
    let m = crown.raw.clone().cook(&["leaf".into()], &[]).unwrap();
    assert_eq!(level(&m, 0.02).len(), CARDS * BENDS as usize * 2, "a blade that bends by 3 cm is still bent at 2 cm");
    let tris = level(&m, 0.05);
    assert_eq!(tris.len(), CARDS * 2);
    let edge =
        |t: &[Vertex; 3]| (0..3).map(|k| Vec3::from(t[k].pos).distance(t[(k + 1) % 3].pos.into())).fold(0.0, f32::max);
    let long = |p: &[Vertex]| Vec3::from(p[0].pos).distance(p[BENDS as usize * 2].pos.into());
    let mean = tris.iter().map(edge).sum::<f32>() / tris.len() as f32;
    let was = crown.raw.vertices.chunks_exact(BENDS as usize * 2 + 2).map(long).sum::<f32>() / CARDS as f32;
    assert!((0.85..1.15).contains(&(mean / was)), "{mean} m long, the blades of the model {was} m");
}

#[test]
fn a_flat_card_is_the_same_before_anything_is_merged() {
    let crown = crown(Flat);
    let m = crown.raw.clone().cook(&["leaf".into()], &[]).unwrap();
    let key = |v: &Vertex| (Vec3::from(v.pos) * 1e3).round().as_ivec3().to_array();
    let old: HashMap<[i32; 3], [f32; 2]> = crown.raw.vertices.iter().map(|v| (key(v), v.uv)).collect();
    let tris = level(&m, 1e-3);
    assert_eq!(tris.len(), CARDS * 2);
    for v in tris.as_flattened() {
        let uv = (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| [x, y, z])));
        let near = uv
            .filter_map(|d| old.get(&std::array::from_fn(|k| key(v)[k] + d[k])))
            .any(|uv| Vec2::from(*uv).distance(v.uv.into()) < 1e-3);
        assert!(near, "{:?} with {:?} is no corner of the model", v.pos, v.uv);
    }
}
