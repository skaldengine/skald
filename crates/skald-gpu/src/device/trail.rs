use super::{Buffer, Gpu};
use anyhow::{Result, anyhow};
use ash::vk;
use gpu_allocator::MemoryLocation;
use parking_lot::Mutex;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

const KEEP: usize = 8192;
static WATCHED: AtomicBool = AtomicBool::new(false);

pub fn watch_steps() {
    WATCHED.store(true, Relaxed);
}
pub(super) fn wanted() -> bool {
    WATCHED.load(Relaxed) || std::env::var_os("SKALD_STEPS").is_some()
}

pub(crate) struct Trail {
    at: Buffer,
    sides: Mutex<HashSet<vk::CommandBuffer>>,
    steps: Mutex<(u32, VecDeque<(u32, String)>)>,
    pipes: Mutex<HashMap<vk::Pipeline, &'static str>>,
}

impl Gpu {
    pub(super) fn lay_trail(&mut self) -> Result<()> {
        let at = self.buffer("trail", 16, MemoryLocation::GpuToCpu)?;
        self.trail =
            Some(Trail { at, sides: Default::default(), steps: Default::default(), pipes: Default::default() });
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
    pub(crate) fn step_side(&self, c: vk::CommandBuffer) {
        if let Some(t) = &self.trail {
            t.sides.lock().insert(c);
        }
    }
    pub(crate) fn step(&self, c: vk::CommandBuffer, name: &str) {
        let lose = self.lose.as_ref().filter(|l| l.meets(name, self.menus() as u8));
        let Some(t) = &self.trail else { return };
        let mut s = t.steps.lock();
        s.0 += 1;
        let n = s.0;
        lose.into_iter().for_each(|l| l.note(n));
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
            self.dev.cmd_fill_buffer(c, t.at.raw, if t.sides.lock().contains(&c) { 4 } else { 0 }, 4, n);
            self.dev.cmd_pipeline_barrier2(c, &all);
        }
    }
    pub(crate) fn told<T>(&self, r: Result<T, vk::Result>) -> Result<T> {
        let lose = self.lose.as_ref().and_then(|l| l.done());
        let r = if lose.is_some() { Err(vk::Result::ERROR_DEVICE_LOST) } else { r };
        r.map_err(|e| {
            if e != vk::Result::ERROR_DEVICE_LOST {
                return e.into();
            }
            let Some(t) = &self.trail else {
                return anyhow!("The graphics card stopped working. Start it once more: if it happens again, the message then names the step");
            };
            let at: &[u32] = bytemuck::cast_slice(&t.at.read()[..8]);
            let at = lose.map_or([at[0], at[1]], |n| [n, 0]);
            let s = t.steps.lock();
            let last = |n: u32| {
                let near = s.1.iter().filter(|x| x.0 <= n && x.0 + 4 > n);
                near.map(|x| format!("{} ({})", x.1, x.0)).collect::<Vec<_>>().join(", ")
            };
            let beside = if at[1] > 0 { format!(". Beside it ran: {}", last(at[1])) } else { String::new() };
            anyhow!("The graphics card stopped working in step {} of {}: {}{beside}", at[0], s.0, last(at[0]))
        })
    }
}
