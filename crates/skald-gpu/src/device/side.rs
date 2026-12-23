//! Die zweite Warteschlange: Sie rechnet neben dem Zeichnen und lädt, ohne dass ein Bild darauf wartet.
use super::{Extra, timeline};
use crate::Gpu;
use anyhow::Result;
use ash::vk;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Beide Warteschlangen sprechen sich über Zähler ab, die nur steigen
pub(crate) struct Side {
    pub family: u32,
    pub queue: vk::Queue,
    /// Gezeichnet bis hier: darauf wartet das Rechnen
    pub fore: vk::Semaphore,
    /// Gerechnet bis hier: darauf wartet das Zeichnen
    pub back: vk::Semaphore,
    /// Letzter vergebener Stand beider Zähler
    pub count: AtomicU64,
    /// Für den Nachschub. Hat die Karte nur eine Warteschlange dieser Art, ist es dieselbe wie `queue`
    pub load: vk::Queue,
    pub loaded: vk::Semaphore,
    /// Zeigt Bilder an, während die erste noch zeichnet, siehe `swapchain/pacer.rs`
    pub show: vk::Queue,
    /// `show` ist zugleich eine der anderen: Wer sie benutzt, braucht `Gpu::queue_lock`
    pub shared: bool,
    /// Ladungen: abgeschickt und angekommen
    sent: AtomicU64,
    here: AtomicU64,
}
impl Side {
    /// `queues`: So viele Warteschlangen dieser Familie sind eingerichtet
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
    /// Nummer der nächsten Ladung. Der Aufrufer hält die Warteschlange
    pub fn send(&self) -> u64 {
        self.sent.fetch_add(1, Relaxed) + 1
    }
    pub fn arrived(&self, n: u64) {
        self.here.fetch_max(n, Relaxed);
    }
    /// Stand, auf den das nächste Bild formal wartet. Er ist schon erreicht und kostet nichts, aber erst damit ist
    /// das Geladene auch für die andere Warteschlange sichtbar.
    pub fn here(&self) -> u64 {
        self.here.load(Relaxed)
    }
}
impl Gpu {
    /// Darüber kommt der Nachschub, wenn er neben dem Zeichnen laufen darf
    pub(crate) fn load_side(&self) -> Option<&Side> {
        self.side.as_ref().filter(|_| self.extras.has(Extra::AsyncLoading))
    }
}
