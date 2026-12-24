//! Nachladen neben dem laufenden Spiel: eigener Befehlspuffer und fester Zwischenspeicher für einen Hintergrund-Thread.
//! Mit `calm` geht je gezeichnetem Bild nur ein Stück auf die Karte, damit kein Bild darauf warten muss.
use super::{Buffer, Gpu, Image, ImageDesc, Use};
use crate::cmd::{ANY, SIDE, transition_on};
use anyhow::Result;
use ash::vk;
use gpu_allocator::MemoryLocation;
use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

/// Größtes Stück, das auf einmal kopiert wird
const PIECE: usize = 8 << 20;

pub struct Loader {
    pub gpu: Arc<Gpu>,
    /// Zwischen zwei Stücken ein Bild abwarten
    pub calm: bool,
    /// Was gerade geladen wird, für die Suche nach Rucklern
    pub what: String,
    pool: vk::CommandPool,
    cmd: vk::CommandBuffer,
    fence: vk::Fence,
    /// Entsteht mit dem ersten Stück
    staging: Option<Buffer>,
}
// Der Zwischenspeicher gehört nur diesem Loader, und der gehört immer nur einem Thread
unsafe impl Send for Loader {}

/// Ein Stück eines Bildes: Mip, erste Zeile, Zeilen, Bereich in den Daten
struct Strip {
    mip: u32,
    y: u32,
    rows: u32,
    from: usize,
    len: usize,
}

