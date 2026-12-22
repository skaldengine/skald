//! Das logische Gerät mit genau den Fähigkeiten, die Skald benutzt.
use super::card::{Card, NEED};
use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use std::ffi::c_char;

/// `window`: Das Gerät soll auch Fensterbilder anzeigen.
pub(super) fn device(instance: &ash::Instance, card: &Card, window: bool) -> Result<ash::Device> {
    let mut exts: Vec<*const c_char> = NEED.iter().map(|n| n.as_ptr()).collect();
    if window {
        exts.push(khr::swapchain::NAME.as_ptr());
    }
    if card.mem_budget {
        exts.push(ext::memory_budget::NAME.as_ptr());
    }
    let core = vk::PhysicalDeviceFeatures::default()
        .shader_storage_image_read_without_format(true)
        .shader_storage_image_write_without_format(true)
        .sampler_anisotropy(true)
        .independent_blend(true)
        .shader_int64(true)
        .shader_int16(true)
        .multi_draw_indirect(true)
        // Die Nummer des Dreiecks im Fragment-Shader verlangt es
        .geometry_shader(true)
        .texture_compression_bc(true);
    let mut v11 =
        vk::PhysicalDeviceVulkan11Features::default().storage_buffer16_bit_access(true).shader_draw_parameters(true);
    let mut v12 = vk::PhysicalDeviceVulkan12Features::default()
        .buffer_device_address(true)
        .descriptor_indexing(true)
        .runtime_descriptor_array(true)
        .descriptor_binding_partially_bound(true)
        .descriptor_binding_sampled_image_update_after_bind(true)
        .descriptor_binding_storage_image_update_after_bind(true)
        .descriptor_binding_update_unused_while_pending(true)
        .shader_sampled_image_array_non_uniform_indexing(true)
        .shader_storage_image_array_non_uniform_indexing(true)
        .scalar_block_layout(true)
        .timeline_semaphore(true)
        .host_query_reset(true)
        .draw_indirect_count(true)
        .storage_buffer8_bit_access(true)
        .shader_int8(true)
        .shader_float16(true)
        .vulkan_memory_model(true)
        .vulkan_memory_model_device_scope(true)
        .sampler_filter_minmax(true);
    let mut v13 = vk::PhysicalDeviceVulkan13Features::default()
        .dynamic_rendering(true)
        .synchronization2(true)
        .maintenance4(true)
        .shader_demote_to_helper_invocation(true);
    let mut ms = vk::PhysicalDeviceMeshShaderFeaturesEXT::default().mesh_shader(true).task_shader(true);
    let mut asf = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default()
        .acceleration_structure(true)
        .descriptor_binding_acceleration_structure_update_after_bind(true);
    let mut rq = vk::PhysicalDeviceRayQueryFeaturesKHR::default().ray_query(true);
    let prio = [1.0];
    let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(card.family).queue_priorities(&prio)];
    let ci = vk::DeviceCreateInfo::default()
        .queue_create_infos(&queues)
        .enabled_extension_names(&exts)
        .enabled_features(&core)
        .push_next(&mut v11)
        .push_next(&mut v12)
        .push_next(&mut v13)
        .push_next(&mut ms)
        .push_next(&mut asf)
        .push_next(&mut rq);
    unsafe { instance.create_device(card.phys, &ci, None) }.context("could not create the Vulkan device")
}
