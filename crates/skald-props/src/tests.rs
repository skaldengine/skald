//! Prüfungen für den ganzen Vorrat: Jedes Ding muss in jeder erlaubten Größe und jedem Alter taugen.
use super::*;

const NEW: Want = Want { seed: 1, wear: 0.0, size: None };
fn old(seed: u32) -> Want {
    Want { seed, wear: 1.0, size: None }
}
fn sum(t: &Thing) -> f32 {
    t.parts.iter().flat_map(|p| &p.mesh.vertices).map(|v| v.pos[0] + v.pos[1] * 3.0 + v.pos[2] * 7.0).sum()
}
fn sane(p: &Prop, w: &Want, note: &str) {
    let t = p.make(w).unwrap();
    let want = w.size.unwrap_or(Vec3::from(p.size));
    for q in &t.parts {
        let m = &q.mesh;
        assert!(!m.indices.is_empty() && m.tri_material.len() * 3 == m.indices.len(), "{} {note}: empty", p.name);
        assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()), "{} {note}: wrong index", p.name);
        assert!(m.vertices.iter().all(|v| Vec3::from(v.pos).is_finite()), "{} {note}: not a number", p.name);
    }
    for m in t.materials() {
        assert!(mats::find(m).is_some(), "{}: material '{m}' is not in mats.rs", p.name);
    }
    // Äste, Handläufe und offene Läden dürfen überstehen, Dünnes bleibt so dick, wie es ist
    let (lo, hi) = t.bounds();
    for (k, side) in ["wide", "high", "deep"].into_iter().enumerate() {
        let is = if k == 1 { hi.y } else { hi[k] - lo[k] };
        let (least, most) =
            (want[k] * 0.3, want[k] * if k == 1 { 1.35 } else { 2.0 } + if k == 1 { 1.0 } else { 0.25 });
        assert!((least..=most).contains(&is), "{} {note}: {is:.2} m {side} instead of {:.2}", p.name, want[k]);
    }
    assert!(lo.y < 0.03, "{} {note}: floats {:.2} m above the ground", p.name, lo.y);
    for q in &t.parts {
        for s in &q.solid {
            let (at, half) = match *s {
                Solid::Box(at, h, turn) => {
                    let (s, c) = turn.to_radians().sin_cos();
                    let (s, c) = (s.abs(), c.abs());
                    (at, Vec3::new(h.x * c + h.z * s, h.y, h.x * s + h.z * c))
                }
                Solid::Round(at, r, h) => (at, Vec3::new(r, h, r)),
                Solid::Mesh => continue,
            };
            let (a, b) = (at + q.at - half, at + q.at + half);
            assert!(half.min_element() > 0.0, "{} {note}: a flat solid {s:?}", p.name);
            let inside = a.cmpge(lo - 0.12).all() && b.cmple(hi + 0.12).all();
            assert!(inside, "{} {note}: {s:?} stands out of {lo} … {hi}", p.name);
        }
    }
}
#[test]
fn every_prop_is_sane() {
    for p in ALL {
        sane(p, &NEW, "new");
        sane(p, &old(3), "old");
        for by in [p.least, 2.0] {
            let size = Some(Vec3::from(p.size) * by);
            sane(p, &Want { size, ..Default::default() }, &format!("times {by}"));
        }
    }
}
/// Was die Engine daraus macht, ist ein Netz mit Stufen für die Ferne
#[test]
fn every_prop_cooks() {
    for p in ALL {
        for q in p.make(&Want::default()).unwrap().parts {
            assert!(!q.mesh.cook(&[], &[]).unwrap().clusters.is_empty(), "{}", p.name);
        }
    }
}
/// Dicht genug für die Nähe, nicht so dicht, dass eine Kiste kostet wie ein Haus
#[test]
fn no_prop_is_wasteful() {
    for p in ALL {
        let n = p.make(&Want::default()).unwrap().triangles();
        assert!((300..=400_000).contains(&n), "{} has {n} triangles", p.name);
    }
}
#[test]
fn same_wish_same_thing() {
    for p in ALL {
        let make = |seed| sum(&p.make(&old(seed)).unwrap());
        assert_eq!(make(4), make(4), "{}", p.name);
        assert_ne!(make(4), make(5), "{}: the seed changes nothing", p.name);
    }
}
#[test]
fn names_are_unique() {
    for (i, p) in ALL.iter().enumerate() {
        assert!(ALL[..i].iter().all(|q| q.name != p.name), "{} exists twice", p.name);
    }
}
#[test]
fn senseless_sizes_are_refused() {
    let door = find("door").unwrap();
    let e = door.make(&Want { size: Some(Vec3::new(1.0, 20.0, 0.2)), ..Default::default() });
    assert!(e.err().unwrap().to_string().contains("m high, not 20"));
    assert!(door.make(&Want { wear: 2.0, ..Default::default() }).is_err());
}
/// Wer in der Anleitung sucht, muss alles finden
#[test]
fn every_prop_is_documented() {
    let page = include_str!("../../../docs/en/models.md");
    let missing: Vec<_> = ALL.iter().map(|p| p.name).filter(|n| !page.contains(&format!("`{n}`"))).collect();
    assert!(missing.is_empty(), "docs/en/models.md does not name {missing:?}");
}
