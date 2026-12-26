use super::{
    card::QUEUES,
    cmd::slice,
    state::{Line, State, raw, stamp, state},
};
use skald_gpu::vk;
use std::{
    ffi::c_void,
    hash::{DefaultHasher, Hash, Hasher},
};

const FRAME_QUERIES: u32 = 256;
const COMPACTED: u64 = 4096;

pub(super) unsafe extern "system" fn begin(
    c: vk::CommandBuffer,
    _: *const vk::CommandBufferBeginInfo<'_>,
) -> vk::Result {
    state().commands.insert(raw(c), Default::default());
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn end(_: vk::CommandBuffer) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn reset_commands(
    _: vk::Device,
    _: vk::CommandPool,
    _: vk::CommandPoolResetFlags,
) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn reset_queries(_: vk::Device, _: vk::QueryPool, _: u32, count: u32) {
    let gpu = state().gpu.clone();
    if let Some(gpu) = gpu.upgrade().filter(|_| count == FRAME_QUERIES) {
        let before = gpu.timings.lock().clone();
        state().begin(before);
    }
}
pub(super) unsafe extern "system" fn query_results(
    _: vk::Device,
    pool: vk::QueryPool,
    first: u32,
    count: u32,
    _: usize,
    out: *mut c_void,
    _: u64,
    _: vk::QueryResultFlags,
) -> vk::Result {
    let (sizes, quiet) = {
        let s = state();
        (s.sizes.get(&raw(pool)).copied().unwrap_or_default(), s.quiet)
    };
    for k in 0..count {
        let v = match (sizes, quiet) {
            (true, _) => COMPACTED,
            (_, true) => 0,
            _ => stamp(first + k),
        };
        unsafe { *out.cast::<u64>().add(k as usize) = v };
    }
    vk::Result::SUCCESS
}

pub(super) fn full() -> Option<std::path::PathBuf> {
    std::env::var_os("SKALD_FRAMES_FULL").map(Into::into)
}
fn memory(s: &State) -> Line {
    let mut all: Vec<_> = s.blocks.values().filter(|b| b.kind == 1).collect();
    all.sort_by_key(|b| b.base);
    let print = |b: &&super::state::Block| {
        let mut h = DefaultHasher::new();
        unsafe { std::slice::from_raw_parts(b.at as *const u8, b.size) }.hash(&mut h);
        format!(" {:016x}", h.finish())
    };
    Line::Fine(format!("memory{}", all.iter().map(print).collect::<String>()))
}
pub(super) unsafe extern "system" fn submit(
    queue: vk::Queue,
    count: u32,
    infos: *const vk::SubmitInfo2<'_>,
    fence: vk::Fence,
) -> vk::Result {
    let (once, side) = (raw(fence) != 0, raw(queue) > QUEUES);
    if once && side {
        return vk::Result::SUCCESS;
    }
    let mut s = state();
    if s.frames.is_empty() {
        return vk::Result::SUCCESS;
    }
    let mut lines = vec![];
    for i in unsafe { slice(infos, count) } {
        for c in unsafe { slice(i.p_command_buffer_infos, i.command_buffer_info_count) } {
            let new = s.commands.get_mut(&raw(c.command_buffer)).map(|c| std::mem::take(&mut c.lines));
            let more = format!(" waits {}, signals {}", i.wait_semaphore_info_count, i.signal_semaphore_info_count);
            if once {
                lines.push(Line::Fine("once".into()));
                lines.extend(new.into_iter().flatten().map(Line::fine));
            } else {
                lines.push(Line::new(if side { "== second queue" } else { "== first queue" }, more));
                lines.extend(new.into_iter().flatten());
            }
        }
    }
    if !once && full().is_some() {
        lines.push(memory(&s));
    }
    s.frames.last_mut().unwrap().lines.extend(lines);
    vk::Result::SUCCESS
}

pub(super) unsafe extern "system" fn reset_fences(_: vk::Device, _: u32, _: *const vk::Fence) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn wait_for_fences(
    _: vk::Device,
    _: u32,
    _: *const vk::Fence,
    _: vk::Bool32,
    _: u64,
) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn wait_for_semaphores(
    _: vk::Device,
    _: *const vk::SemaphoreWaitInfo<'_>,
    _: u64,
) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn counter(_: vk::Device, _: vk::Semaphore, out: *mut u64) -> vk::Result {
    unsafe { *out = u64::MAX / 2 };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn idle(_: vk::Device) -> vk::Result {
    vk::Result::SUCCESS
}
