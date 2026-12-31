use super::{
    cmd::slice,
    reach::Shader,
    state::{Commands, State, fresh, raw, state},
    strict::{self, Surface},
};
use skald_gpu::vk::{self, Handle};
use std::ffi::c_void;

pub(super) unsafe extern "system" fn gone<T: Handle>(_: vk::Device, h: T, _: *const vk::AllocationCallbacks<'_>) {
    let (id, mut s) = (raw(h), state());
    if let Some(at) = s.buffers.get(&id).map(|b| b.addr)
        && s.spots.get(&at) == Some(&id)
    {
        s.spots.remove(&at);
    }
    if s.quiet {
        s.forget(id);
    } else {
        s.dead.insert(id);
    }
}

macro_rules! makes {
    ($($name:ident: $info:ident => $what:ident),* $(,)?) => {
        $(pub(super) unsafe extern "system" fn $name(
            _: vk::Device,
            _: *const vk::$info<'_>,
            _: *const vk::AllocationCallbacks<'_>,
            out: *mut vk::$what,
        ) -> vk::Result {
            unsafe { *out = vk::$what::from_raw(fresh()) };
            vk::Result::SUCCESS
        })*
    };
}
makes!(
    semaphore: SemaphoreCreateInfo => Semaphore,
    fence: FenceCreateInfo => Fence,
    command_pool: CommandPoolCreateInfo => CommandPool,
    descriptor_pool: DescriptorPoolCreateInfo => DescriptorPool,
    set_layout: DescriptorSetLayoutCreateInfo => DescriptorSetLayout,
    pipeline_layout: PipelineLayoutCreateInfo => PipelineLayout,
    pipeline_cache: PipelineCacheCreateInfo => PipelineCache,
    sampler: SamplerCreateInfo => Sampler,
);

