use super::*;
use crate::{Vertex, pack_normal};

/// Tuch in der xy-Ebene, `n` × `n` Felder, Vorder- und Rückseite 4 mm auseinander
fn sheet(n: u32, size: f32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["cloth".into()], ..Default::default() };
    for side in 0..2 {
        let first = m.vertices.len() as u32;
        for y in 0..=n {
            for x in 0..=n {
                let p = Vec3::new(x as f32, y as f32, 0.0) * size / n as f32 + Vec3::Z * side as f32 * 0.004;
                m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(Vec3::Z), ..Default::default() });
            }
        }
        for y in 0..n {
            for x in 0..n {
                let i = first + y * (n + 1) + x;
                m.indices.extend([i, i + 1, i + n + 2, i, i + n + 2, i + n + 1]);
                m.tri_material.extend([0, 0]);
            }
        }
    }
    m
}
#[test]
fn a_cloth_in_centimetres_is_refused_before_it_fills_the_memory() {
    let raw = sheet(2, 150.0);
    let fits = |spacing: f32| knots::knots(&raw, |_| true, spacing).is_some();
    assert!(!fits(0.06) && fits(20.0));
}
#[test]
fn a_double_sheet_becomes_one_even_layer() {
    let mut raw = sheet(8, 1.0);
    raw.soften(&FabricDesc::default());
    let f = std::env::temp_dir().join(format!("skald-weave-{}.weave", std::process::id()));
    let m = raw.clone().cook(&[], &[]).unwrap().save(&f).unwrap();
    let w = Weave::new(&raw, &m, &FabricDesc { spacing: 0.1, ..Default::default() }).unwrap();
    assert!((90..260).contains(&w.knots.len()), "{} points", w.knots.len());
    let area: f32 =
        w.tris.iter().map(|t| t.map(|k| w.at(k as usize))).map(|[a, b, c]| (b - a).cross(c - a).length() * 0.5).sum();
    assert!((area - 1.0).abs() < 0.2, "area {area}");
    assert_eq!(w.threads.len(), m.figure.vertices.len());
    assert!(w.threads.windows(2).all(|t| t[0].vertex < t[1].vertex));
    for t in &w.threads {
        let p: Vec3 = (0..3).map(|k| w.at(t.knots[k] as usize) * t.weights[k] as f32 / 255.0).sum();
        assert!(p.distance(m.figure.vertices[t.vertex as usize].pos.into()) < 0.09);
    }
    w.save(&f).unwrap();
    let b = Weave::load(&f).unwrap();
    std::fs::remove_file(f).unwrap();
    assert!(b.knots == w.knots && b.tris == w.tris && b.threads == w.threads && b.desc == w.desc);
}
