//! Zeigt Bilder im gleichen Abstand an: erst das errechnete, einen halben Bildabstand später das gezeichnete.
//! Läuft auf einem eigenen Thread und einer eigenen Warteschlange, damit das Zeichnen des nächsten nicht dazwischenkommt.
use crate::Gpu;
use ash::{khr, vk};
use parking_lot::Mutex;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// Bilder, die zusammengehören, mit dem Zählerstand, ab dem sie fertig sind
struct Job {
    images: Vec<(u32, vk::Semaphore)>,
    value: u64,
}
/// Was beide Threads sehen
#[derive(Default)]
struct Shared {
    /// Das Fenster muss neu angelegt werden
    stale: AtomicBool,
    /// Aufträge, die noch nicht ganz angezeigt sind
    open: AtomicU32,
    /// Abstände zwischen den gezeigten Bildern (ms), für Messungen
    gaps: Mutex<Vec<f32>>,
}
pub(crate) struct Pacer {
    jobs: Option<Sender<Job>>,
    thread: Option<JoinHandle<()>>,
    shared: Arc<Shared>,
}
pub(super) struct Line {
    pub gpu: Arc<Gpu>,
    pub loader: khr::swapchain::Device,
    pub raw: vk::SwapchainKHR,
    pub queue: vk::Queue,
    /// Anzeigen und Holen vertragen sich nicht gleichzeitig
    pub lock: Arc<Mutex<()>>,
}

impl Pacer {
    pub(super) fn new(line: Line) -> std::io::Result<Self> {
        let (tx, rx) = channel();
        let shared = Arc::new(Shared::default());
        let s = shared.clone();
        let thread = std::thread::Builder::new().name("frame pacing".into()).spawn(move || run(&line, &rx, &s))?;
        Ok(Self { jobs: Some(tx), thread: Some(thread), shared })
    }
    /// Rückgabe: Fenster muss neu angelegt werden
    pub fn send(&self, images: Vec<(u32, vk::Semaphore)>, value: u64) -> bool {
        self.shared.open.fetch_add(1, Ordering::AcqRel);
        if let Some(tx) = &self.jobs {
            let _ = tx.send(Job { images, value });
        }
        self.shared.stale.load(Ordering::Relaxed)
    }
    pub fn gaps(&self) -> Vec<f32> {
        std::mem::take(&mut *self.shared.gaps.lock())
    }
    /// Warten, bis höchstens ein Paar noch nicht ganz auf dem Bildschirm ist
    pub fn catch_up(&self) {
        while self.shared.open.load(Ordering::Acquire) > 1 && self.thread.as_ref().is_some_and(|t| !t.is_finished()) {
            std::thread::sleep(Duration::from_micros(200));
        }
    }
}
/// Zeigt noch alles an, was unterwegs ist
impl Drop for Pacer {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run(line: &Line, jobs: &Receiver<Job>, s: &Shared) {
    let (mut beat, mut last) = (Beat::default(), None::<Instant>);
    while let Ok(j) = jobs.recv() {
        let info = vk::SemaphoreWaitInfo::default();
        let (sems, values) = ([line.gpu.timeline], [j.value]);
        let _ = unsafe { line.gpu.dev.wait_semaphores(&info.semaphores(&sems).values(&values), u64::MAX) };
        let done = Instant::now();
        let half = beat.half(done);
        for (k, (i, wait)) in j.images.iter().enumerate() {
            sleep_until(done + half * k as u32);
            if !line.show(*i, *wait) {
                s.stale.store(true, Ordering::Relaxed);
            }
            let now = Instant::now();
            let gap = last.replace(now).map_or(0.0, |l| (now - l).as_secs_f32() * 1000.0);
            let mut g = s.gaps.lock();
            if g.len() >= 1 << 14 {
                g.clear();
            }
            g.push(gap);
        }
        s.open.fetch_sub(1, Ordering::AcqRel);
    }
}
impl Line {
    /// false: Das Fenster passt nicht mehr
    fn show(&self, image: u32, wait: vk::Semaphore) -> bool {
        let (wait, chain, index) = ([wait], [self.raw], [image]);
        let info = vk::PresentInfoKHR::default().wait_semaphores(&wait).swapchains(&chain).image_indices(&index);
        let _s = self.lock.lock();
        let shared = self.gpu.side.as_ref().is_some_and(|s| s.shared);
        let _q = if shared { self.gpu.queue_lock.lock() } else { self.gpu.side_lock.lock() };
        matches!(unsafe { self.loader.queue_present(self.queue, &info) }, Ok(false))
    }
}

/// Der Abstand, in dem die Karte zuletzt fertig wurde
#[derive(Default)]
struct Beat {
    last: Option<Instant>,
    /// Geglättet, in Sekunden
    mean: f32,
}
impl Beat {
    fn half(&mut self, now: Instant) -> Duration {
        let gap = self.last.replace(now).map_or(0.0, |l| (now - l).as_secs_f32());
        if gap > 0.1 {
            // Pause oder Ladezeit: kein Takt, aus dem sich etwas schließen ließe
            self.mean = 0.0;
        } else {
            self.mean = if self.mean == 0.0 { gap } else { self.mean + (gap - self.mean) * 0.2 };
        }
        // Lieber etwas früh: Zu spät schöbe jedes folgende Bild hinaus
        Duration::from_secs_f32(self.mean.min(gap.max(self.mean * 0.7)) * 0.48)
    }
}
/// Auf Bruchteile einer Millisekunde genau: Der Schlaf des Betriebssystems allein ist zu grob
fn sleep_until(t: Instant) {
    let rest = |t: Instant| t.saturating_duration_since(Instant::now());
    if let Some(d) = rest(t).checked_sub(Duration::from_micros(700)) {
        std::thread::sleep(d);
    }
    while !rest(t).is_zero() {
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn second_frame_comes_halfway() {
        let (mut b, t) = (Beat::default(), Instant::now());
        assert!(b.half(t).is_zero());
        let ms = |b: &mut Beat, m: u64| b.half(t + Duration::from_millis(m)).as_secs_f32() * 1000.0;
        for k in 1..20 {
            assert!((ms(&mut b, k * 20) - 9.6).abs() < 0.1);
        }
        // Eine Ladepause bringt den Takt nicht durcheinander
        assert_eq!(ms(&mut b, 2000), 0.0);
        assert!((ms(&mut b, 2020) - 9.6).abs() < 0.1);
    }
}
