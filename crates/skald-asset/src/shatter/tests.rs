use super::*;
use crate::{RawMesh, pack_normal};

/// Quader mit geschlossener Oberfläche
fn block(min: Vec3, max: Vec3, m: &mut RawMesh) {
    for k in 0..6 {
        let (a, s) = (k / 2, if k % 2 == 0 { 1.0 } else { -1.0 });
        let n = Vec3::AXES[a] * s;
        let (u, v) = (Vec3::AXES[(a + 1) % 3], Vec3::AXES[(a + 2) % 3] * s);
        let i = m.vertices.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = (min + max) * 0.5 + (max - min) * 0.5 * (n + u * x + v * y);
            m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(n), ..Default::default() });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        m.tri_material.extend([0, 0]);
    }
}
fn stone() -> RawMesh {
    RawMesh { materials: vec!["stone".into()], ..Default::default() }
}
fn desc(t: &str) -> BreakDesc {
    serde_json::from_str(t).unwrap()
}
/// Jede Kante kommt in beiden Richtungen gleich oft vor. Zurück kommt der Anteil offener Kanten. Beide Seiten eines
/// Schnitts rechnen dieselbe Ecke auf einen Mikrometer genau aus, gerastert fiele sie manchmal in zwei Fächer.
fn open(m: &RawMesh) -> f32 {
    let mut spots: Vec<Vec3> = vec![];
    let mut cells: std::collections::HashMap<[i32; 3], Vec<usize>> = Default::default();
    let ids: Vec<usize> = (m.vertices.iter())
        .map(|v| {
            let p = Vec3::from(v.pos);
            let c = (p * 5000.0).round().as_ivec3();
            let around = (0..27).map(|k| (c + glam::IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1)).to_array());
            let near = around.filter_map(|k| cells.get(&k)).flatten().find(|i| spots[**i].distance(p) < 2e-5);
            near.copied().unwrap_or_else(|| {
                spots.push(p);
                cells.entry(c.to_array()).or_default().push(spots.len() - 1);
                spots.len() - 1
            })
        })
        .collect();
    let mut e = std::collections::HashMap::new();
    for t in m.indices.chunks_exact(3) {
        for k in 0..3 {
            let (a, b) = (ids[t[k] as usize], ids[t[(k + 1) % 3] as usize]);
            if a < b { *e.entry((a, b)).or_insert(0) += 1 } else { *e.entry((b, a)).or_insert(0) -= 1 }
        }
    }
    e.values().filter(|n| **n != 0).count() as f32 / e.len() as f32
}

#[test]
fn volume_stays_and_pieces_are_closed() {
    for kind in ["stone", "wood", "clay", "glass"] {
        let mut m = stone();
        block(Vec3::new(-1.0, 0.0, -0.2), Vec3::new(1.0, 1.5, 0.2), &mut m);
        let (meshes, s) = m.shatter(&desc(&format!(r#"{{"kind":"{kind}","pieces":30,"inside":"raw"}}"#))).unwrap();
        let v: f32 = s.pieces.iter().map(|p| p.volume).sum();
        assert!((v - 1.2).abs() < 0.03, "{kind}: volume {v}");
        assert!(s.pieces.len() >= 26 && s.pieces.len() < 60, "{kind}: {} pieces", s.pieces.len());
        let worst = meshes.iter().map(open).fold(0.0, f32::max);
        // Splitter falten sich im verzerrten Raum über sich selbst, da passt nicht jede Kante
        assert!(worst < if kind == "wood" { 0.15 } else { 0.01 }, "{kind}: {worst} of the edges are open");
        assert!(meshes.iter().all(|m| m.materials.contains(&"raw".to_string())), "{kind}: no inner faces");
        // Alles hängt zusammen
        let mut seen = vec![false; s.pieces.len()];
        let mut todo = vec![0u32];
        while let Some(i) = todo.pop() {
            if !std::mem::replace(&mut seen[i as usize], true) {
                let to = |b: &Bond| if b.a == i { Some(b.b) } else { (b.b == i).then_some(b.a) };
                todo.extend(s.bonds.iter().filter_map(to));
            }
        }
        assert!(seen.iter().all(|s| *s), "{kind}: not connected");
    }
}
#[test]
fn loose_parts_stay_whole_and_hold_on_to_each_other() {
    let mut m = stone();
    for y in 0..4 {
        for x in 0..5 {
            let at = Vec3::new(x as f32 * 0.41 + (y % 2) as f32 * 0.2, y as f32 * 0.21, 0.0);
            block(at, at + Vec3::new(0.4, 0.2, 0.3), &mut m);
        }
    }
    let (_, s) = m.shatter(&desc(r#"{"pieces":20,"parts":true}"#)).unwrap();
    assert_eq!(s.pieces.len(), 20);
    assert!(s.pieces.iter().all(|p| (p.volume - 0.024).abs() < 1e-4));
    // Seite an Seite 0,2 × 0,3 m
    let near = |b: &&Bond| s.pieces[b.a as usize].mid.y == s.pieces[b.b as usize].mid.y;
    let beside: Vec<f32> = s.bonds.iter().filter(near).map(|b| b.area).collect();
    assert_eq!(beside.len(), 16);
    assert!(beside.iter().all(|a| (a - 0.06).abs() < 0.02), "{beside:?}");
}
#[test]
fn the_same_seed_breaks_the_same_way() {
    let mut m = stone();
    block(Vec3::ZERO, Vec3::ONE, &mut m);
    let d = desc(r#"{"pieces":12,"seed":5}"#);
    let (a, b) = (m.shatter(&d).unwrap(), m.shatter(&d).unwrap());
    assert_eq!(serde_json::to_string(&a.1).unwrap(), serde_json::to_string(&b.1).unwrap());
    assert!(a.0.iter().zip(&b.0).all(|(a, b)| a.vertices == b.vertices && a.indices == b.indices));
}
