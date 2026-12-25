use super::{Extra, timeline};
use crate::Gpu;
use anyhow::Result;
use ash::vk;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub(crate) struct Side {
    pub family: u32,
    pub queue: vk::Queue,
    pub fore: vk::Semaphore,
    pub back: vk::Semaphore,
    pub count: AtomicU64,
    pub load: vk::Queue,
    pub loaded: vk::Semaphore,
    pub show: vk::Queue,
    pub shared: bool,
    sent: AtomicU64,
    here: AtomicU64,
}
impl Side {
    pub fn new(dev: &ash::Device, family: u32, queues: u32) -> Result<Self> {
        let queue = |k| unsafe { dev.get_device_queue(family, k) };
        Ok(Self {
            family,
            queue: queue(0),
            fore: timeline(dev)?,
            back: timeline(dev)?,
            count: AtomicU64::new(0),
            load: queue((queues - 1).min(1)),
            show: queue(queues - 1),
            shared: queues < 3,
            loaded: timeline(dev)?,
            sent: AtomicU64::new(0),
            here: AtomicU64::new(0),
        })
    }
    pub fn send(&self) -> u64 {
        self.sent.fetch_add(1, Relaxed) + 1
    }
    pub fn arrived(&self, n: u64) {
        self.here.fetch_max(n, Relaxed);
    }
    pub fn here(&self) -> u64 {
        self.here.load(Relaxed)
    }
}
impl Gpu {
    pub(crate) fn load_side(&self) -> Option<&Side> {
        self.side.as_ref().filter(|_| self.extras.has(Extra::AsyncLoading))
    }
}
