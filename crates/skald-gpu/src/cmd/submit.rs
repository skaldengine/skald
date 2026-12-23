//! Ein Bild beginnen, abschicken, anzeigen und auf seine Fertigstellung warten.
use super::Cmd;
use crate::{Gpu, Shot, Swapchain};
use anyhow::Result;
use ash::vk;
use std::sync::{Arc, atomic::Ordering};

impl Gpu {
    pub fn begin(self: &Arc<Self>) -> Result<Cmd> {
        let idx = self.begin_frame_data()?;
        let mut f = self.frames[idx].lock();
        let (raw, queries) = (f.cmd, f.queries);
        let ring = (f.ring.addr, f.ring.mapped().as_mut_ptr(), f.ring.size);
        drop(f);
        unsafe {
            self.dev.begin_command_buffer(
                raw,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
        }
        let cmd = Cmd { gpu: self.clone(), raw, idx, queries, next_query: 0, ring, scopes: vec![] };
        cmd.rebind();
        Ok(cmd)
    }

    /// Schickt den Frame ab. Mit Swapchain wird danach angezeigt, bei zweien nacheinander im gleichen Abstand.
    /// Rückgabe: Fenster muss neu angelegt werden.
    pub fn submit(&self, mut cmd: Cmd, present: Option<(&Swapchain, &[Shot])>) -> Result<bool> {
        unsafe {
            self.dev.end_command_buffer(cmd.raw)?;
            let mut f = self.frames[cmd.idx].lock();
            let value = self.submitted.fetch_add(1, Ordering::Relaxed) + 1;
            f.value = value;
            f.scopes = std::mem::take(&mut cmd.scopes);
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(cmd.raw)];
            let mut waits = vec![];
            let mut sigs = vec![
                vk::SemaphoreSubmitInfo::default()
                    .semaphore(self.timeline)
                    .value(value)
                    .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS),
            ];
            let shots = present.iter().flat_map(|(sc, s)| s.iter().map(|s| (s.sem, sc.done[s.image as usize])));
            for (free, done) in shots {
                waits.push(vk::SemaphoreSubmitInfo::default().semaphore(free).stage_mask(
                    vk::PipelineStageFlags2::ALL_TRANSFER | vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
                ));
                sigs.push(
                    vk::SemaphoreSubmitInfo::default()
                        .semaphore(done)
                        .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS),
                );
            }
            let _q = self.queue_lock.lock();
            self.dev.queue_submit2(
                self.queue,
                &[vk::SubmitInfo2::default()
                    .command_buffer_infos(&ci)
                    .wait_semaphore_infos(&waits)
                    .signal_semaphore_infos(&sigs)],
                vk::Fence::null(),
            )?;
            self.frame.fetch_add(1, Ordering::Relaxed);
            match present {
                Some((sc, shots)) => match &sc.pacer {
                    Some(p) => Ok(p.send(shots.iter().map(|s| (s.image, sc.done[s.image as usize])).collect(), value)),
                    None => shots.iter().try_fold(false, |stale, s| Ok(self.present(sc, s.image)? | stale)),
                },
                None => Ok(false),
            }
        }
    }
    /// Fensterbild anzeigen. Der Aufrufer hält die Warteschlange. Rückgabe: Fenster muss neu angelegt werden.
    fn present(&self, sc: &Swapchain, i: u32) -> Result<bool> {
        let (wait, chain, index) = ([sc.done[i as usize]], [sc.raw], [i]);
        let info = vk::PresentInfoKHR::default().wait_semaphores(&wait).swapchains(&chain).image_indices(&index);
        let _s = sc.lock.lock();
        match unsafe { sc.loader.queue_present(self.queue, &info) } {
            Ok(stale) => Ok(stale),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::SUBOPTIMAL_KHR) => Ok(true),
            Err(e) => Err(e.into()),
        }
    }
    /// Blockiert, bis alles bisher Abgeschickte fertig ist.
    pub fn wait_submitted(&self) -> Result<()> {
        self.wait_for(self.last_submitted())
    }
    /// Zählerstand des zuletzt Abgeschickten, siehe [`Self::wait_for`]
    pub fn last_submitted(&self) -> u64 {
        self.submitted.load(Ordering::Relaxed)
    }
    pub fn wait_for(&self, value: u64) -> Result<()> {
        let (sems, values) = ([self.timeline], [value]);
        let info = vk::SemaphoreWaitInfo::default().semaphores(&sems).values(&values);
        unsafe { self.dev.wait_semaphores(&info, u64::MAX) }.map_err(Into::into)
    }
    pub fn frame_index(&self) -> u64 {
        self.frame.load(Ordering::Relaxed)
    }
}
