use super::{
    change::{HEAD, op},
    numbers::put,
};
use crate::pipeline::order::lines;
use std::collections::HashSet;

fn made(w: &[u32]) -> Option<u32> {
    match op(w) {
        11 | 19..=33 => w.get(1).copied(),
        41..=59 => w.get(2).copied(),
        _ => None,
    }
}
pub fn empty(code: &[u32]) -> Option<Vec<u32>> {
    let all = lines(code)?;
    let main = all.iter().find(|w| op(w) == 15)?[2];
    let mut out = code[..HEAD].to_vec();
    out[3] += 1;
    let mut inside = false;
    let known: HashSet<u32> = all.iter().take_while(|w| op(w) != 54).filter_map(|w| made(w)).chain([main]).collect();
    for w in all.iter().filter(|w| !matches!(op(w), 5 | 6) && (op(w) != 71 || known.contains(&w[1]))) {
        inside |= op(w) == 54 && w[2] == main;
        if !inside || op(w) == 54 {
            out.extend(*w);
        } else if op(w) == 56 {
            put(&mut out, &[248, code[3]]);
            put(&mut out, &[253]);
            out.extend(*w);
            inside = false;
        }
    }
    Some(out)
}

#[test]
fn an_empty_shader_keeps_its_name_and_does_nothing() {
    let mut code = vec![0x0723_0203, 0x0001_0600, 0, 40, 0];
    let all: [&[u32]; 9] = [
        &[15, 5, 30, 0],
        &[5, 8, 0],
        &[71, 11, 5300],
        &[71, 1, 6, 4],
        &[22, 1, 32],
        &[54, 5, 30, 0, 6],
        &[248, 7],
        &[253],
        &[56],
    ];
    all.iter().for_each(|w| put(&mut code, w));
    let new = empty(&code).unwrap();
    assert_eq!(lines(&new).unwrap().iter().map(|w| op(w)).collect::<Vec<_>>(), [15, 71, 22, 54, 248, 253, 56]);
}
