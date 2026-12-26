use super::{Field, Growth, Soil, store::KindGpu};
use crate::res::Resources;

const PRIME: u64 = 0x9e37_79b9_7f4a_7c15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tall {
    pub ball: [f32; 4],
    pub at: [u32; 2],
    pub stamp: u64,
}

pub fn mixed(a: u64, b: u64) -> u64 {
    let h = (a.wrapping_mul(PRIME) ^ b).wrapping_mul(PRIME);
    h ^ h >> 29
}
impl Field {
    pub(super) fn tall(&self, nr: u32, kinds: &[KindGpu], all: &mut Vec<Tall>) {
        if !self.looks.rt || kinds.iter().all(|k| k.sheet == u32::MAX) {
            return;
        }
        let stamp = mixed(self.key, self.version);
        let there = self.blocks.iter().enumerate().filter(|b| b.1[3] > 0.0);
        all.extend(there.map(|(k, b)| Tall { ball: *b, at: [nr, k as u32], stamp: mixed(stamp, k as u64) }));
    }
}
impl Growth {
    pub(super) fn tall(&self, res: &Resources, sheet: &dyn Fn(u32) -> u32) -> Vec<bool> {
        self.sorts.iter().map(|s| s.rt && self.kind(res, s, sheet).sheet != u32::MAX).collect()
    }
}
impl Soil {
    pub(super) fn tall(&self, nr: u32, sorts: &[bool], all: &mut Vec<Tall>) {
        for b in self.beds().values().filter(|b| b.kinds.iter().any(|k| sorts[*k as usize])) {
            let stamp = mixed(b.version, b.ripe as u64);
            let there = b.balls.iter().zip(b.slots()).filter(|(ball, slot)| ball[3] > 0.0 && self.is_there(**slot));
            all.extend(there.map(|(ball, slot)| Tall {
                ball: *ball,
                at: [nr, *slot],
                stamp: mixed(stamp, *slot as u64),
            }));
        }
    }
}
