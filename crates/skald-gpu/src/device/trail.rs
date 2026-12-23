//! Spur für die Fehlersuche: Die Karte schreibt vor jedem Schritt seine Nummer auf. Steigt sie aus, ist der Schuldige
//! bekannt. Nur mit Prüfschicht, denn dafür laufen alle Schritte streng nacheinander.
use super::{Buffer, Gpu};
use anyhow::{Result, anyhow};
use ash::vk;
use gpu_allocator::MemoryLocation;
use parking_lot::Mutex;
use std::collections::{HashMap, VecDeque};

/// So viele Schritte zurück sind die Namen noch bekannt
const KEEP: usize = 8192;

pub(crate) struct Trail {
    at: Buffer,
    steps: Mutex<(u32, VecDeque<(u32, String)>)>,
    pipes: Mutex<HashMap<vk::Pipeline, &'static str>>,
}

impl Gpu {
    pub(super) fn lay_trail(&mut self) -> Result<()> {
        let at = self.buffer("trail", 16, MemoryLocation::GpuToCpu)?;
        self.trail = Some(Trail { at, steps: Default::default(), pipes: Default::default() });
        Ok(())
    }
    pub(crate) fn name_pipe(&self, p: vk::Pipeline, name: &'static str) {
        if let Some(t) = &self.trail {
            t.pipes.lock().insert(p, name);
        }
    }
    pub(crate) fn step_pipe(&self, c: vk::CommandBuffer, p: vk::Pipeline) {
        if let Some(t) = &self.trail {
            let name = t.pipes.lock().get(&p).copied().unwrap_or("?");
            self.step(c, name);
        }
    }
    /// Ab hier läuft `name`
    pub(crate) fn step(&self, c: vk::CommandBuffer, name: &str) {
        let Some(t) = &self.trail else { return };
        let mut s = t.steps.lock();
        s.0 += 1;
        let n = s.0;
        s.1.push_back((n, name.to_string()));
        if s.1.len() > KEEP {
            s.1.pop_front();
        }
        let all = [vk::MemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)];
        let all = vk::DependencyInfo::default().memory_barriers(&all);
        unsafe {
            self.dev.cmd_pipeline_barrier2(c, &all);
            self.dev.cmd_fill_buffer(c, t.at.raw, 0, 4, n);
            self.dev.cmd_pipeline_barrier2(c, &all);
        }
    }
    /// Fehler der Karte in Worten
    pub(crate) fn told<T>(&self, r: Result<T, vk::Result>) -> Result<T> {
        r.map_err(|e| {
            if e != vk::Result::ERROR_DEVICE_LOST {
                return e.into();
            }
            let Some(t) = &self.trail else {
                return anyhow!("The graphics card stopped working. Run it again with --validate to see in which step");
            };
            let n = u32::from_le_bytes(t.at.read()[..4].try_into().unwrap());
            let s = t.steps.lock();
            let last: Vec<_> =
                s.1.iter().filter(|x| x.0 <= n && x.0 + 4 > n).map(|x| format!("{} ({})", x.1, x.0)).collect();
            anyhow!("The graphics card stopped working in step {n} of {}: {}", s.0, last.join(", "))
        })
    }
}
