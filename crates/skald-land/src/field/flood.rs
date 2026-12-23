//! Wohin Wasser läuft: Senken auffüllen (Priority-Flood nach Barnes u. a. 2014), jedem Punkt seinen Abfluss geben und
//! zählen, wie viel Land darüber liegt.
use super::Field;
use std::{cmp::Reverse, collections::BinaryHeap, collections::VecDeque};

pub const NOWHERE: u32 = u32::MAX;
/// Die acht Nachbarn mit ihrem Abstand
pub(crate) const AROUND: [(isize, isize, f32); 8] = {
    const D: f32 = std::f32::consts::SQRT_2;
    [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, D), (-1, 1, D), (1, -1, D), (-1, -1, D)]
};

pub struct Flow {
    /// Höhe mit vollen Senken: Von überall geht es bergab
    pub full: Vec<f32>,
    /// Punkt, in den dieser abfließt, `NOWHERE` am Rand
    pub to: Vec<u32>,
    /// Alle Punkte von unten nach oben: Abfluss immer vor Zufluss
    pub order: Vec<u32>,
}
/// Zahl, die sich ordnet wie die Höhe
fn key(h: f32, i: u32) -> Reverse<u64> {
    let b = h.to_bits() as i32;
    let o = (b ^ ((b >> 31) as u32 >> 1) as i32) as u32 ^ 0x8000_0000;
    Reverse((o as u64) << 32 | i as u64)
}

/// `out`: Hier verlässt das Wasser das Land. Der Rand zählt immer dazu
pub fn flood(f: &Field, out: impl Fn(usize) -> bool) -> Flow {
    let n = f.n;
    let mut full = f.v.clone();
    let mut to = vec![NOWHERE; n * n];
    let mut seen = vec![false; n * n];
    let mut order = Vec::with_capacity(n * n);
    let mut heap = BinaryHeap::with_capacity(n * 8);
    let mut pit: VecDeque<u32> = VecDeque::new();
    for i in 0..n * n {
        let (x, y) = (i % n, i / n);
        if x == 0 || y == 0 || x == n - 1 || y == n - 1 || out(i) {
            seen[i] = true;
            heap.push(key(full[i], i as u32));
        }
    }
    // Ein Hauch Gefälle auf gefüllten Senken, damit das Wasser weiß, wohin
    let eps = f.step * 2e-5;
    loop {
        let c = match pit.pop_front() {
            Some(c) => c,
            None => match heap.pop() {
                Some(Reverse(k)) => k as u32,
                None => break,
            },
        };
        order.push(c);
        let h = full[c as usize];
        let (x, y) = ((c as usize % n) as isize, (c as usize / n) as isize);
        for (dx, dy, _) in AROUND {
            let (i, j) = (x + dx, y + dy);
            if i < 0 || j < 0 || i >= n as isize || j >= n as isize {
                continue;
            }
            let k = j as usize * n + i as usize;
            if seen[k] {
                continue;
            }
            seen[k] = true;
            to[k] = c;
            if full[k] <= h + eps {
                full[k] = h + eps;
                pit.push_back(k as u32);
            } else {
                heap.push(key(full[k], k as u32));
            }
        }
    }
    let mut flow = Flow { full, to, order };
    flow.steepest(n);
    flow
}
impl Flow {
    /// Nicht dorthin, woher die Flut kam, sondern dorthin, wo es am steilsten hinuntergeht
    fn steepest(&mut self, n: usize) {
        let mut rank = vec![0u32; n * n];
        self.order.iter().enumerate().for_each(|(k, i)| rank[*i as usize] = k as u32);
        for i in 0..n * n {
            if self.to[i] == NOWHERE {
                continue;
            }
            let (x, y) = ((i % n) as isize, (i / n) as isize);
            let mut best = (self.full[i] - self.full[self.to[i] as usize]) * 0.6;
            for (dx, dy, l) in AROUND {
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= n as isize || b >= n as isize {
                    continue;
                }
                let k = b as usize * n + a as usize;
                // Schräge Nachbarn sind mal näher, mal weiter: Auf glatten Hängen laufen sonst alle Bäche schnurgerade
                let l = if l > 1.0 {
                    1.0 + (crate::noise::hash(a as i32, b as i32, i as u32) & 255) as f32 / 256.0
                } else {
                    l
                };
                let s = (self.full[i] - self.full[k]) / l;
                if s > best && rank[k] < rank[i] {
                    (best, self.to[i]) = (s, k as u32);
                }
            }
        }
    }
    /// Land über jedem Punkt, in Punkten
    pub fn area(&self) -> Vec<f32> {
        let mut a = vec![1.0f32; self.to.len()];
        for i in self.order.iter().rev() {
            let to = self.to[*i as usize];
            if to != NOWHERE {
                a[to as usize] += a[*i as usize];
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_water_finds_a_way_out() {
        let mut f = Field::around(120.0, 1.0);
        f.fill(|p, _| crate::noise::fbm(p / 30.0, 4, 4, 0.5, 0.0) * 20.0);
        let w = flood(&f, |_| false);
        assert_eq!(w.order.len(), f.v.len());
        let a = w.area();
        let out: f32 = (0..a.len()).filter(|i| w.to[*i] == NOWHERE).map(|i| a[i]).sum();
        assert_eq!(out as usize, f.v.len());
        for i in 0..f.v.len() {
            assert!(w.full[i] >= f.v[i]);
            if w.to[i] != NOWHERE {
                assert!(w.full[i] > w.full[w.to[i] as usize]);
            }
        }
    }
    #[test]
    fn keys_sort_like_heights() {
        let h = [-300.5, -1.0, -0.0, 0.0, 0.3, 7.0, 900.0];
        assert!(h.windows(2).all(|w| key(w[0], 0).0 <= key(w[1], 0).0));
    }
}
