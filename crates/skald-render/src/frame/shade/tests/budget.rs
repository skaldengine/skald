use super::super::{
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
