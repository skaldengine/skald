//! Was jedes Bild in Arbeit für sich hat: Befehlspuffer, Datenring, Zeitmessung und Weggeworfenes.
use super::{Buffer, Garbage, Gpu, nap};
use crate::cmd::Lanes;
use anyhow::Result;
use ash::vk;
use gpu_allocator::MemoryLocation;
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

pub const FRAMES: usize = 2;
/// Daten eines Bildes. Braucht eines mehr, etwa mit vielen Kameras, behält es weitere Stücke
const RING: u64 = 16 << 20;
const MAX_QUERIES: u32 = 256;
/// So viel früher als nötig ist ein Bild abgeschickt, damit der Karte nie die Arbeit ausgeht
pub const SPARE: Duration = Duration::from_micros(1500);

pub struct FrameData {
    pub(crate) pool: vk::CommandPool,
    pub(crate) lanes: Lanes,
    pub(crate) queries: vk::QueryPool,
    pub(crate) ring: Buffer,
    /// Weitere Stücke, wenn der Ring nicht reicht, siehe `cmd/data.rs`
    pub(crate) more: Vec<Buffer>,
    pub(crate) value: u64,
    pub(crate) scopes: Vec<(String, u32, u32)>,
    garbage: Vec<Garbage>,
}
impl FrameData {
    pub(super) fn new(gpu: &Gpu) -> Result<Self> {
        unsafe {
            let pool = gpu.dev.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(gpu.family)
                    .flags(vk::CommandPoolCreateFlags::TRANSIENT),
                None,
            )?;
            let lanes = Lanes::new(gpu, pool)?;
            let queries = gpu.dev.create_query_pool(
                &vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(MAX_QUERIES),
                None,
            )?;
            gpu.dev.reset_query_pool(queries, 0, MAX_QUERIES);
            let ring = gpu.buffer("frame ring", RING, MemoryLocation::CpuToGpu)?;
            Ok(Self { pool, lanes, queries, ring, more: vec![], value: 0, scopes: vec![], garbage: vec![] })
        }
    }
    /// Zeiten des fertigen Bildes und seine ganze Dauer in Millisekunden. `None`: Die Karte hat keine geliefert.
    fn timings(&self, gpu: &Gpu) -> Option<(Vec<(String, f32)>, f32)> {
        let n = self.scopes.iter().map(|s| s.2 + 1).max()?;
        let mut t = vec![0u64; n as usize];
        unsafe { gpu.dev.get_query_pool_results(self.queries, 0, &mut t, vk::QueryResultFlags::TYPE_64).ok()? };
        let ms = |a: u32, b: u32| {
            (t[b as usize].saturating_sub(t[a as usize]) as f64 * gpu.limits.timestamp_ns * 1e-6) as f32
        };
        // Der erste und der letzte Abschnitt laufen immer auf der Warteschlange zum Zeichnen
        let span = ms(self.scopes.first()?.1, self.scopes.last()?.2);
        Some((self.scopes.iter().map(|(n, a, b)| (n.clone(), ms(*a, *b))).collect(), span))
    }
}

impl Gpu {
    /// Nach dem Abschicken und vor der nächsten Eingabe: warten, bis das nächste Bild anfangen darf. Hängt das Spiel
    /// an der Karte, dann so lange, dass es genau rechtzeitig fertig wird, statt vor der Karte Schlange zu stehen.
    /// `work`: So lange braucht der Prozessor von der Eingabe bis zum Abschicken.
    pub fn rest(&self, work: Duration) -> Result<()> {
        let t = Instant::now();
        if self.turn()?.is_some() {
            self.margin.fine();
            let gpu = Duration::from_secs_f32(self.busy_ms() / 1000.0);
            nap(gpu.saturating_sub(work + self.margin.now()).min(Duration::from_millis(50)));
        } else {
            self.margin.late();
        }
        self.rested.store(t.elapsed().as_micros() as u64, Ordering::Relaxed);
        Ok(())
    }
    /// Nach dem Abschicken warten, bis die Karte mit dem Bild davor fertig ist. Gibt an, wann das war: Gerade dann fängt
    /// sie das letzte an. `None`: Sie wartete schon, das Spiel war langsamer als sie.
    pub fn turn(&self) -> Result<Option<Instant>> {
        let t = Instant::now();
        let v = self.frames[(self.frame.load(Ordering::Relaxed) % FRAMES as u64) as usize].lock().value;
        let info = vk::SemaphoreWaitInfo::default();
        let info = info.semaphores(std::slice::from_ref(&self.timeline));
        self.told(unsafe { self.dev.wait_semaphores(&info.values(&[v]), u64::MAX) })?;
        Ok((t.elapsed() > SPARE / 8).then(Instant::now))
    }
    /// Wartet auf den ältesten Frame, räumt auf und liest dessen Zeitmessung.
    pub(crate) fn begin_frame_data(&self) -> Result<usize> {
        let idx = (self.frame.load(Ordering::Relaxed) % FRAMES as u64) as usize;
        let mut f = self.frames[idx].lock();
        let t = Instant::now();
        unsafe {
            self.told(self.dev.wait_semaphores(
                &vk::SemaphoreWaitInfo::default().semaphores(&[self.timeline]).values(&[f.value]),
                u64::MAX,
            ))?;
            self.waited.store(t.elapsed().as_micros() as u64, Ordering::Relaxed);
            if let Some((t, span)) = f.timings(self) {
                *self.timings.lock() = t;
                self.span.store((span * 1000.0) as u64, Ordering::Relaxed);
            }
            f.scopes.clear();
            self.dev.reset_query_pool(f.queries, 0, MAX_QUERIES);
            self.dev.reset_command_pool(f.pool, vk::CommandPoolResetFlags::empty())?;
            if f.lanes.side_pool != vk::CommandPool::null() {
                self.dev.reset_command_pool(f.lanes.side_pool, vk::CommandPoolResetFlags::empty())?;
            }
        }

        let old = std::mem::take(&mut f.garbage);
        // Neuer Müll gehört zu allen bisher abgeschickten Frames und wird erst in FRAMES Runden frei.
        f.garbage = std::mem::take(&mut *self.garbage.lock());
        drop(f);
        self.collect(old);
        Ok(idx)
    }
    /// So lange war die Karte mit dem zuletzt fertigen Bild beschäftigt (ms). Was nebenher lief, zählt nicht doppelt.
    pub fn busy_ms(&self) -> f32 {
        let sum = self.timings.lock().iter().map(|t| t.1).sum::<f32>();
        sum.min(self.span.load(Ordering::Relaxed) as f32 / 1000.0)
    }
}
