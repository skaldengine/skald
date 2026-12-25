use super::Stream;
use crate::{fields::Field, res::Resources};
use anyhow::Result;
use skald_gpu::Buffer;
use std::{sync::Arc, time::Duration};

impl Resources {
    pub fn sow(&mut self, f: &Arc<Field>, calm: bool) -> Result<()> {
        let s = &mut self.stream;
        if s.sown.contains(&f.key) || s.grown.iter().any(|g| g.0 == f.key) {
            return Ok(());
        }
        s.hire(&self.gpu)?;
        s.sown.push(f.key);
        s.open += 1;
        s.hands.as_ref().unwrap().sow(f.clone(), calm);
        Ok(())
    }
    pub fn grown(&mut self, n: u64, wait: bool) -> Result<Vec<(u64, Buffer)>> {
        while wait && !self.stream.sown.is_empty() {
            self.take(n, 0, Duration::from_millis(100))?;
        }
        Ok(std::mem::take(&mut self.stream.grown))
    }
}
impl Stream {
    pub fn sowing(&self) -> bool {
        !self.sown.is_empty()
    }
}