impl Loader {
    pub fn new(gpu: &Arc<Gpu>) -> Result<Self> {
        let d = &gpu.dev;
        unsafe {
            let pool = d.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(gpu.load_side().map_or(gpu.family, |s| s.family))
                    .flags(vk::CommandPoolCreateFlags::TRANSIENT),
                None,
            )?;
            let cmd = d.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1),
            )?[0];
            let fence = d.create_fence(&Default::default(), None)?;
            Ok(Self { gpu: gpu.clone(), calm: false, what: String::new(), pool, cmd, fence, staging: None })
        }
    }

    /// Zwischenspeicher anlegen, falls er gerade fehlt
    fn unpack(&mut self) -> Result<()> {
        if self.staging.is_none() {
            self.staging = Some(self.gpu.buffer("loader staging", PIECE as u64, MemoryLocation::CpuToGpu)?);
        }
        Ok(())
    }
    /// Länger nichts zu tun: den Zwischenspeicher zurückgeben. Alles Kopierte ist längst angekommen
    pub fn rest(&mut self) {
        self.staging.take().into_iter().for_each(|b| self.gpu.destroy_buffer(b));
    }
    /// GPU-Buffer mit Startinhalt.
    pub fn buffer(&mut self, name: &str, data: &[u8]) -> Result<Buffer> {
        self.unpack()?;
        let b = self.gpu.gpu_buffer(name, data.len() as u64)?;
        for (k, c) in data.chunks(PIECE).enumerate() {
            let src = self.stage(c);
            let r = vk::BufferCopy { src_offset: 0, dst_offset: (k * PIECE) as u64, size: c.len() as u64 };
            self.run(|d, cmd| unsafe { d.cmd_copy_buffer(cmd, src, b.raw, &[r]) })?;
        }
        Ok(b)
    }
    /// Mehrere Stücke an ihre Plätze in einem Buffer, möglichst alle auf einmal. Keines darf größer als 8 MB sein
    pub fn fill(&mut self, parts: &[(vk::Buffer, u64, &[u8])]) -> Result<()> {
        self.unpack()?;
        let mut rest = parts;
        while !rest.is_empty() {
            let (mut n, mut at) = (0, 0);
            let mut all = vec![];
            while n < rest.len() && at + rest[n].2.len() <= PIECE {
                let (b, to, d) = rest[n];
                self.put(at, d);
                all.push((b, vk::BufferCopy { src_offset: at as u64, dst_offset: to, size: d.len() as u64 }));
                at += d.len().next_multiple_of(16);
                n += 1;
            }
            anyhow::ensure!(n > 0, "a piece of {} bytes is too large", rest[0].2.len());
            let src = self.staging.as_ref().unwrap().raw;
            self.run(|d, c| all.iter().for_each(|(b, r)| unsafe { d.cmd_copy_buffer(c, src, *b, &[*r]) }))?;
            rest = &rest[n..];
        }
        Ok(())
    }
    /// Mehrere Buffer mit Startinhalt. Kleine reisen zusammen
    pub fn buffers(&mut self, name: &str, all: &[&[u8]]) -> Result<Vec<Buffer>> {
        self.unpack()?;
        let mut out = Vec::with_capacity(all.len());
        let mut rest = all;
        while !rest.is_empty() {
            let (mut n, mut sum) = (0, 0);
            while n < rest.len() && sum + rest[n].len() <= PIECE {
                sum += rest[n].len().next_multiple_of(16);
                n += 1;
            }
            if n == 0 {
                out.push(self.buffer(name, rest[0])?);
                rest = &rest[1..];
                continue;
            }
            let (now, later) = rest.split_at(n);
            let mut at = 0;
            let mut copies = vec![];
            for d in now {
                self.put(at, d);
                let b = self.gpu.gpu_buffer(name, d.len() as u64)?;
                copies.push((b.raw, vk::BufferCopy { src_offset: at as u64, dst_offset: 0, size: d.len() as u64 }));
                out.push(b);
                at += d.len().next_multiple_of(16);
            }
            let src = self.staging.as_ref().unwrap().raw;
            self.run(|d, c| unsafe { copies.iter().for_each(|(b, r)| d.cmd_copy_buffer(c, src, *b, &[*r])) })?;
            rest = later;
        }
        Ok(out)
    }
    /// Sofort freigeben: nur, was kein Bild je sah
    pub fn free(&self, b: Buffer) {
        self.gpu.free_buffer(b);
    }
    /// Fertiges Bild. `offsets`: Beginn jeder Mip-Stufe in den Daten
    pub fn image(&mut self, d: &ImageDesc, data: &[u8], offsets: &[u64]) -> Result<Image> {
        self.unpack()?;
        let img = self.gpu.image(d)?;
        let all = strips(&img, data.len(), offsets);
        let mut rest = &all[..];
        while !rest.is_empty() {
            // Kleine Stufen reisen zusammen
            let (mut n, mut sum) = (0, 0);
            while n < rest.len() && (n == 0 || sum + rest[n].len <= PIECE) {
                sum += rest[n].len.next_multiple_of(16);
                n += 1;
            }
            let (now, later) = rest.split_at(n);
            let mut at = 0;
            let regions: Vec<_> = now
                .iter()
                .map(|s| {
                    self.put(at, &data[s.from..s.from + s.len]);
                    let r = s.region(&img, at);
                    at += s.len.next_multiple_of(16);
                    r
                })
                .collect();
            let src = self.staging.as_ref().unwrap().raw;
            let can = if self.gpu.load_side().is_some() { SIDE } else { ANY };
            let (first, last) = (rest.len() == all.len(), later.is_empty());
            self.run(|d, c| unsafe {
                if first {
                    transition_on(d, c, &img, Use::CopyDst, can);
                }
                d.cmd_copy_buffer_to_image(c, src, img.raw, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &regions);
                if last {
                    transition_on(d, c, &img, Use::Sampled, can);
                }
            })?;
            rest = later;
        }
        Ok(img)
    }
    /// Befehle abschicken, warten, und danach dem Spiel ein Bild lang die Karte lassen.
    pub fn run(&self, f: impl FnOnce(&ash::Device, vk::CommandBuffer)) -> Result<()> {
        let d = &self.gpu.dev;
        let before = self.gpu.frame.load(Ordering::Relaxed);
        let begin = Instant::now();
        unsafe {
            d.reset_command_pool(self.pool, vk::CommandPoolResetFlags::empty())?;
            let once = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            d.begin_command_buffer(self.cmd, &once)?;
            f(d, self.cmd);
            let mb = [vk::MemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)];
            d.cmd_pipeline_barrier2(self.cmd, &vk::DependencyInfo::default().memory_barriers(&mb));
            d.end_command_buffer(self.cmd)?;
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(self.cmd)];
            let sent = {
                let _q = self.gpu.queue_lock.lock();
                let info = vk::SubmitInfo2::default().command_buffer_infos(&ci);
                match self.gpu.load_side() {
                    Some(o) => {
                        let n = o.send();
                        let tell = [vk::SemaphoreSubmitInfo::default()
                            .semaphore(o.loaded)
                            .value(n)
                            .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)];
                        d.queue_submit2(o.load, &[info.signal_semaphore_infos(&tell)], self.fence)?;
                        n
                    }
                    None => {
                        d.queue_submit2(self.gpu.queue, &[info], self.fence)?;
                        0
                    }
                }
            };
            let t = Instant::now();
            self.gpu.told(d.wait_for_fences(&[self.fence], true, u64::MAX))?;
            skald_work::lanes::note_since("wait for the copy", t);
            d.reset_fences(&[self.fence])?;
            self.gpu.load_side().iter().for_each(|o| o.arrived(sent));
        }
        crate::mark("copying to the graphics card", self.what.as_str(), begin, 0);
        // Zeichnet gerade niemand, geht es bald weiter
        let t = Instant::now();
        while self.calm && self.gpu.frame.load(Ordering::Relaxed) == before && t.elapsed() < Duration::from_millis(12) {
            std::thread::sleep(Duration::from_micros(500));
        }
        Ok(())
    }
    fn stage(&mut self, c: &[u8]) -> vk::Buffer {
        self.put(0, c);
        self.staging.as_ref().unwrap().raw
    }
    fn put(&mut self, at: usize, c: &[u8]) {
        self.staging.as_mut().unwrap().mapped()[at..at + c.len()].copy_from_slice(c);
    }
}
impl Drop for Loader {
    fn drop(&mut self) {
        unsafe {
            self.gpu.dev.destroy_fence(self.fence, None);
            self.gpu.dev.destroy_command_pool(self.pool, None);
        }
        self.rest();
    }
}

