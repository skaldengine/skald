//! Aus vielen Dingen eine Liste machen, auf mehreren Kernen und trotzdem immer in derselben Reihenfolge.
use crate::each_with;
use std::ops::Range;

/// `f` bekommt je `grain` Nummern unter `len` und hängt an, was daraus wird. Die Stücke stehen danach hintereinander,
/// als hätte ein Kern alles der Reihe nach gerechnet
pub fn gather<T: Send>(len: usize, grain: usize, f: impl Fn(Range<usize>, &mut Vec<T>) + Sync) -> Vec<T> {
    let grain = grain.max(1);
    let mut out = vec![];
    if len <= grain {
        f(0..len, &mut out);
        return out;
    }
    let mut parts: Vec<Vec<T>> = vec![];
    parts.resize_with(len.div_ceil(grain), Vec::new);
    each_with(&mut parts, 1, |k, part| f(k * grain..len.min((k + 1) * grain), part));
    out.reserve(parts.iter().map(Vec::len).sum());
    parts.iter_mut().for_each(|p| out.append(p));
    out
}
/// Eine Liste in Abschnitten zu je `size` ändern, `grain` davon am Stück. `f` bekommt die Nummer des Abschnitts dazu
pub fn chunks<T: Send>(all: &mut [T], size: usize, grain: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let mut parts: Vec<&mut [T]> = all.chunks_mut(size.max(1)).collect();
    each_with(&mut parts, grain, |k, part| f(k, part));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_chunk_knows_its_number() {
        let mut v = vec![0; 1003];
        chunks(&mut v, 10, 3, |k, part| part.iter_mut().for_each(|x| *x += k + 1));
        assert!(v.iter().enumerate().all(|(i, x)| *x == i / 10 + 1));
    }
    #[test]
    fn the_order_stays() {
        for len in [0, 1, 7, 8, 9, 5000] {
            let all = gather(len, 8, |r, out| out.extend(r.filter(|k| k % 3 != 1)));
            assert_eq!(all, (0..len).filter(|k| k % 3 != 1).collect::<Vec<_>>());
        }
    }
}
