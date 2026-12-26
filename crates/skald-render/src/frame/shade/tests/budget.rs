use super::super::{
    budget::rougher,
    lists::{Answer, CLUSTERS, COUNTERS, NODES, SOLID, answers},
    plan::{S_CLUSTERS, S_NODES, S_SOLID, S_TRIS},
};

#[test]
fn a_map_tells_how_full_its_lists_were() {
    let mut words = vec![0; COUNTERS as usize];
    let mut set = |at: u32, n: u32| words[at as usize] = n;
    set(S_NODES + 6, NODES / 4);
    set(S_CLUSTERS, CLUSTERS / 2);
    set(S_SOLID + 1, SOLID * 3);
    set(S_TRIS + 1, 77);
    let of = |slot, rough, triangles, load| Answer { slot, rough, triangles, load };
    assert_eq!(answers(&words, &[(4, 1.0), (9, 2.0)]), [of(4, 1.0, 0, 0.5), of(9, 2.0, 77, 3.0)]);
}
#[test]
fn a_full_map_gets_coarser_until_everything_fits() {
    let need = |rough: f32, power: f32| 4.6 / rough.powf(power);
    for (live, power) in [true, false].into_iter().flat_map(|l| [0.8, 1.4, 2.0].map(|p| (l, p))) {
        let mut all = vec![1.0];
        for k in 0..20 {
            all.push(rougher(all[k], need(all[k], power), live));
        }
        let last = all[20];
        assert!(need(last, power) <= 1.0 && last < 9.0, "{live} {power}: {all:?}");
        assert!(all[10..].iter().all(|r| *r == last), "it comes to rest, {live} {power}: {all:?}");
    }
    assert_eq!([rougher(3.0, 0.7, true), rougher(3.0, 0.1, false), rougher(1.0, 0.0, true)], [3.0, 3.0 / 1.4, 1.0]);
}
