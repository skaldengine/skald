//! Das logische Gerät mit genau den Fähigkeiten, die Skald benutzt: erst die Pflicht, dann was die Karte dazu kann.
use super::{
    card::{Card, NEED},
    extras::{Extra, Extras},
    guest::{self, Guests},
    usage::{with_rays, with_world},
};
use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use std::ffi::{CString, c_char};

/// Eine Gruppe von Pflicht-Fähigkeiten: `on` schaltet sie ein, `lacks` nennt, was davon fehlt. Die zweite Klammer
/// zählt nur für 3D: Ein 2D-Spiel läuft auch ohne sie.
macro_rules! must {
    ($name:ident, $type:ty, [$($flat:ident),* $(,)?], [$($solid:ident),* $(,)?]) => {
        struct $name;
        // `solid` bleibt ungenutzt, wo die zweite Klammer leer ist
        #[allow(unused_variables)]
        impl $name {
            fn on(solid: bool) -> $type { <$type>::default()$(.$flat(true))*$(.$solid(solid))* }
            fn lacks(have: &$type, solid: bool, out: &mut Vec<&'static str>) {
                $(if have.$flat == 0 { out.push(stringify!($flat)); })*
                $(if solid && have.$solid == 0 { out.push(stringify!($solid)); })*
            }
        }
    };
}
must!(
    Core,
    vk::PhysicalDeviceFeatures,
    [
        shader_storage_image_read_without_format,
        shader_storage_image_write_without_format,
        sampler_anisotropy,
        independent_blend,
        texture_compression_bc,
        // Auch eine Nummer, die für alle dieselbe ist, zählt als berechnet, sobald sie nicht im Shader steht
        shader_sampled_image_array_dynamic_indexing,
        shader_storage_image_array_dynamic_indexing,
        // Die Oberfläche rechnet mit 64 Bit
        shader_int64,
    ],
    // Die Nummer des Dreiecks im Fragment-Shader verlangt `geometry_shader`
    [shader_int16, multi_draw_indirect, geometry_shader]
);
must!(V11, vk::PhysicalDeviceVulkan11Features<'static>, [shader_draw_parameters], [storage_buffer16_bit_access]);
must!(
    V12,
    vk::PhysicalDeviceVulkan12Features<'static>,
    [
        buffer_device_address,
        descriptor_indexing,
        runtime_descriptor_array,
        descriptor_binding_partially_bound,
        descriptor_binding_sampled_image_update_after_bind,
        descriptor_binding_storage_image_update_after_bind,
        descriptor_binding_update_unused_while_pending,
        shader_sampled_image_array_non_uniform_indexing,
        scalar_block_layout,
        timeline_semaphore,
        host_query_reset,
    ],
    [
        shader_storage_image_array_non_uniform_indexing,
        draw_indirect_count,
        storage_buffer8_bit_access,
        shader_int8,
        shader_float16,
        vulkan_memory_model,
        vulkan_memory_model_device_scope,
        sampler_filter_minmax,
    ]
);
must!(
    V13,
    vk::PhysicalDeviceVulkan13Features<'static>,
    [dynamic_rendering, synchronization2, maintenance4, shader_demote_to_helper_invocation, subgroup_size_control],
    []
);
must!(Mesh, vk::PhysicalDeviceMeshShaderFeaturesEXT<'static>, [], [mesh_shader, task_shader]);
must!(
    Accel,
    vk::PhysicalDeviceAccelerationStructureFeaturesKHR<'static>,
    [],
    [acceleration_structure, descriptor_binding_acceleration_structure_update_after_bind]
);
must!(Query, vk::PhysicalDeviceRayQueryFeaturesKHR<'static>, [], [ray_query]);

/// Welche Pflicht-Fähigkeiten fehlen dieser Karte? Sie muss Vulkan 1.3 haben und für 3D (`solid`) alles aus `NEED`.
pub(super) fn lacks(instance: &ash::Instance, phys: vk::PhysicalDevice, solid: bool) -> Vec<&'static str> {
    let (mut v11, mut v12, mut v13) = Default::default();
    let (mut ms, mut asf, mut rq) = Default::default();
    let mut f = vk::PhysicalDeviceFeatures2::default().push_next(&mut v11).push_next(&mut v12).push_next(&mut v13);
    if solid {
        f = f.push_next(&mut ms).push_next(&mut asf).push_next(&mut rq);
    }
    unsafe { instance.get_physical_device_features2(phys, &mut f) };
    let core = f.features;
    let mut out = vec![];
    Core::lacks(&core, solid, &mut out);
    V11::lacks(&v11, solid, &mut out);
    V12::lacks(&v12, solid, &mut out);
    V13::lacks(&v13, solid, &mut out);
    Mesh::lacks(&ms, solid, &mut out);
    Accel::lacks(&asf, solid, &mut out);
    Query::lacks(&rq, solid, &mut out);
    out
}

/// `window`: Das Gerät soll auch Fensterbilder anzeigen. Scheitert es mit den Gästen, geht es ohne sie weiter.
pub(super) fn device(
    instance: &ash::Instance,
    card: &Card,
    extras: &Extras,
    window: bool,
    all: &mut Guests,
) -> Result<ash::Device> {
    let (mut come, more) = guest::admit(all, instance, card);
    if come.contains(&true) {
        match open(instance, card, extras, window, all, &mut come, &more) {
            Ok(d) => return Ok(d),
            Err(e) => {
                let why = format!("The graphics driver refused it: {e:#}.");
                all.iter_mut().zip(&come).filter(|x| *x.1).for_each(|(g, _)| g.refuse(why.clone()));
            }
        }
    }
    open(instance, card, extras, window, all, &mut vec![false; all.len()], &[])
}
fn open(
    instance: &ash::Instance,
    card: &Card,
    extras: &Extras,
    window: bool,
    all: &mut Guests,
    come: &mut [bool],
    more: &[CString],
) -> Result<ash::Device> {
    let solid = extras.has(Extra::World);
    let mut exts: Vec<*const c_char> = NEED.iter().filter(|_| solid).map(|n| n.as_ptr()).collect();
    if window {
        exts.push(khr::swapchain::NAME.as_ptr());
    }
    if extras.has(Extra::MemoryBudget) {
        exts.push(ext::memory_budget::NAME.as_ptr());
    }
    // Ein Treiber wie MoltenVK besteht darauf, dass man ihn als einen solchen anspricht
    if cfg!(target_os = "macos") {
        let subset = khr::portability_subset::NAME;
        let have = unsafe { instance.enumerate_device_extension_properties(card.phys) }?;
        if have.iter().any(|h| h.extension_name_as_c_str() == Ok(subset)) {
            exts.push(subset.as_ptr());
        }
    }
    for m in more {
        if !exts.iter().any(|e| unsafe { std::ffi::CStr::from_ptr(*e) } == m.as_c_str()) {
            exts.push(m.as_ptr());
        }
    }
    let rays = extras.has(Extra::RayPipeline);
    if rays {
        exts.push(khr::ray_tracing_pipeline::NAME.as_ptr());
        with_rays();
    }
    let (core, mut v11, mut v12, mut v13) = (Core::on(solid), V11::on(solid), V12::on(solid), V13::on(solid));
    let (mut ms, mut asf, mut rq) = (Mesh::on(solid), Accel::on(solid), Query::on(solid));
    let mut rp = vk::PhysicalDeviceRayTracingPipelineFeaturesKHR::default().ray_tracing_pipeline(true);
    // Das Laden darf warten, das Bild nicht
    let prio = [1.0, 0.0, 1.0];
    let family =
        |f, n: u32| vk::DeviceQueueCreateInfo::default().queue_family_index(f).queue_priorities(&prio[..n as usize]);
    let mut queues = vec![family(card.family, 1)];
    queues.extend(card.side.filter(|_| extras.side()).map(|s| family(s.family, s.queues)));
    let mut chain = vk::PhysicalDeviceFeatures2::default()
        .features(core)
        .push_next(&mut v11)
        .push_next(&mut v12)
        .push_next(&mut v13);
    if solid {
        with_world();
        chain = chain.push_next(&mut ms).push_next(&mut asf).push_next(&mut rq);
    }
    if rays {
        chain = chain.push_next(&mut rp);
    }
    let first = guest::wish(all, come, instance, card, (&raw mut chain).cast());
    let mut ci = vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&exts);
    ci.p_next = first;
    unsafe { instance.create_device(card.phys, &ci, None) }.context("could not create the Vulkan device")
}
