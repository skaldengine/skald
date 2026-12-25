use super::Swapchain;
use anyhow::Result;
use ash::vk;
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub struct Shot {
    pub image: u32,
    pub(crate) sem: vk::Semaphore,
}

impl Swapchain {
    pub fn early(&self) -> Result<()> {
        if self.pacer.is_none() && self.early.lock().is_none() {
            let begin = Instant::now();
            let shot = self.next()?;
            self.gpu.rest.fetched(begin.elapsed());
            *self.early.lock() = shot;
        }
        Ok(())
    }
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
        let Some(sem) = in_turn(&self.turn, &self.sems) else { return Ok(None) };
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
fn in_turn(turn: &AtomicU32, sems: &[vk::Semaphore]) -> Option<vk::Semaphore> {
    let k = turn.fetch_add(1, Ordering::Relaxed) as usize;
    sems.get(k.checked_rem(sems.len())?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ash::vk::Handle;

    #[test]
    fn a_window_that_began_minimised_has_no_picture_to_fetch() {
        let sems = [1, 2].map(vk::Semaphore::from_raw);
        assert_eq!(in_turn(&AtomicU32::new(0), &[]), None);
        let turn = AtomicU32::new(0);
        assert_eq!([(); 3].map(|_| in_turn(&turn, &sems)), [Some(sems[0]), Some(sems[1]), Some(sems[0])]);
    }
}
