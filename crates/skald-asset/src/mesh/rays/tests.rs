use super::*;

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
