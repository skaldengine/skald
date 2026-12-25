use super::{Bind, Bound};
use skald_draw::{BLOCK, Pass, Slot, Step};

pub(super) struct Block {
    bytes: [u8; BLOCK],
    len: usize,
}
impl Block {
    pub fn new(pass: &Pass, step: &Step, bound: &Bound, values: &[u8]) -> Self {
        let mut b = Self { bytes: [0; BLOCK], len: 0 };
        for buffer in bound.buffers {
            let at = match buffer {
                Bind::At(at) => *at,
                Bind::Whole(b) => b.addr,
            };
            b.add(&at.to_ne_bytes());
        }
        b.add(values);
        for &i in pass.numbers() {
            let image = bound.images[i];
            let number = if step.writes.contains(&Slot::Image(i)) { image.rw[0] } else { image.tex };
            b.add(&number.to_ne_bytes());
        }
        b
    }
    fn add(&mut self, more: &[u8]) {
        self.bytes[self.len..self.len + more.len()].copy_from_slice(more);
        self.len += more.len();
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}
