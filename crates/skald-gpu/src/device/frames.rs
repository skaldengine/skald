use super::{Buffer, Garbage, Gpu};
use crate::cmd::{Lanes, PartTime, Split};
use anyhow::Result;
use ash::vk;
use gpu_allocator::MemoryLocation;
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

pub const FRAMES: usize = 2;
const RING: u64 = 16 << 20;
const MAX_QUERIES: u32 = 256;
pub const SPARE: Duration = Duration::from_micros(1500);

pub struct FrameData {
    pub(crate) pool: vk::CommandPool,
    pub(crate) lanes: Lanes,
    pub(crate) queries: vk::QueryPool,
    pub(crate) ring: Buffer,
    pub(crate) more: Vec<Buffer>,
    pub(crate) value: u64,
    sent_before: u64,
    pub(crate) scopes: Vec<(String, u32, u32)>,
    pub(crate) splits: Vec<Split>,
    garbage: Vec<Garbage>,
}
struct Timings {
    passes: Vec<(String, f32)>,
    parts: Vec<PartTime>,
    span: f32,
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
            Ok(Self {
                pool,
                lanes,
                queries,
                ring,
                more: vec![],
                value: 0,
                sent_before: 0,
                scopes: vec![],
                splits: vec![],
                garbage: vec![],
            })
        }
    }
    fn timings(&self, gpu: &Gpu) -> Option<Timings> {
        let ends = self.scopes.iter().map(|s| s.2).chain(self.splits.iter().map(|s| s.first + 1));
        let n = ends.max()? + 1;
        let mut t = vec![0u64; n as usize];
        unsafe { gpu.dev.get_query_pool_results(self.queries, 0, &mut t, vk::QueryResultFlags::TYPE_64).ok()? };
        let ms = |a: u32, b: u32| {
            (t[b as usize].saturating_sub(t[a as usize]) as f64 * gpu.limits.timestamp_ns * 1e-6) as f32
        };
        let span = ms(self.scopes.first()?.1, self.scopes.last()?.2);
        let passes = self.scopes.iter().map(|(n, a, b)| (n.clone(), ms(*a, *b))).collect();
        let part = |s: &Split| PartTime { ms: ms(s.first, s.first + 1), ..s.time.clone() };
        Some(Timings { passes, parts: self.splits.iter().map(part).collect(), span })
    }
}

impl Gpu {
    pub fn turn(&self) -> Result<Option<Instant>> {
        let t = Instant::now();
        let v = self.frames[(self.frame.load(Ordering::Relaxed) % FRAMES as u64) as usize].lock().value;
        let info = vk::SemaphoreWaitInfo::default();
        let info = info.semaphores(std::slice::from_ref(&self.timeline));
        self.told(unsafe { self.dev.wait_semaphores(&info.values(&[v]), u64::MAX) })?;
        Ok((t.elapsed() > SPARE / 8).then(Instant::now))
    }
    pub(crate) fn begin_frame_data(&self) -> Result<usize> {
        let idx = (self.frame.load(Ordering::Relaxed) % FRAMES as u64) as usize;
        let mut f = self.frames[idx].lock();
        let t = Instant::now();
        let free = free_after(f.value, f.sent_before);
        unsafe {
            self.told(self.dev.wait_semaphores(
                &vk::SemaphoreWaitInfo::default().semaphores(&[self.timeline]).values(&[free]),
                u64::MAX,
            ))?;
            self.waited.store(t.elapsed().as_micros() as u64, Ordering::Relaxed);
            self.has_waited(t);
            if let Some(t) = f.timings(self) {
                (*self.timings.lock(), *self.parts.lock()) = (t.passes, t.parts);
                self.span.store((t.span * 1000.0) as u64, Ordering::Relaxed);
            }
            f.scopes.clear();
            f.splits.clear();
            self.dev.reset_query_pool(f.queries, 0, MAX_QUERIES);
            self.dev.reset_command_pool(f.pool, vk::CommandPoolResetFlags::empty())?;
            if f.lanes.side_pool != vk::CommandPool::null() {
                self.dev.reset_command_pool(f.lanes.side_pool, vk::CommandPoolResetFlags::empty())?;
            }
        }

        let old = std::mem::take(&mut f.garbage);
        f.garbage = std::mem::take(&mut *self.garbage.lock());
        f.sent_before = self.submitted.load(Ordering::Relaxed);
        drop(f);
        self.collect(old);
        Ok(idx)
    }
    pub fn busy_ms(&self) -> f32 {
        let sum = self.timings.lock().iter().map(|t| t.1).sum::<f32>();
        sum.min(self.span.load(Ordering::Relaxed) as f32 / 1000.0)
    }
}

fn free_after(own: u64, sent_before: u64) -> u64 {
    own.max(sent_before)
}

#[test]
fn garbage_of_a_frame_that_was_never_sent_waits_for_the_one_before() {
    assert_eq!(free_after(6, 7), 7);
    assert_eq!(free_after(8, 7), 8);
}