pub(super) unsafe extern "system" fn module(
    d: vk::Device,
    info: *const vk::ShaderModuleCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::ShaderModule,
) -> vk::Result {
    let words = unsafe { std::slice::from_raw_parts((*info).p_code, (*info).code_size / 4) };
    let id = fresh();
    let real = Shader::read(words);
    let text = || String::from_utf8_lossy(&bytemuck::cast_slice(words)[4..]).trim_end_matches('\0').to_string();
    unsafe { *out = vk::ShaderModule::from_raw(id) };
    let mut s = state();
    if s.is_of_before(d) {
        return vk::Result::SUCCESS;
    }
    s.modules.insert(id, real.as_ref().map_or_else(text, |r| r.name.clone()));
    if let Some(r) = real.as_ref().filter(|r| r.is_deadly) {
        let why = "moves a pointer, casts it and then reads a field, which kills the compiler of Intel's driver";
        s.fault(vk::CommandBuffer::null(), format!("{} {why}. Read the array itself, see drivers.md", r.name));
    }
    real.into_iter().for_each(|r| drop(s.read.insert(id, r)));
    vk::Result::SUCCESS
}
pub(super) unsafe fn chained<'a, T: vk::TaggedStructure>(first: *const c_void) -> Option<&'a T> {
    let mut at = first.cast::<vk::BaseInStructure<'_>>();
    unsafe {
        while !at.is_null() && (*at).s_type != T::STRUCTURE_TYPE {
            at = (*at).p_next;
        }
        at.cast::<T>().as_ref()
    }
}
fn pipe(d: vk::Device, stages: &[vk::PipelineShaderStageCreateInfo<'_>], how: vk::PipelineCreateFlags) -> vk::Pipeline {
    let (id, mut s) = (fresh(), state());
    if s.is_of_before(d) {
        return vk::Pipeline::from_raw(id);
    }
    let names: Vec<_> = stages.iter().map(|i| s.modules[&raw(i.module)].clone()).collect();
    let read: Vec<_> = stages.iter().filter_map(|i| s.read.get(&raw(i.module)).cloned()).collect();
    if !read.is_empty() {
        s.shaders.insert(id, read);
    }
    let name = names.join(" + ");
    if s.dies.is_some_and(|d| name.rsplit(':').next() == Some(d)) {
        s.dies = None;
        skald_gpu::remember_death(true);
    }
    if how.contains(vk::PipelineCreateFlags::DISABLE_OPTIMIZATION) {
        s.slow.insert(name.clone());
    }
    s.pipes.insert(id, name);
    vk::Pipeline::from_raw(id)
}
pub(super) struct Hold;
impl Hold {
    pub fn all_but(what: &'static str) -> Self {
        state().held = Some(what);
        Self
    }
}
impl Drop for Hold {
    fn drop(&mut self) {
        state().held = None;
    }
}
fn wait_beside(stage: &vk::PipelineShaderStageCreateInfo<'_>) {
    let is_held = |s: &State| s.held.is_some_and(|w| s.modules.get(&raw(stage.module)).is_some_and(|n| !n.contains(w)));
    if std::thread::current().name() != Some("shader") || !is_held(&state()) {
        return;
    }
    state().holds += 1;
    while is_held(&state()) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    state().holds -= 1;
}
pub(super) unsafe extern "system" fn compute(
    d: vk::Device,
    _: vk::PipelineCache,
    count: u32,
    infos: *const vk::ComputePipelineCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Pipeline,
) -> vk::Result {
    unsafe {
        for (k, i) in slice(infos, count).iter().enumerate() {
            wait_beside(&i.stage);
            *out.add(k) = pipe(d, &[i.stage], i.flags);
        }
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn graphics(
    d: vk::Device,
    _: vk::PipelineCache,
    count: u32,
    infos: *const vk::GraphicsPipelineCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Pipeline,
) -> vk::Result {
    unsafe {
        for (k, i) in slice(infos, count).iter().enumerate() {
            let new = pipe(d, slice(i.p_stages, i.stage_count), i.flags);
            let on = chained::<vk::PipelineRenderingCreateInfo<'_>>(i.p_next).map(|r| Surface {
                colors: slice(r.p_color_attachment_formats, r.color_attachment_count).into(),
                depth: r.depth_attachment_format,
            });
            state().surfaces.insert(raw(new), on.unwrap_or_default());
            *out.add(k) = new;
        }
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn queries(
    _: vk::Device,
    info: *const vk::QueryPoolCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::QueryPool,
) -> vk::Result {
    let id = fresh();
    unsafe {
        state().sizes.insert(id, (*info).query_type != vk::QueryType::TIMESTAMP);
        *out = vk::QueryPool::from_raw(id);
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn sets(
    _: vk::Device,
    info: *const vk::DescriptorSetAllocateInfo<'_>,
    out: *mut vk::DescriptorSet,
) -> vk::Result {
    unsafe { (0..(*info).descriptor_set_count as usize).for_each(|k| *out.add(k) = Handle::from_raw(fresh())) };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn update_sets(
    _: vk::Device,
    count: u32,
    all: *const vk::WriteDescriptorSet<'_>,
    _: u32,
    _: *const vk::CopyDescriptorSet<'_>,
) {
    unsafe { slice(all, count) }.iter().for_each(strict::shows);
}
pub(super) unsafe extern "system" fn commands(
    _: vk::Device,
    info: *const vk::CommandBufferAllocateInfo<'_>,
    out: *mut vk::CommandBuffer,
) -> vk::Result {
    let mut s = state();
    for k in 0..unsafe { (*info).command_buffer_count } as usize {
        let id = fresh();
        s.commands.insert(id, Commands::default());
        unsafe { *out.add(k) = vk::CommandBuffer::from_raw(id) };
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn free_commands(
    _: vk::Device,
    _: vk::CommandPool,
    count: u32,
    all: *const vk::CommandBuffer,
) {
    let mut s = state();
    for c in unsafe { slice(all, count) } {
        s.commands.remove(&raw(*c));
    }
}
pub(super) unsafe extern "system" fn merge(
    _: vk::Device,
    _: vk::PipelineCache,
    _: u32,
    _: *const vk::PipelineCache,
) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn cache_data(
    _: vk::Device,
    _: vk::PipelineCache,
    size: *mut usize,
    _: *mut c_void,
) -> vk::Result {
    unsafe { *size = 0 };
    vk::Result::SUCCESS
}

#[test]
fn what_is_still_made_for_a_renderer_of_before_does_not_count_for_the_next_one() -> anyhow::Result<()> {
    use super::{shaders, stage::Stage};
    let first = Stage::new()?;
    let old = first.r.gpu.clone();
    drop(first);
    let next = Stage::new()?;
    let count = || state().pipes.len();
    let make = |gpu| -> anyhow::Result<usize> {
        let before = count();
        let mut pl = skald_gpu::Pipelines::new(gpu, shaders()?)?;
        let late = pl.compute("rt.slang", "lighting");
        pl.refresh()?;
        anyhow::ensure!(pl.made(late));
        let new = count() - before;
        Ok(new)
    };
    assert_eq!([make(&old)?, make(&next.r.gpu)?], [0, 1]);
    Ok(())
}
