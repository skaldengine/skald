//! Ein Bild beginnen, abschicken, anzeigen und auf seine Fertigstellung warten.
use super::{Cmd, aside::plan};
use crate::{Gpu, Swapchain};
use anyhow::Result;
use ash::vk;
use std::{
    sync::{Arc, atomic::Ordering},
    time::Instant,
};

impl Gpu {
    pub fn begin(self: &Arc<Self>) -> Result<Cmd> {
        let idx = self.begin_frame_data()?;
        let mut f = self.frames[idx].lock();
        let (raw, queries) = (f.lanes.main[0], f.queries);
        let ring = (f.ring.addr, f.ring.mapped().as_mut_ptr(), f.ring.size);
        drop(f);
        self.open(raw, false)?;
        Ok(Cmd {
            gpu: self.clone(),
            raw,
            idx,
            queries,
            next_query: 0,
            ring,
            scopes: vec![],
            parts: vec![],
            parts_main: 1,
            sides: 0,
            joined: 0,
            on_side: false,
        })
    }

    /// Schickt den Frame ab. Mit Swapchain wird danach angezeigt. Rückgabe: Fenster muss neu angelegt werden.
    pub fn submit(&self, mut cmd: Cmd, present: Option<(&Swapchain, u32)>) -> Result<bool> {
        // Das Bild ist erst fertig, wenn auch alles nebenher fertig ist
        cmd.join()?;
        cmd.cut(false)?;
        let value = self.submitted.fetch_add(1, Ordering::Relaxed) + 1;
        let acquire = {
            let mut f = self.frames[cmd.idx].lock();
            f.value = value;
            f.scopes = std::mem::take(&mut cmd.scopes);
            f.acquire
        };
        let all = vk::PipelineStageFlags2::ALL_COMMANDS;
        let to = |s, v, stage| vk::SemaphoreSubmitInfo::default().semaphore(s).value(v).stage_mask(stage);
        let base = self.side.as_ref().map_or(0, |s| s.count.fetch_add(cmd.sides as u64, Ordering::Relaxed));
        let sends = plan(&cmd.parts.iter().map(|p| (p.side, p.after)).collect::<Vec<_>>(), base);
        // Ab hier rechnet niemand mehr: Eine volle Karte oder ein anderes Programm hält Treiber und Anzeige auf
        let t = Instant::now();
        let _q = self.queue_lock.lock();
        for (k, s) in sends.iter().enumerate() {
            let (mut waits, mut signals) = (vec![], vec![]);
            if let Some(o) = &self.side {
                let (wait, tell) = if s.side { (o.fore, o.back) } else { (o.back, o.fore) };
                waits.extend((s.wait > 0).then(|| to(wait, s.wait, all)));
                waits.extend((k == 0 && o.here() > 0).then(|| to(o.loaded, o.here(), all)));
                signals.extend((s.tell > 0).then(|| to(tell, s.tell, all)));
            }
            if k + 1 == sends.len() {
                signals.push(to(self.timeline, value, all));
                if let Some((sc, i)) = present {
                    use vk::PipelineStageFlags2 as S;
                    waits.push(to(acquire, 0, S::ALL_TRANSFER | S::COLOR_ATTACHMENT_OUTPUT));
                    signals.push(to(sc.done[i as usize], 0, all));
                }
            }
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(cmd.parts[s.part].raw)];
            let info = vk::SubmitInfo2::default()
                .command_buffer_infos(&ci)
                .wait_semaphore_infos(&waits)
                .signal_semaphore_infos(&signals);
            let queue = self.side.as_ref().filter(|_| s.side).map_or(self.queue, |o| o.queue);
            unsafe { self.dev.queue_submit2(queue, &[info], vk::Fence::null())? };
        }
        self.frame.fetch_add(1, Ordering::Relaxed);
        let stale = match present {
            Some((sc, i)) => self.present(sc, i),
            None => Ok(false),
        };
        self.waited.fetch_add(t.elapsed().as_micros() as u64, Ordering::Relaxed);
        stale
    }
    /// Nummer der letzten Sendung und ob die Karte mit einer schon fertig ist
    pub fn newest(&self) -> u64 {
        self.submitted.load(Ordering::Relaxed)
    }
    pub fn is_done(&self, value: u64) -> bool {
        unsafe { self.dev.get_semaphore_counter_value(self.timeline) }.is_ok_and(|v| v >= value)
    }
    /// Fensterbild anzeigen. Der Aufrufer hält die Warteschlange. Rückgabe: Fenster muss neu angelegt werden.
    fn present(&self, sc: &Swapchain, i: u32) -> Result<bool> {
        let (wait, chain, index) = ([sc.done[i as usize]], [sc.raw], [i]);
        let info = vk::PresentInfoKHR::default().wait_semaphores(&wait).swapchains(&chain).image_indices(&index);
        match unsafe { sc.loader.queue_present(self.queue, &info) } {
            Ok(stale) => Ok(stale),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::SUBOPTIMAL_KHR) => Ok(true),
            Err(e) => Err(e.into()),
        }
    }
    /// Blockiert, bis alles bisher Abgeschickte fertig ist.
    pub fn wait_submitted(&self) -> Result<()> {
        let v = self.submitted.load(Ordering::Relaxed);
        unsafe {
            Ok(self.dev.wait_semaphores(
                &vk::SemaphoreWaitInfo::default().semaphores(&[self.timeline]).values(&[v]),
                u64::MAX,
            )?)
        }
    }
    pub fn frame_index(&self) -> u64 {
        self.frame.load(Ordering::Relaxed)
    }
}
