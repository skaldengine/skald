use super::{
    cmd::slice,
    state::{Commands, fresh, raw, state},
};
use skald_gpu::vk::{self, Handle};
use std::ffi::c_void;

pub(super) unsafe extern "system" fn gone<T: Handle>(_: vk::Device, h: T, _: *const vk::AllocationCallbacks<'_>) {
    let mut s = state();
    if s.quiet {
        s.forget(raw(h));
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
    _: vk::Device,
    info: *const vk::ShaderModuleCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::ShaderModule,
) -> vk::Result {
    let code = unsafe { std::slice::from_raw_parts((*info).p_code.cast::<u8>(), (*info).code_size) };
    let name = String::from_utf8_lossy(&code[4..]).trim_end_matches('\0').to_string();
    let id = fresh();
    state().modules.insert(id, name);
    unsafe { *out = vk::ShaderModule::from_raw(id) };
    vk::Result::SUCCESS
}
fn pipe(stages: &[vk::PipelineShaderStageCreateInfo<'_>]) -> vk::Pipeline {
    let (id, mut s) = (fresh(), state());
    let names: Vec<_> = stages.iter().map(|i| s.modules[&raw(i.module)].clone()).collect();
    s.pipes.insert(id, names.join(" + "));
    vk::Pipeline::from_raw(id)
}
pub(super) unsafe extern "system" fn compute(
    _: vk::Device,
    _: vk::PipelineCache,
    count: u32,
    infos: *const vk::ComputePipelineCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Pipeline,
) -> vk::Result {
    unsafe {
        for (k, i) in slice(infos, count).iter().enumerate() {
            *out.add(k) = pipe(&[i.stage]);
        }
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn graphics(
    _: vk::Device,
    _: vk::PipelineCache,
    count: u32,
    infos: *const vk::GraphicsPipelineCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Pipeline,
) -> vk::Result {
    unsafe {
        for (k, i) in slice(infos, count).iter().enumerate() {
            *out.add(k) = pipe(slice(i.p_stages, i.stage_count));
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
    _: u32,
    _: *const vk::WriteDescriptorSet<'_>,
    _: u32,
    _: *const vk::CopyDescriptorSet<'_>,
) {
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
pub(super) unsafe extern "system" fn cache_data(
    _: vk::Device,
    _: vk::PipelineCache,
    size: *mut usize,
    _: *mut c_void,
) -> vk::Result {
    unsafe { *size = 0 };
    vk::Result::SUCCESS
}
