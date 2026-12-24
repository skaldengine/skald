//! Dünnes und Kleines verdeckt auf jeder Stufe etwa gleich viel, siehe `keep`.
use super::{cut, errors};
use crate::mesh::{Mesh, RawMesh, Vertex, pack_normal, shadow::Shadow};
use glam::Vec3;

fn area(t: &[[[f32; 3]; 3]]) -> f32 {
    t.iter().map(|t| t.map(Vec3::from)).map(|v| (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5).sum()
}

/// Latten nebeneinander, jede Seite mit eigenen Ecken, so wie sie aus einem Modellierprogramm kommen
fn fence(boards: usize) -> Mesh {
    let mut m = RawMesh { materials: vec!["wood".into()], ..Default::default() };
    let half = Vec3::new(0.05, 0.75, 0.01);
    for b in 0..boards {
        let mid = Vec3::new(b as f32 * 0.15, 0.75, 0.0);
        for k in 0..3 {
            let (n, u, v) = (Vec3::AXES[k], Vec3::AXES[(k + 1) % 3], Vec3::AXES[(k + 2) % 3]);
            for s in [-1.0, 1.0] {
                let first = m.vertices.len() as u32;
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let pos = (mid + (n * s + u * a * s + v * b) * half).into();
                    m.vertices.push(Vertex { pos, normal: pack_normal(n * s), color: [200; 4], ..Default::default() });
                }
                m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
                m.tri_material.extend([0; 2]);
            }
        }
    }
    m.cook(&[], &[]).unwrap()
}

#[test]
fn a_fence_gets_fewer_boards_but_stays_as_dense() {
    let m = fence(60);
    let full = area(&cut(&m, 0.0));
    let errs = errors(&m);
    for e in &errs {
        let now = cut(&m, *e);
        let share = area(&now) / full;
        assert!(now.len() < 24 || (0.7..1.5).contains(&share), "at error {e}: {share} of the area");
    }
    let last = cut(&m, *errs.last().unwrap()).len();
    assert!(last < 60 * 12 / 3, "the coarsest level still has {last} triangles");
}

/// Ein langes, gebogenes Rohr aus einem Stück
#[test]
fn a_rail_stays_as_thick() {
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
    for r in 0..rings {
        for s in 0..sides {
            let (a, b) = (r * sides + s, r * sides + (s + 1) % sides);
            m.indices.extend([a, a + sides, b, b, a + sides, b + sides]);
            m.tri_material.extend([0; 2]);
        }
    }
    let m = m.cook(&[], &[]).unwrap();
    let points = |t: &[[[f32; 3]; 3]]| t.iter().map(|t| t.map(Vec3::from)).collect::<Vec<_>>();
    let all = points(&cut(&m, 0.0));
    let s = Shadow::around(all.iter().flatten().copied());
    let full = s.size(all.iter().copied());
    for e in errors(&m) {
        let now = points(&cut(&m, e));
        let share = s.size(now.iter().copied()) / full;
        assert!(now.len() < 60 || share > 0.8, "at error {e}: {} triangles hide {share} of it", now.len());
    }
}

/// Kein Test, sondern eine Tabelle: Anteil der verdeckten Fläche und Dreiecke bei wachsendem Fehler. Überall nahe 1 ist
/// gut. `cargo test --release -p skald-asset outline -- --ignored --nocapture`
#[test]
#[ignore]
fn outline() {
    let names = ["szenen_zaun0", "szenen_zaun1", "hochrechnen_fence", "ki_dach", "klettern_tree_stump_01"];
    for n in names {
        let raw = format!("../../games/labor/models/{n}.skraw");
        let Ok(m) = RawMesh::load(std::path::Path::new(&raw)).and_then(|r| r.cook(&[], &[])) else {
            println!("{n} is missing");
            continue;
        };
        let s = Shadow { mid: m.info.center, reach: m.info.radius };
        let size = |e: f32| {
            let t = cut(&m, e);
            (s.size(t.iter().map(|t| t.map(Vec3::from))), t.len())
        };
        let full = size(0.0).0;
        print!("{n:24}");
        for e in [0.003, 0.01, 0.03, 0.1, 0.3, 1.0, 3.0] {
            let (now, tris) = size(e);
            print!(" {e}: {:.2}/{tris}", now / full);
        }
        println!();
    }
}
