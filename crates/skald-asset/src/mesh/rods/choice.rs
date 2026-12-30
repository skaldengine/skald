use super::{NONE, Rods, rod::Rod};
use std::collections::{HashMap, HashSet};

const SEEN: f32 = 6.0;
const COARSER: f32 = 1.5;

pub(super) struct Choice {
    pub err: f32,
    pub tris: usize,
    pub more: f32,
    pub kept: Vec<(u32, usize)>,
}

struct Order {
    all: Vec<u32>,
    held: usize,
}

impl Rods<'_> {
    pub(super) fn best(&self, here: &[u32], budget: usize, floor: f32) -> Option<Choice> {
        let order = self.order(here);
        let fits = |err: f32| self.choice(&order, err).filter(|c| c.tris <= budget);
        let mut low = floor.max(1e-5);
        let mut high = low;
        let mut best = fits(high);
        for _ in 0..24 {
            if best.is_some() {
                break;
            }
            (low, high) = (high, high * COARSER);
            best = fits(high);
        }
        if best.is_some() && high > low {
            for _ in 0..10 {
                let half = (low + high) * 0.5;
                match fits(half) {
                    Some(c) => (high, best) = (half, Some(c)),
                    None => low = half,
                }
            }
        }
        best.map(|c| Choice { err: c.err.max(floor), ..c })
    }

    fn order(&self, here: &[u32]) -> Order {
        let standing = |k: &u32| self.kids[*k as usize].iter().filter(|c| self.stands[**c as usize] > 0.0).count();
        let mut left: HashMap<u32, usize> = here.iter().map(|k| (*k, standing(k))).collect();
        let long = |k: u32| self.rod(k).map_or(0.0, |r| r.long);
        let (mut now, mut gone) = (here.to_vec(), vec![]);
        loop {
            let free: Vec<u32> = now.iter().copied().filter(|k| left[k] == 0).collect();
            let shorter = |w: &[u32]| if w.len() > 1 && long(w[1]) < long(w[0]) { w[1] } else { w[0] };
            let pairs = if free.len() > 1 { free.len() / 2 * 2 } else { free.len() };
            let mut go: Vec<u32> = free[..pairs].chunks(2).map(shorter).collect();
            if go.is_empty() {
                break;
            }
            go.sort_by(|a, b| long(*a).total_cmp(&long(*b)));
            for k in &go {
                if let Some(n) = left.get_mut(&self.parent[*k as usize]) {
                    *n -= 1;
                }
            }
            let out: HashSet<u32> = go.iter().copied().collect();
            now.retain(|k| !out.contains(k));
            gone.extend(go);
        }
        let held = now.len();
        now.extend(gone.into_iter().rev());
        Order { all: now, held }
    }

    fn choice(&self, order: &Order, err: f32) -> Option<Choice> {
        let want: f32 = order.all.iter().map(|k| self.stands[*k as usize]).sum();
        let (mut own, mut grows, mut tris) = (0.0, 0.0, 0);
        let (mut kept, mut bend, mut out) = (vec![], 0.0f32, HashSet::new());
        for (n, k) in order.all.iter().enumerate() {
            if n >= order.held.max(1) && grows > 0.0 && SEEN * (want - own) <= err * grows {
                bend = order.all[n..].iter().map(|k| self.gone[*k as usize]).fold(bend, f32::max);
                break;
            }
            let lay = |r: &Rod| r.lays.iter().position(|l| l.fits && l.bend <= err);
            let step = self.rod(*k).and_then(lay).filter(|_| !out.contains(&self.parent[*k as usize]));
            let Some((step, rod)) = step.zip(self.rod(*k)) else {
                if n < order.held {
                    return None;
                }
                bend = bend.max(self.gone[*k as usize]);
                out.insert(*k);
                continue;
            };
            let lay = &rod.lays[step];
            (own, grows, tris, bend) = (own + rod.own, grows + lay.grows, tris + lay.tris, bend.max(lay.bend));
            kept.push((*k, step));
        }
        let more = ((want - own) / grows).max(0.0);
        let fits = grows > 0.0 && SEEN * more <= err * 1.0001;
        fits.then_some(Choice { err: bend.max(SEEN * more), tris, more, kept })
    }

    pub(super) fn leave(&mut self, k: u32, err: f32) {
        let up = self.parent[k as usize];
        if up != NONE {
            let gone = &mut self.gone[up as usize];
            *gone = gone.max(err);
        }
    }
}
