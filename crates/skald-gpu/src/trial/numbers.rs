use crate::pipeline::order::lines;
use std::collections::HashMap;

const HEAD: usize = 5;
const CAPABILITY: u32 = 17;
const INT64: u32 = 11;
const INT: u32 = 21;
const CONSTANT: u32 = 43;
const FUNCTION: u32 = 54;
const CHAIN: u32 = 67;
const DECORATE: u32 = 71;
const STRIDE: u32 = 6;

pub fn put(out: &mut Vec<u32>, w: &[u32]) {
    out.push((w.len() as u32) << 16 | w[0]);
    out.extend(&w[1..]);
}

pub fn without_chains(code: &[u32]) -> Option<Vec<u32>> {
    let all = lines(code)?;
    let op = |w: &[u32]| w[0] & 0xffff;
    let strides: HashMap<u32, u32> =
        all.iter().filter(|w| op(w) == DECORATE && w.len() == 4 && w[2] == STRIDE).map(|w| (w[1], w[3])).collect();
    let ints: HashMap<u32, (u32, u32)> = all.iter().filter(|w| op(w) == INT).map(|w| (w[1], (w[2], w[3]))).collect();
    let kind = |id: u32| all.iter().filter(|w| w.len() > 2 && w[2] == id).find_map(|w| ints.get(&w[1]).copied());
    let mut next = code[3];
    let mut new = || {
        next += 1;
        next - 1
    };
    let mut types = vec![];
    let wide = ints.iter().find(|i| *i.1 == (64, 0)).map_or_else(
        || {
            let id = new();
            put(&mut types, &[INT, id, 64, 0]);
            id
        },
        |i| *i.0,
    );
    let mut out = code[..HEAD].to_vec();
    if !all.iter().any(|w| op(w) == CAPABILITY && w[1] == INT64) {
        put(&mut out, &[CAPABILITY, INT64]);
    }
    let first = all.iter().position(|w| op(w) == FUNCTION)?;
    all[..first].iter().for_each(|w| out.extend(*w));
    let mut body = vec![];
    for w in &all[first..] {
        if op(w) != CHAIN || w.len() != 5 {
            body.extend(*w);
            continue;
        }
        let (stride, (bits, signed)) = (*strides.get(&w[1])?, kind(w[4])?);
        let [step, base, at, way, sum] = std::array::from_fn(|_| new());
        put(&mut types, &[CONSTANT, wide, step, stride, 0]);
        put(&mut body, &[117, wide, base, w[3]]);
        let convert = match (bits, signed) {
            (64, _) => 124,
            (_, 0) => 113,
            _ => 114,
        };
        put(&mut body, &[convert, wide, at, w[4]]);
        put(&mut body, &[132, wide, way, at, step]);
        put(&mut body, &[128, wide, sum, base, way]);
        put(&mut body, &[120, w[1], w[2], sum]);
    }
    out.extend(types);
    out.extend(body);
    out[3] = next;
    Some(out)
}

#[test]
fn a_step_through_memory_becomes_a_sum() {
    let mut code = vec![0x0723_0203, 0x0001_0600, 0, 20, 0];
    let all: [&[u32]; 8] = [
        &[CAPABILITY, 1],
        &[DECORATE, 7, STRIDE, 20],
        &[INT, 2, 32, 0],
        &[FUNCTION, 3, 4, 0, 5],
        &[61, 2, 8, 6],
        &[CHAIN, 7, 9, 10, 8],
        &[253],
        &[56],
    ];
    all.iter().for_each(|w| put(&mut code, w));
    let new = without_chains(&code).unwrap();
    let ops: Vec<u32> = lines(&new).unwrap().iter().map(|w| w[0] & 0xffff).collect();
    assert_eq!(ops, [17, 17, 71, 21, 21, 43, 54, 61, 117, 113, 132, 128, 120, 253, 56]);
    assert_eq!(new[3], 26);
}
