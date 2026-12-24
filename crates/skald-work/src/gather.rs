//! Aus vielen Dingen eine Liste machen, auf mehreren Kernen und trotzdem immer in derselben Reihenfolge.
use crate::{each, each_with};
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
/// Eine Liste, von der verschiedene Threads verschiedene Abschnitte ändern
struct Cut<T> {
    at: *mut T,
    len: usize,
    size: usize,
}
// Jeder Abschnitt gehört nur dem, der seine Nummer hat, siehe `part`
unsafe impl<T: Send> Sync for Cut<T> {}
impl<T> Cut<T> {
    fn new(all: &mut [T], size: usize) -> Self {
        Self { at: all.as_mut_ptr(), len: all.len(), size: size.max(1) }
    }
    fn parts(&self) -> usize {
        self.len.div_ceil(self.size)
    }
    /// Gültig, solange die Liste geliehen ist und niemand sonst Abschnitt `k` hat
    #[allow(clippy::mut_from_ref)]
    unsafe fn part(&self, k: usize) -> &mut [T] {
        let from = (k * self.size).min(self.len);
        unsafe { std::slice::from_raw_parts_mut(self.at.add(from), self.size.min(self.len - from)) }
    }
}
/// Eine Liste in Abschnitten zu je `size` ändern, `grain` davon am Stück. `f` bekommt die Nummer des Abschnitts dazu
pub fn chunks<T: Send>(all: &mut [T], size: usize, grain: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let all = Cut::new(all, size);
    // `each` gibt jede Nummer genau einmal aus
    each(all.parts(), grain, |k| f(k, unsafe { all.part(k) }));
}
/// Dasselbe mit drei gleich langen Listen: Zeile `k` von allen dreien
pub fn chunks3<T: Send>(all: [&mut [T]; 3], size: usize, grain: usize, f: impl Fn(usize, [&mut [T]; 3]) + Sync) {
    assert!(all.iter().all(|l| l.len() == all[0].len()), "three lists of the same length");
    let all = all.map(|l| Cut::new(l, size));
    // Drei verschiedene Listen, und `each` gibt jede Nummer genau einmal aus
    each(all[0].parts(), grain, |k| f(k, [0, 1, 2].map(|i| unsafe { all[i].part(k) })));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_chunk_knows_its_number() {
        let mut v = vec![0; 1003];
        chunks(&mut v, 10, 3, |k, part| part.iter_mut().for_each(|x| *x += k + 1));
        assert!(v.iter().enumerate().all(|(i, x)| *x == i / 10 + 1));
        chunks(&mut [0; 0], 10, 3, |_, _| panic!("there is nothing"));
    }
    #[test]
    fn three_lists_go_together() {
        let (mut a, mut b, mut c) = (vec![1; 95], vec![2; 95], vec![0; 95]);
        chunks3([&mut a, &mut b, &mut c], 10, 2, |k, [a, b, c]| {
            assert!(a.len() == if k == 9 { 5 } else { 10 } && b.len() == a.len());
            for i in 0..a.len() {
                (c[i], b[i]) = (a[i] + b[i], k);
            }
        });
        assert!(c.iter().all(|c| *c == 3) && b.iter().enumerate().all(|(i, b)| *b == i / 10));
    }
    #[test]
    fn the_order_stays() {
        for len in [0, 1, 7, 8, 9, 5000] {
            let all = gather(len, 8, |r, out| out.extend(r.filter(|k| k % 3 != 1)));
            assert_eq!(all, (0..len).filter(|k| k % 3 != 1).collect::<Vec<_>>());
        }
    }
}
