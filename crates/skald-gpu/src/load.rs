//! Ladefortschritt: Start, Shader, Texturen und Modelle zählen hier mit, der Ladebildschirm liest ab.
use std::sync::atomic::{AtomicU32, Ordering};

/// Ladefortschritt für den Ladebildschirm.
pub struct Load {
    stage: AtomicU32,
    done: AtomicU32,
    total: AtomicU32,
}
pub static LOAD: Load = Load { stage: AtomicU32::new(0), done: AtomicU32::new(0), total: AtomicU32::new(1) };
impl Load {
    /// 0 Start, 1 Shader, 2 Texturen, 3 Modelle, 4 Welt
    pub fn begin(&self, stage: u32, total: usize) {
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total.max(1) as u32, Ordering::Relaxed);
        self.stage.store(stage, Ordering::Relaxed);
    }
    pub fn step(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }
    pub fn get(&self) -> (u32, u32, u32) {
        (self.stage.load(Ordering::Relaxed), self.done.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed))
    }
}
