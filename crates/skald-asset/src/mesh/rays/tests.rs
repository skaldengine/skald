use super::*;
use crate::mesh::Vertex;

fn cluster(material: u32, error: f32, parent: f32) -> Cluster {
    let counts = Cluster::pack_counts(64, 100, material);
    Cluster { counts, lod_error: error, parent_error: parent, ..Default::default() }
}

#[test]
fn wood_stays_exact_and_only_leaves_pay_for_the_budget_of_a_plant() {
    let mut m = Mesh { leaves: vec![false, true], ..Default::default() };
    for (material, fine, next) in [(0, 10_000, 0.0225), (1, 6_000, 0.01)] {
        m.clusters.extend((0..fine).map(|_| cluster(material, 0.0, next)));
        m.clusters.extend((0..fine / 2).map(|_| cluster(material, next, f32::MAX)));
    }
    (m.info.source_tris, m.info.radius) = (1_600_000, 8.0);
    let first = &wishes(&m)[0];
    assert!(first.error <= FINE && first.leaves >= 0.0225, "{} m, leaves {} m", first.error, first.leaves);
    assert_eq!(first.tris, 1_000_000 + 300_000);
}

#[test]
fn a_small_plant_is_seen_as_it_is_and_its_leaves_get_coarse_before_its_wood() {
    let mut m = Mesh { leaves: vec![false, true], ..Default::default() };
    for (material, fine) in [(0, 40), (1, 120)] {
        m.clusters.extend((0..fine).map(|_| cluster(material, 0.0, 0.055)));
        m.clusters.extend((0..fine / 2).map(|_| cluster(material, 0.055, f32::MAX)));
    }
    (m.info.source_tris, m.info.radius) = (16_000, 8.0);
    let all = wishes(&m);
    assert_eq!((all[0].tris, all[0].leaves <= FINE), (16_000, true));
    let flat = all.iter().find(|w| w.leaves >= 0.055).unwrap();
    assert!(flat.error < 0.055 && flat.tris == 10_000, "{} m, {} triangles", flat.error, flat.tris);
}
#[test]
fn a_part_knows_how_large_its_cards_are() {
    let corner = |x: f32, y: f32| Vertex { pos: [x, y, 0.0], ..Default::default() };
    let verts = [corner(0.0, 0.0), corner(2.0, 0.0), corner(2.0, 0.5), corner(0.0, 0.5)];
    let grid = Grid::new(glam::Vec3::ZERO, glam::Vec3::ONE * 2.0);
    let tris = [[0, 1, 2], [0, 2, 3]].map(|v| Tri { v, m: 1 });
    let card = |cut: &[bool]| RayPart::new(&verts, &tris, &grid, cut).card;
    assert_eq!(card(&[true, false]), 0.0);
    assert!((card(&[false, true]) - 1.0).abs() < 1e-4);
}
