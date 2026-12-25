//! Ein Bild beginnen, abschicken, anzeigen und auf seine Fertigstellung warten.
use super::{Cmd, Room, aside::plan};
use crate::{Gpu, Shot, Swapchain};
use anyhow::Result;
use ash::vk;
use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

impl Gpu {
    pub fn begin(self: &Arc<Self>) -> Result<Cmd> {
        let idx = self.begin_frame_data()?;
        let mut f = self.frames[idx].lock();
        let (raw, queries) = (f.lanes.main[0], f.queries);
        let room = Room::new(&mut f.ring).into();
        drop(f);
        self.open(raw, false)?;
        Ok(Cmd {
            gpu: self.clone(),
            raw,
            due: Default::default(),
            idx,
            queries,
            next_query: 0,
            room,
            more: Default::default(),
            scopes: vec![],
            parts: vec![],
            parts_main: 1,
            sides: 0,
            joined: 0,
            on_side: false,
            sent: Default::default(),
        })
    }

    /// Schickt den Frame ab. Mit Swapchain wird danach angezeigt, bei zweien nacheinander im gleichen Abstand.
    /// Rückgabe: Fenster muss neu angelegt werden.
    pub fn submit(&self, mut cmd: Cmd, present: Option<(&Swapchain, &[Shot])>) -> Result<bool> {
        // Das Bild ist erst fertig, wenn auch alles nebenher fertig ist
        cmd.join()?;
        cmd.to_cpu();
        cmd.cut(false)?;
        let value = self.submitted.fetch_add(1, Ordering::Relaxed) + 1;
        {
            let mut f = self.frames[cmd.idx].lock();
            f.value = value;
            f.scopes = std::mem::take(&mut cmd.scopes);
            f.more.truncate(cmd.more.get());
        }
        let all = vk::PipelineStageFlags2::ALL_COMMANDS;
        let to = |s, v, stage| vk::SemaphoreSubmitInfo::default().semaphore(s).value(v).stage_mask(stage);
        let base = self.side.as_ref().map_or(0, |s| s.count.fetch_add(cmd.sides as u64, Ordering::Relaxed));
        let sends = plan(&cmd.parts.iter().map(|p| (p.side, p.after)).collect::<Vec<_>>(), base);
        // Ab hier rechnet niemand mehr: Eine volle Karte oder ein anderes Programm hält Treiber und Anzeige auf
        let t = Instant::now();
        let dry = self.is_done(value - 1);
        let (_q, held_up) = match self.queue_lock.try_lock() {
            Some(q) => (q, Duration::ZERO),
            None => {
                let begin = Instant::now();
                (self.queue_lock.lock(), begin.elapsed())
            }
        };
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
                for (sc, x) in present.iter().flat_map(|(sc, shots)| shots.iter().map(move |x| (sc, x))) {
                    use vk::PipelineStageFlags2 as S;
                    waits.push(to(x.sem, 0, S::ALL_TRANSFER | S::COLOR_ATTACHMENT_OUTPUT));
                    signals.push(to(sc.done[x.image as usize], 0, all));
                }
            }
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(cmd.parts[s.part].raw)];
            let info = vk::SubmitInfo2::default()
                .command_buffer_infos(&ci)
                .wait_semaphore_infos(&waits)
                .signal_semaphore_infos(&signals);
            let queue = self.side.as_ref().filter(|_| s.side).map_or(self.queue, |o| o.queue);
            self.told(unsafe { self.dev.queue_submit2(queue, &[info], vk::Fence::null()) })?;
        }
        self.rest.sent(dry, held_up);
        cmd.sent.store(true, Ordering::Relaxed);
        self.frame.fetch_add(1, Ordering::Relaxed);
        let stale = match present {
            Some((sc, shots)) => match &sc.pacer {
                Some(p) => Ok(p.send(shots.iter().map(|s| (s.image, sc.done[s.image as usize])).collect(), value)),
                None => shots.iter().try_fold(false, |stale, s| Ok(self.present(sc, s.image)? | stale)),
            },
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
        let _s = sc.lock.lock();
        match unsafe { sc.loader.queue_present(self.queue, &info) } {
            Ok(stale) => Ok(stale),
            // Eine verlorene Fläche ersetzt `Swapchain::resize`
            Err(
                vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::SUBOPTIMAL_KHR | vk::Result::ERROR_SURFACE_LOST_KHR,
            ) => Ok(true),
            Err(e) => self.told(Err(e)),
        }
    }
    /// Blockiert, bis alles bisher Abgeschickte fertig ist.
    pub fn wait_submitted(&self) -> Result<()> {
        self.wait_for(self.newest())
    }
    /// Wartet auf eine Sendung, siehe [`Self::newest`]
    pub fn wait_for(&self, value: u64) -> Result<()> {
        let (sems, values) = ([self.timeline], [value]);
        let info = vk::SemaphoreWaitInfo::default().semaphores(&sems).values(&values);
        self.told(unsafe { self.dev.wait_semaphores(&info, u64::MAX) })
    }
    pub fn frame_index(&self) -> u64 {
        self.frame.load(Ordering::Relaxed)
    }
}
