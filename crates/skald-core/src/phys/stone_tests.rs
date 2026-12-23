//! Ein Stein antwortet wie ein eigens vergrößertes Netz.
use super::{
    super::{Phys, ask::Ask},
    Stone, V,
};
use crate::scene::ColliderDesc;
use glam::{Quat, Vec3};
use rapier3d::{
    parry::query::{
        ContactManifold, DefaultQueryDispatcher, PersistentQueryDispatcher, PointQuery, QueryDispatcher, Ray, RayCast,
        ShapeCastOptions,
    },
    prelude::*,
};
use std::sync::Arc;

/// Buckliger Boden, 12 × 12 Felder
fn hills() -> Arc<TriMesh> {
    let n = 13u32;
    let y = |x: u32, z: u32| ((x * 7 + z * 3) % 5) as f32 * 0.12 + ((x * z) % 3) as f32 * 0.07;
    let p = (0..n * n).map(|k| V::new((k % n) as f32 - 6.0, y(k % n, k / n), (k / n) as f32 - 6.0)).collect();
    let cell = |k: u32| [[k, k + n, k + 1], [k + 1, k + n, k + n + 1]];
    let t = (0..n * n).filter(|k| k % n < n - 1 && k / n < n - 1).flat_map(cell).collect();
    Arc::new(TriMesh::with_flags(p, t, TriMeshFlags::FIX_INTERNAL_EDGES).unwrap())
}
fn both(size: f32) -> (SharedShape, TriMesh) {
    let m = hills();
    (Stone::shape(&m, Vec3::splat(size)), (*m).clone().scaled(V::splat(size)))
}
fn near(a: V, b: V, what: &str) {
    assert!((a - b).length() < 2e-3, "{what}: {a:?} instead of {b:?}");
}
const SIZES: [f32; 3] = [0.4, 1.0, 3.7];

