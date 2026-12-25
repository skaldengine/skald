//! Das logische Gerät mit genau den Fähigkeiten, die Skald benutzt: erst die Pflicht, dann was die Karte dazu kann.
use super::{
    card::Card,
    demands::{self, Accel, Core, Mesh, Query, V11, V12, V13},
    extras::{Extra, Extras},
    guest::{self, Guests},
    usage::{with_rays, with_world},
};
use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use std::ffi::{CStr, CString, c_char};

/// `window`: Das Gerät soll auch Fensterbilder anzeigen. Scheitert es mit den Gästen, geht es ohne sie weiter.
pub(super) fn device(
    instance: &ash::Instance,
    card: &Card,
    extras: &Extras,
    window: bool,
    all: &mut Guests,
) -> Result<ash::Device> {
    let (mut come, more) = match &card.role {
        Some(r) => {
            let why = format!("SKALD_AS plays {}, and this library would see the real card.", r.name);
            all.iter_mut().for_each(|g| g.refuse(why.clone()));
            (vec![false; all.len()], vec![])
        }
        None => guest::admit(all, instance, card),
    };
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
    let want = extras.parts();
    let mut exts: Vec<*const c_char> = demands::extensions(&want).into_iter().map(CStr::as_ptr).collect();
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
        if !exts.iter().any(|e| unsafe { CStr::from_ptr(*e) } == m.as_c_str()) {
            exts.push(m.as_ptr());
        }
    }
    let rays = extras.has(Extra::RayPipeline);
    if rays {
        exts.push(khr::ray_tracing_pipeline::NAME.as_ptr());
        with_rays();
    }
    let (core, mut v11, mut v12, mut v13) = (Core::on(&want), V11::on(&want), V12::on(&want), V13::on(&want));
    let (mut ms, mut asf, mut rq) = (Mesh::on(&want), Accel::on(&want), Query::on(&want));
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
    if want.mesh {
        chain = chain.push_next(&mut ms);
    }
    if want.rays {
        with_world();
        chain = chain.push_next(&mut asf).push_next(&mut rq);
    }
    if rays {
        chain = chain.push_next(&mut rp);
    }
    let first = guest::wish(all, come, instance, card, (&raw mut chain).cast());
    let mut ci = vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&exts);
    ci.p_next = first;
    unsafe { instance.create_device(card.phys, &ci, None) }.context("could not create the Vulkan device")
}
