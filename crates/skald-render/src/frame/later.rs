//! Etwas Großes neben dem Spiel anlegen, damit kein Bild darauf wartet.
use anyhow::{Result, anyhow};
use std::thread::JoinHandle;

pub struct Later<T>(Option<JoinHandle<Result<T>>>);
impl<T> Default for Later<T> {
    fn default() -> Self {
        Self(None)
    }
}
impl<T: Send + 'static> Later<T> {
    /// Beginnen, falls nicht schon etwas unterwegs ist
    pub fn want(&mut self, make: impl FnOnce() -> Result<T> + Send + 'static) {
        self.0.get_or_insert_with(|| std::thread::spawn(make));
    }
    /// Fertiges abholen. Ohne `live` wird darauf gewartet
    pub fn take(&mut self, live: bool) -> Result<Option<T>> {
        let Some(job) = self.0.take_if(|j| !live || j.is_finished()) else { return Ok(None) };
        job.join().map_err(|_| anyhow!("preparing a render target crashed"))?.map(Some)
    }
}