#[test]
fn rays_and_points() {
    for size in SIZES {
        let (s, m) = both(size);
        for k in 0..60 {
            let (x, z) = (((k * 5) % 11) as f32 - 5.2, ((k * 3) % 11) as f32 - 5.3);
            let from = V::new(x, 3.0, z) * size;
            let r = Ray::new(from, V::new(0.1 * (k % 4) as f32, -1.0, 0.07 * (k % 5) as f32));
            let far = 20.0 * size;
            let (a, b) =
                (s.cast_local_ray_and_get_normal(&r, far, true), m.cast_local_ray_and_get_normal(&r, far, true));
            assert_eq!(a.is_some(), b.is_some());
            if let (Some(a), Some(b)) = (a, b) {
                assert!((a.time_of_impact - b.time_of_impact).abs() < 2e-3 * size);
                near(a.normal, b.normal, "normal");
            }
            let p = V::new(x, 0.9, z) * size;
            let (a, b) = (s.project_local_point(p, true), m.project_local_point(p, true));
            assert!(((a.point - p).length() - (b.point - p).length()).abs() < 2e-3 * size);
        }
        let (a, b) = (s.compute_local_aabb(), m.local_aabb());
        near(a.mins, b.mins, "box");
        near(a.maxs, b.maxs, "box");
    }
}
#[test]
fn shapes_against_it() {
    let others = [SharedShape::capsule_y(0.5, 0.3), SharedShape::ball(0.4), SharedShape::cuboid(0.4, 0.2, 0.3)];
    for size in SIZES {
        let (s, m) = both(size);
        for (n, o) in others.iter().enumerate() {
            for k in 0..30 {
                let (x, z) = (((k * 5) % 9) as f32 - 4.2, ((k * 3) % 9) as f32 - 4.3);
                let at = Pose::translation(x * size, 0.35 * size + 0.04 * k as f32, z * size);
                let what = format!("shape {n}, size {size}, place {k}");
                let (a, b) = (
                    Ask.contact(&at, &*s, &**o, 0.2).unwrap(),
                    DefaultQueryDispatcher.contact(&at, &m, &**o, 0.2).unwrap(),
                );
                assert_eq!(a.is_some(), b.is_some(), "{what}");
                if let (Some(a), Some(b)) = (a, b) {
                    assert!((a.dist - b.dist).abs() < 3e-3, "{what}: {} instead of {}", a.dist, b.dist);
                }
                let (a, b) = (
                    Ask.intersection_test(&at, &*s, &**o).unwrap(),
                    DefaultQueryDispatcher.intersection_test(&at, &m, &**o).unwrap(),
                );
                // Welches der berührten Dreiecke genannt wird, ist nicht festgelegt
                assert_eq!(a.intersecting, b.intersecting, "{what}");
                let high = Pose::translation(x * size, 3.0 * size + 2.0, z * size);
                let opts = ShapeCastOptions::with_max_time_of_impact(20.0);
                let way = V::new(0.2, -1.0, 0.1);
                let (a, b) = (
                    Ask.cast_shapes(&high, way, &*s, &**o, opts).unwrap(),
                    DefaultQueryDispatcher.cast_shapes(&high, way, &m, &**o, opts).unwrap(),
                );
                assert_eq!(a.is_some(), b.is_some(), "{what}");
                if let (Some(a), Some(b)) = (a, b) {
                    assert!((a.time_of_impact - b.time_of_impact).abs() < 5e-3 * size.max(1.0), "{what}");
                }
            }
        }
    }
}
/// Die tiefste Stelle, an der sich beide berühren, egal wer zuerst genannt wird
#[test]
fn bodies_lean_on_it() {
    let deepest =
        |all: &[ContactManifold<(), ()>]| all.iter().flat_map(|m| &m.points).map(|p| p.dist).fold(f32::MAX, f32::min);
    let o = SharedShape::cuboid(0.4, 0.2, 0.3);
    for size in SIZES {
        let (s, m) = both(size);
        for k in 0..20 {
            let at = Pose::translation(((k * 5) % 9) as f32 * 0.8 * size - 3.0 * size, 0.4 * size + 0.1, 0.3 * size);
            let (mut a, mut b, mut c) = (vec![], vec![], vec![]);
            let (mut kept, mut back) = (None, None);
            // Zweimal: Beim zweiten Mal kennt er die Flächen schon
            for _ in 0..2 {
                Ask.contact_manifolds(&at, &*s, &*o, 0.1, &mut a, &mut kept).unwrap();
                Ask.contact_manifolds(&at.inverse(), &*o, &*s, 0.1, &mut c, &mut back).unwrap();
            }
            DefaultQueryDispatcher.contact_manifolds(&at, &m, &*o, 0.1, &mut b, &mut None).unwrap();
            let (a, b, c) = (deepest(&a), deepest(&b), deepest(&c));
            let same = |x: f32, y: f32| x == y || (x - y).abs() < 5e-3;
            assert!(same(a, b) && same(c, b), "size {size}, place {k}: {a} and {c} instead of {b}");
        }
    }
}
/// Ein Quader fällt auf ihn und bleibt liegen
#[test]
fn something_comes_to_rest_on_it() {
    let mut p = Phys::default();
    p.meshes.entry("hills".into()).or_default().tri = Some(hills());
    let desc =
        |shape: &str, size: &[f32]| ColliderDesc { shape: shape.into(), size: size.into(), ..Default::default() };
    p.fixed(1, &desc("mesh", &[]), "hills", Vec3::ZERO, Quat::IDENTITY, Vec3::splat(2.0)).unwrap();
    let start = Vec3::new(0.5, 3.0, 0.4);
    p.dynamic(2, &desc("box", &[0.8, 0.4, 0.6]), "", start, Quat::IDENTITY, Vec3::ONE, 10.0).unwrap();
    let mut way = vec![];
    for _ in 0..400 {
        p.step(1.0 / 60.0, |_, at, _| way.push(at));
    }
    let end = way[way.len() - 1];
    assert!((0.0..1.6).contains(&end.y), "{end}");
    assert!(end.distance(way[way.len() - 20]) < 0.02, "{end} still moves");
}
/// Kisten poltern über ihn: Jeder Schritt berührt andere Dreiecke, mal mehr, mal weniger. Rapier darf keines behalten,
/// das nicht mehr anliegt, auch nicht, wenn ein Spiel zurückspult
#[test]
fn boxes_tumble_over_it_and_do_so_again() {
    let mut p = Phys::default();
    p.begin_round();
    p.meshes.entry("hills".into()).or_default().tri = Some(hills());
    let desc =
        |shape: &str, size: &[f32]| ColliderDesc { shape: shape.into(), size: size.into(), ..Default::default() };
    p.fixed(1, &desc("mesh", &[]), "hills", Vec3::ZERO, Quat::IDENTITY, Vec3::splat(2.0)).unwrap();
    for k in 0..36u32 {
        let at = Vec3::new((k % 6) as f32 * 1.7 - 4.0, 2.0 + (k % 5) as f32 * 0.5, (k / 6) as f32 * 1.7 - 4.0);
        let turn = Quat::from_rotation_x(k as f32);
        p.dynamic(2 + k, &desc("box", &[0.7, 0.3, 0.5]), "", at, turn, Vec3::ONE, 10.0).unwrap();
        p.impulse(2 + k, Vec3::new(4.0 - k as f32 * 0.2, 0.0, 2.5), Vec3::Y * 5.0);
    }
    let run = |p: &mut Phys, n: usize| {
        // Wer schläft, meldet sich nicht mehr, es zählt seine letzte Lage
        let mut all = std::collections::BTreeMap::new();
        for _ in 0..n {
            p.step(1.0 / 60.0, |id, at, turn| {
                all.insert(id, (at.to_array(), turn.to_array()));
            });
        }
        format!("{all:?}")
    };
    run(&mut p, 40);
    let kept = p.keep();
    let first = run(&mut p, 300);
    for n in [3, 90] {
        p.go_back(&kept);
        run(&mut p, n);
        p.go_back(&kept);
        assert!(run(&mut p, 300) == first, "they tumble differently after {n} steps that never were");
    }
}
/// Wird aus dem Stein ein Quader, bleibt keine Fläche der alten Dreiecke zurück
#[test]
fn a_new_shape_leaves_no_old_faces() {
    let (s, _) = both(1.0);
    let (o, cube) = (SharedShape::cuboid(0.4, 0.2, 0.3), SharedShape::cuboid(6.0, 0.1, 6.0));
    let at = Pose::translation(0.2, 0.3, 0.3);
    let (mut faces, mut space) = (Vec::<ContactManifold<(), ()>>::new(), None);
    Ask.contact_manifolds(&at, &*s, &*o, 0.1, &mut faces, &mut space).unwrap();
    assert!(faces.len() > 1 && space.is_some(), "rapier would trust the numbers of these faces");
    // Das tut rapier, wenn sich eine Form ändert
    space = None;
    Ask.contact_manifolds(&at, &*cube, &*o, 0.1, &mut faces, &mut space).unwrap();
    assert!(faces.len() == 1 && space.is_some());
}
