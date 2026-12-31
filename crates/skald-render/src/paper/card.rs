use super::state::{fresh, state};
use ash::{ext, khr};
use skald_gpu::{
    PAPER,
    vk::{self, Handle},
};
use std::ffi::{CStr, CString, c_char};

const EXTENSIONS: [&CStr; 4] = [
    ext::mesh_shader::NAME,
    khr::ray_query::NAME,
    khr::acceleration_structure::NAME,
    khr::deferred_host_operations::NAME,
];
const GB: u64 = 1 << 30;
const PLACES: u32 = 6160;

unsafe fn give<T: Copy>(all: &[T], count: *mut u32, out: *mut T) -> vk::Result {
    unsafe {
        if !out.is_null() {
            std::ptr::copy_nonoverlapping(all.as_ptr(), out, all.len().min(*count as usize));
        }
        *count = all.len() as u32;
    }
    vk::Result::SUCCESS
}
fn text<const N: usize>(s: &CStr) -> [c_char; N] {
    let mut out = [0; N];
    out.iter_mut().zip(s.to_bytes()).for_each(|(o, b)| *o = *b as c_char);
    out
}

pub(super) unsafe extern "system" fn instance_extensions(
    _: *const c_char,
    count: *mut u32,
    out: *mut vk::ExtensionProperties,
) -> vk::Result {
    unsafe { give(&[], count, out) }
}
pub(super) unsafe extern "system" fn layers(count: *mut u32, out: *mut vk::LayerProperties) -> vk::Result {
    unsafe { give(&[], count, out) }
}
pub(super) unsafe extern "system" fn instance(
    _: *const vk::InstanceCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Instance,
) -> vk::Result {
    unsafe { *out = vk::Instance::from_raw(fresh()) };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn cards(
    _: vk::Instance,
    count: *mut u32,
    out: *mut vk::PhysicalDevice,
) -> vk::Result {
    unsafe { give(&[vk::PhysicalDevice::from_raw(1)], count, out) }
}
fn about() -> vk::PhysicalDeviceProperties {
    use vk::PhysicalDeviceType as T;
    let intel = state().intel;
    let limits = vk::PhysicalDeviceLimits {
        timestamp_period: 1.0,
        buffer_image_granularity: 1,
        non_coherent_atom_size: 1,
        ..Default::default()
    };
    vk::PhysicalDeviceProperties {
        api_version: vk::API_VERSION_1_3,
        vendor_id: if intel { 0x8086 } else { 0 },
        device_type: if intel { T::INTEGRATED_GPU } else { T::DISCRETE_GPU },
        device_name: text(&CString::new(PAPER).unwrap_or_default()),
        limits,
        ..Default::default()
    }
}
pub(super) unsafe extern "system" fn properties(_: vk::PhysicalDevice, out: *mut vk::PhysicalDeviceProperties) {
    unsafe { *out = about() };
}
pub(super) unsafe extern "system" fn properties2(_: vk::PhysicalDevice, out: *mut vk::PhysicalDeviceProperties2<'_>) {
    let mut at = out.cast::<vk::BaseOutStructure<'_>>();
    unsafe {
        (*out).properties = about();
        while !at.is_null() {
            match (*at).s_type {
                vk::StructureType::PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES => {
                    (*at.cast::<vk::PhysicalDeviceVulkan11Properties<'_>>()).max_per_set_descriptors = PLACES;
                }
                vk::StructureType::PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES => {
                    let wide = at.cast::<vk::PhysicalDeviceSubgroupSizeControlProperties<'_>>();
                    ((*wide).min_subgroup_size, (*wide).max_subgroup_size) = (8, 32);
                    (*wide).required_subgroup_size_stages = vk::ShaderStageFlags::COMPUTE;
                }
                _ => {}
            }
            at = (*at).p_next;
        }
    }
}
unsafe fn grant<T>(at: *mut vk::BaseOutStructure<'_>) {
    const HEAD: usize = size_of::<vk::BaseOutStructure>() / 4;
    let words = unsafe { std::slice::from_raw_parts_mut(at.cast::<u32>(), size_of::<T>() / 4) };
    words[HEAD..].fill(vk::TRUE);
}
macro_rules! grant_all {
    ($at:expr; $($t:ident),*) => {
        $(if (*$at).s_type == <vk::$t<'_> as vk::TaggedStructure>::STRUCTURE_TYPE { grant::<vk::$t<'_>>($at) })*
    };
}
pub(super) unsafe extern "system" fn features2(_: vk::PhysicalDevice, out: *mut vk::PhysicalDeviceFeatures2<'_>) {
    let mut at = out.cast::<vk::BaseOutStructure<'_>>();
    unsafe {
        while !at.is_null() {
            grant_all!(at; PhysicalDeviceFeatures2, PhysicalDeviceVulkan11Features, PhysicalDeviceVulkan12Features,
                PhysicalDeviceVulkan13Features, PhysicalDeviceMeshShaderFeaturesEXT,
                PhysicalDeviceAccelerationStructureFeaturesKHR, PhysicalDeviceRayQueryFeaturesKHR);
            at = (*at).p_next;
        }
    }
}
pub(super) unsafe extern "system" fn memory(_: vk::PhysicalDevice, out: *mut vk::PhysicalDeviceMemoryProperties) {
    use vk::MemoryPropertyFlags as F;
    let mut m = vk::PhysicalDeviceMemoryProperties { memory_type_count: 3, memory_heap_count: 2, ..Default::default() };
    let shared = F::HOST_VISIBLE | F::HOST_COHERENT;
    m.memory_types[0] = vk::MemoryType { property_flags: F::DEVICE_LOCAL, heap_index: 0 };
    m.memory_types[1] = vk::MemoryType { property_flags: F::DEVICE_LOCAL | shared, heap_index: 0 };
    m.memory_types[2] = vk::MemoryType { property_flags: F::HOST_CACHED | shared, heap_index: 1 };
    m.memory_heaps[0] = vk::MemoryHeap { size: 16 * GB, flags: vk::MemoryHeapFlags::DEVICE_LOCAL };
    m.memory_heaps[1] = vk::MemoryHeap { size: 32 * GB, flags: vk::MemoryHeapFlags::empty() };
    unsafe { *out = m };
}
pub(super) unsafe extern "system" fn families(
    _: vk::PhysicalDevice,
    count: *mut u32,
    out: *mut vk::QueueFamilyProperties,
) {
    use vk::QueueFlags as Q;
    let one = |queue_flags, queue_count| vk::QueueFamilyProperties {
        queue_flags,
        queue_count,
        timestamp_valid_bits: 64,
        min_image_transfer_granularity: vk::Extent3D { width: 1, height: 1, depth: 1 },
    };
    let side = Q::COMPUTE | Q::TRANSFER;
    let _ = unsafe { give(&[one(Q::GRAPHICS | side, 1), one(side, 3)], count, out) };
}
pub(super) unsafe extern "system" fn format(_: vk::PhysicalDevice, _: vk::Format, out: *mut vk::FormatProperties) {
    let all = vk::FormatFeatureFlags::from_raw(!0);
    let p = vk::FormatProperties { linear_tiling_features: all, optimal_tiling_features: all, buffer_features: all };
    unsafe { *out = p };
}
pub(super) unsafe extern "system" fn image_format(
    _: vk::PhysicalDevice,
    _: vk::Format,
    _: vk::ImageType,
    _: vk::ImageTiling,
    _: vk::ImageUsageFlags,
    _: vk::ImageCreateFlags,
    out: *mut vk::ImageFormatProperties,
) -> vk::Result {
    let p = vk::ImageFormatProperties {
        max_extent: vk::Extent3D { width: 16384, height: 16384, depth: 2048 },
        max_mip_levels: 15,
        max_array_layers: 2048,
        sample_counts: vk::SampleCountFlags::TYPE_1,
        max_resource_size: GB,
    };
    unsafe { *out = p };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn extensions(
    _: vk::PhysicalDevice,
    _: *const c_char,
    count: *mut u32,
    out: *mut vk::ExtensionProperties,
) -> vk::Result {
    let known: &[&CStr] = if state().weak { &[] } else { &EXTENSIONS };
    let all: Vec<_> =
        known.iter().map(|n| vk::ExtensionProperties { extension_name: text(n), spec_version: 1 }).collect();
    unsafe { give(&all, count, out) }
}
pub(super) unsafe extern "system" fn device(
    _: vk::PhysicalDevice,
    _: *const vk::DeviceCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Device,
) -> vk::Result {
    let id = fresh();
    state().device = id;
    unsafe { *out = vk::Device::from_raw(id) };
    vk::Result::SUCCESS
}
pub(super) const QUEUES: u64 = 4;
pub(super) unsafe extern "system" fn queue(_: vk::Device, family: u32, index: u32, out: *mut vk::Queue) {
    unsafe { *out = vk::Queue::from_raw(1 + family as u64 * QUEUES + index as u64) };
}
