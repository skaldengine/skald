use crate::random::{Rng, STEP};
use rayon::prelude::*;

const SHARE: u64 = 880;
const LONGEST: u64 = 8;
const MOST: u64 = 64;
const USUAL: u64 = 8;

pub(super) fn ahead<T: Send>(r: &mut Rng, wanted: u32, one: impl Fn(&mut Rng) -> T + Sync) -> Vec<T> {
    let from = r.0;
    let after = |n: u64| Rng(from.wrapping_add(n.wrapping_mul(STEP)));
    let taken = |r: &Rng| r.0.wrapping_sub(from).wrapping_mul(BACK);
    let draws = wanted as u64 * USUAL;
    let long = SHARE * (draws / (4 * SHARE)).clamp(1, LONGEST);
    let read = |k: u64| {
        let mut r = after(k * long);
        let mut all = vec![];
        let mut at = k * long;
        while at < (k + 1) * long {
            all.push((at, one(&mut r)));
            at = taken(&r);
        }
        (all, at)
    };
    let parts: Vec<_> = (0..draws.div_ceil(long).clamp(1, MOST)).into_par_iter().map(read).collect();
    let mut out = vec![];
    let mut at = 0;
    for (k, (mut all, end)) in parts.into_iter().enumerate() {
        while at < (k as u64 + 1) * long {
            if let Ok(i) = all.binary_search_by_key(&at, |t| t.0) {
                out.extend(all.drain(i..).map(|t| t.1));
                at = end;
            } else {
                let mut r = after(at);
                out.push(one(&mut r));
                at = taken(&r);
            }
        }
    }
    *r = after(at);
    out
}
const BACK: u64 = {
    let (mut x, mut k) = (STEP, 0);
    while k < 5 {
        x = x.wrapping_mul(2u64.wrapping_sub(STEP.wrapping_mul(x)));
        k += 1;
    }
    x
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    #[test]
    fn many_hands_read_the_same_numbers_as_one() {
        assert_eq!(STEP.wrapping_mul(BACK), 1);
        for (miss, short, long) in [(0.0, 2, 8), (0.02, 2, 8), (0.3, 2, 8), (0.1, 5, 11), (0.0, 5, 11), (1.0, 2, 8)] {
            let calls = AtomicUsize::new(0);
            let one = |r: &mut Rng| {
                calls.fetch_add(1, Relaxed);
                let first = r.f();
                let more = if first < miss { short } else { long };
                (1..more).fold(first, |s, _| s + r.f()).to_bits()
            };
            let (mut a, mut b) = (Rng(77), Rng(77));
            for wanted in [1, 100, 3000, 20_000] {
                calls.store(0, Relaxed);
                let new = ahead(&mut a, wanted, one);
                let asked = calls.load(Relaxed);
                assert!(asked < new.len() * 3 / 2 + 200, "{miss}: {asked} calls for {}", new.len());
                let old: Vec<u32> = (0..new.len()).map(|_| one(&mut b)).collect();
                assert!(new == old && a.0 == b.0, "{miss} {short} {long} {wanted}");
            }
        }
    }
}