/// Alle Stufen in Streifen zerlegen, von denen jeder in den Zwischenspeicher passt.
fn strips(img: &Image, total: usize, offsets: &[u64]) -> Vec<Strip> {
    // BC-Formate liegen in Blöcken zu 4×4 Punkten
    let block = if (131..=146).contains(&img.format.as_raw()) { 4 } else { 1 };
    let mut out = vec![];
    for (m, o) in offsets.iter().enumerate() {
        let (from, end) = (*o as usize, offsets.get(m + 1).map_or(total, |o| *o as usize));
        let h = (img.size[1] >> m).max(1);
        let lines = h.div_ceil(block);
        // Kleine Stufen sind auf 16 Bytes aufgefüllt und werden nie geteilt
        if end - from <= PIECE || img.size[2] > 1 {
            out.push(Strip { mip: m as u32, y: 0, rows: h, from, len: end - from });
            continue;
        }
        let row = (end - from) / lines as usize;
        let step = ((PIECE / row) as u32).max(1);
        for y in (0..lines).step_by(step as usize) {
            let n = step.min(lines - y);
            out.push(Strip {
                mip: m as u32,
                y: y * block,
                rows: (n * block).min(h - y * block),
                from: from + y as usize * row,
                len: n as usize * row,
            });
        }
    }
    out
}
impl Strip {
    fn region(&self, img: &Image, at: usize) -> vk::BufferImageCopy {
        vk::BufferImageCopy::default()
            .buffer_offset(at as u64)
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: img.aspect,
                mip_level: self.mip,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_offset(vk::Offset3D { x: 0, y: self.y as i32, z: 0 })
            .image_extent(vk::Extent3D {
                width: (img.size[0] >> self.mip).max(1),
                height: self.rows,
                depth: (img.size[2] >> self.mip).max(1),
            })
    }
}
