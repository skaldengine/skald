use super::*;

const TYPES: [&[u32]; 9] = [
    &[21, 1, 32, 0],
    &[43, 1, 2, 4],
    &[28, 3, 1, 2],
    &[44, 3, 4, 2, 2, 2, 2],
    &[32, 5, LOCAL, 3],
    &[32, 6, LOCAL, 1],
    &[19, 7],
    &[33, 8, 7],
    &[43, 1, 9, 20],
];
const BEFORE: [&[u32]; 4] = [&[ENTRY, 5, 10, 0], &[NAME, 20, 0], &[NAME, 21, 0], &[71, 3, 6, 4]];
const START: [&[u32]; 4] = [&[54, 7, 10, 0, 8], &[248, 11], &[59, 5, 20, LOCAL], &[59, 5, 21, LOCAL]];
const END: [&[u32]; 2] = [&[253], &[56]];

fn module(parts: &[&[&[u32]]]) -> Vec<u32> {
    let mut code = vec![0x0723_0203, 0x0001_0600, 0, 40, 0];
    parts.concat().iter().for_each(|w| code.extend(line(w[0], &w[1..])));
    code
}
fn with(body: &[&[u32]]) -> Vec<u32> {
    module(&[&BEFORE, &TYPES, &START, body, &END])
}

#[test]
fn a_table_is_there_once_and_never_filled_again() {
    let read: [&[u32]; 6] =
        [&[62, 20, 4], &[65, 6, 22, 20, 9], &[61, 1, 23, 22], &[62, 21, 4], &[65, 6, 24, 21, 23], &[61, 1, 25, 24]];
    let new = module(&[
        &[&[ENTRY, 5, 10, 0, 20], &[NAME, 20, 0], &[71, 3, 6, 4], &[71, 20, NOT_WRITABLE]],
        &TYPES,
        &[&[32, 40, WHOLE, 1], &[32, 41, WHOLE, 3], &[59, 41, 20, WHOLE, 4]],
        &START[..2],
        &[&[65, 40, 22, 20, 9], &[61, 1, 23, 22], &[65, 40, 24, 20, 23], &[61, 1, 25, 24]],
        &END,
    ]);
    let mut made = tables_once(with(&read));
    assert_eq!(std::mem::replace(&mut made[3], 40), 42);
    assert_eq!(made, new);
    made[3] = 42;
    assert_eq!(tables_once(made.clone()), made);
}
#[test]
fn a_list_that_changes_or_is_handed_on_stays_where_it_is() {
    let filled: &[u32] = &[62, 20, 4];
    let chain: &[u32] = &[65, 6, 22, 20, 9];
    let cases: [&[&[u32]]; 7] = [
        &[filled, chain, &[62, 22, 9]],
        &[filled, filled, chain, &[61, 1, 23, 22]],
        &[&[62, 20, 30], chain, &[61, 1, 23, 22]],
        &[chain, &[61, 1, 23, 22]],
        &[filled, &[57, 7, 23, 12, 20]],
        &[filled, chain, &[57, 7, 23, 12, 22]],
        &[filled, chain, &[12, 1, 23, 13, 35, 9, 22]],
    ];
    for body in cases {
        assert_eq!(tables_once(with(body)), with(body), "{body:?}");
    }
}
#[test]
fn a_number_that_looks_like_the_name_of_a_table_is_only_a_number() {
    let body: [&[u32]; 4] = [&[62, 20, 4], &[65, 6, 22, 20, 9], &[61, 1, 23, 22], &[81, 1, 24, 30, 20]];
    let new = tables_once(with(&body));
    assert!(!lines(&new).unwrap().iter().any(|w| op(w) == STORE));
}
#[test]
fn older_shaders_and_what_is_not_understood_stay_as_they_are() {
    let mut old = with(&[&[62, 20, 4], &[65, 6, 22, 20, 9], &[61, 1, 23, 22]]);
    old[1] = 0x0001_0300;
    for code in [old, vec![], vec![0x0723_0203], vec![0, 0x0001_0600, 0, 0, 0, 9 << 16 | 39, 1]] {
        assert_eq!(tables_once(code.clone()), code);
    }
}
