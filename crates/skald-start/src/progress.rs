use crate::Kind;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static DONE: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn step() {
    DONE.fetch_add(1, Relaxed);
}
pub fn written() -> usize {
    DONE.load(Relaxed)
}
pub fn steps(k: &Kind) -> usize {
    k.models.len() + k.textures.len() + k.sounds.len() + k.stock.len() + k.art.len()
}
