//! Fensterbilder holen. Wer sie vor der Eingabe holt, wartet nicht mehr zwischen Eingabe und Bild.
use super::Swapchain;
use anyhow::Result;
use ash::vk;
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

/// Ein geholtes Fensterbild, bis es angezeigt wird
#[derive(Clone, Copy)]
pub struct Shot {
    pub image: u32,
    pub(crate) sem: vk::Semaphore,
}

impl Swapchain {
    /// Schon jetzt auf das nächste Bild warten, damit es [`Self::acquire`] später liegen hat
    pub fn early(&self) -> Result<()> {
        // Zu zweit gezeigte Bilder holt sich das Zeichnen selbst: Ihr Takt gehört dem anderen Thread
        if self.pacer.is_none() && self.early.lock().is_none() {
            let begin = Instant::now();
            let shot = self.next()?;
            self.gpu.rest.fetched(begin.elapsed());
            *self.early.lock() = shot;
        }
        Ok(())
    }
    /// Nächstes Fensterbild. `None`: Fenster neu anlegen
    pub fn acquire(&self) -> Result<Option<Shot>> {
        if let Some(s) = self.early.lock().take() {
            return Ok(Some(s));
        }
        let t = Instant::now();
        let r = self.next();
        self.gpu.waited.fetch_add(t.elapsed().as_micros() as u64, Ordering::Relaxed);
        r
    }
    fn next(&self) -> Result<Option<Shot>> {
        let sem = self.sems[self.turn.fetch_add(1, Ordering::Relaxed) as usize % self.sems.len()];
        // Der andere Thread zeigt an, während wir hier warten: nie die Sperre dabei halten
        let patience = if self.pacer.is_some() { 0 } else { u64::MAX };
        loop {
            let r = {
                let _s = self.lock.lock();
                unsafe { self.loader.acquire_next_image(self.raw, patience, sem, vk::Fence::null()) }
            };
            return match r {
                Ok((image, _)) => Ok(Some(Shot { image, sem })),
                Err(vk::Result::NOT_READY | vk::Result::TIMEOUT) => {
                    std::thread::sleep(Duration::from_micros(200));
                    continue;
                }
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::ERROR_SURFACE_LOST_KHR) => Ok(None),
                Err(e) => self.gpu.told(Err(e)),
            };
        }
    }
}
