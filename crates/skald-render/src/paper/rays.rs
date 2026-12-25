use super::{
    cmd::{note, slice},
    state::{Line, fresh, raw, state},
};
use skald_gpu::vk::{self, Handle};

type Kind = vk::AccelerationStructureTypeKHR;

pub(super) unsafe extern "system" fn create(
    _: vk::Device,
    _: *const vk::AccelerationStructureCreateInfoKHR<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::AccelerationStructureKHR,
) -> vk::Result {
    let (id, mut s) = (fresh(), state());
    let n = s.number("ray structure");
    s.accels.insert(id, n);
    unsafe { *out = vk::AccelerationStructureKHR::from_raw(id) };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn address(
    _: vk::Device,
    info: *const vk::AccelerationStructureDeviceAddressInfoKHR<'_>,
) -> u64 {
    let n = state().accels[&raw(unsafe { (*info).acceleration_structure })];
    0x7f << 56 | (n as u64) << 12
}
pub(super) unsafe extern "system" fn sizes(
    _: vk::Device,
    _: vk::AccelerationStructureBuildTypeKHR,
    info: *const vk::AccelerationStructureBuildGeometryInfoKHR<'_>,
    counts: *const u32,
    out: *mut vk::AccelerationStructureBuildSizesInfoKHR<'_>,
) {
    unsafe {
        let n: u64 = slice(counts, (*info).geometry_count).iter().map(|n| *n as u64).sum();
        (*out).acceleration_structure_size = 256 + n * 64;
        (*out).build_scratch_size = 256 + n * 32;
        (*out).update_scratch_size = 256 + n * 16;
    }
}
pub(super) unsafe extern "system" fn build(
    c: vk::CommandBuffer,
    count: u32,
    infos: *const vk::AccelerationStructureBuildGeometryInfoKHR<'_>,
    ranges: *const *const vk::AccelerationStructureBuildRangeInfoKHR,
) {
    unsafe {
        for (k, i) in slice(infos, count).iter().enumerate() {
            let n: Vec<_> =
                slice(*ranges.add(k), i.geometry_count).iter().map(|r| (r.primitive_count, r.first_vertex)).collect();
            let kind = if i.ty == Kind::TOP_LEVEL { "the world" } else { "a mesh" };
            let how = if i.mode == vk::BuildAccelerationStructureModeKHR::UPDATE { "update" } else { "build" };
            note(c, |s| {
                let number = |a| s.accels.get(&raw(a)).copied().unwrap_or_default();
                let (from, to) = (number(i.src_acceleration_structure), number(i.dst_acceleration_structure));
                let scratch = i.scratch_data.device_address;
                Line::new(format!("{how} {kind} for rays"), format!(" {n:?} #{from} -> #{to} beside {scratch:x}"))
            });
        }
    }
}
pub(super) unsafe extern "system" fn copy(c: vk::CommandBuffer, info: *const vk::CopyAccelerationStructureInfoKHR<'_>) {
    let i = unsafe { &*info };
    note(c, |s| {
        Line::new("copy a mesh for rays", format!(" #{} -> #{}", s.accels[&raw(i.src)], s.accels[&raw(i.dst)]))
    });
}
pub(super) unsafe extern "system" fn measure(
    c: vk::CommandBuffer,
    count: u32,
    _: *const vk::AccelerationStructureKHR,
    _: vk::QueryType,
    _: vk::QueryPool,
    _: u32,
) {
    note(c, |_| Line::new(format!("measure {count} meshes for rays"), ""));
}
