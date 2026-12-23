//! Das logische Gerät mit genau den Fähigkeiten, die Skald benutzt.
use super::{
    card::{Card, NEED},
    guest::{self, Guests},
};
use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use std::ffi::{CString, c_char};

/// `window`: Das Gerät soll auch Fensterbilder anzeigen. Scheitert es mit den Gästen, geht es ohne sie weiter.
pub(super) fn device(instance: &ash::Instance, card: &Card, window: bool, all: &mut Guests) -> Result<ash::Device> {
    let (mut come, more) = guest::admit(all, instance, card);
    if come.contains(&true) {
        match open(instance, card, window, all, &mut come, &more) {
            Ok(d) => return Ok(d),
            Err(e) => {
                let why = format!("The graphics driver refused it: {e:#}.");
                all.iter_mut().zip(&come).filter(|x| *x.1).for_each(|(g, _)| g.refuse(why.clone()));
            }
        }
    }
    open(instance, card, window, all, &mut vec![false; all.len()], &[])
}
fn open(
    instance: &ash::Instance,
    card: &Card,
    window: bool,
    all: &mut Guests,
    come: &mut [bool],
    more: &[CString],
) -> Result<ash::Device> {
    let mut exts: Vec<*const c_char> = NEED.iter().map(|n| n.as_ptr()).collect();
    if window {
        exts.push(khr::swapchain::NAME.as_ptr());
    }
    if card.mem_budget {
        exts.push(ext::memory_budget::NAME.as_ptr());
    }
    for m in more {
        if !exts.iter().any(|e| unsafe { std::ffi::CStr::from_ptr(*e) } == m.as_c_str()) {
            exts.push(m.as_ptr());
        }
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
    let families = std::iter::once(card.family).chain(card.side);
    let queue = |f| vk::DeviceQueueCreateInfo::default().queue_family_index(f).queue_priorities(&prio);
    let queues: Vec<_> = families.map(queue).collect();
    let mut chain = vk::PhysicalDeviceFeatures2::default()
        .features(core)
        .push_next(&mut v11)
        .push_next(&mut v12)
        .push_next(&mut v13)
        .push_next(&mut ms)
        .push_next(&mut asf)
        .push_next(&mut rq);
    let first = guest::wish(all, come, instance, card, (&raw mut chain).cast());
    let mut ci = vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&exts);
    ci.p_next = first;
    unsafe { instance.create_device(card.phys, &ci, None) }.context("could not create the Vulkan device")
}
