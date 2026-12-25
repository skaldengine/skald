//! Alle Karten im Rechner mit ihren Eckdaten und dem, was ihnen fehlt, ohne eine davon einzurichten.
use super::{
    card::{Card, asked, solid, vram},
    features, instance,
};
use anyhow::Result;
use ash::vk;

pub struct CardInfo {
    pub name: String,
    /// Auf dieser läuft Skald
    pub used: bool,
    pub kind: &'static str,
    pub vendor: u32,
    pub device: u32,
    pub driver: String,
    pub vulkan: String,
    pub vram: u64,
    /// Was für 3D fehlt: leer, wenn jedes Spiel darauf läuft
    pub lacks: Vec<String>,
    /// Was sogar für 2D-Spiele fehlt
    pub lacks_2d: Vec<String>,
    pub extensions: Vec<String>,
    /// Name und Wert der Grenzen, die für Skald zählen
    pub limits: Vec<(&'static str, u64)>,
    /// Je Familie: Anzahl der Warteschlangen und was sie können
    pub queues: Vec<(u32, String)>,
}

pub fn cards() -> Result<Vec<CardInfo>> {
    let (_entry, instance, _) = instance::open(instance::load()?, None, false, &[])?;
    let all = unsafe { instance.enumerate_physical_devices()? };
    // Ein Name, den hier niemand trägt, soll auffallen
    asked(&instance)?;
    let best = Card::best(&instance).map(|c| c.phys);
    let out = all.into_iter().map(|p| card(&instance, p, best.as_ref().is_ok_and(|b| *b == p))).collect();
    unsafe { instance.destroy_instance(None) };
    out
}
fn card(instance: &ash::Instance, phys: vk::PhysicalDevice, used: bool) -> Result<CardInfo> {
    let mut drv = vk::PhysicalDeviceDriverProperties::default();
    let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut drv);
    unsafe { instance.get_physical_device_properties2(phys, &mut p2) };
    let p = p2.properties;
    let text = |s: Result<&std::ffi::CStr, _>| s.map(|s: &std::ffi::CStr| s.to_string_lossy().to_string());
    let have = unsafe { instance.enumerate_device_extension_properties(phys) }.unwrap_or_default();
    let mut extensions: Vec<_> = have.iter().filter_map(|e| text(e.extension_name_as_c_str()).ok()).collect();
    extensions.sort();
    let new = p.api_version >= vk::API_VERSION_1_3;
    let lacks_2d = match new {
        true => features::lacks(instance, phys, false).iter().map(|s| s.to_string()).collect(),
        false => vec!["Vulkan 1.3".to_string()],
    };
    let lacks = if new { solid(instance, phys, &have) } else { lacks_2d.clone() };
    let v = p.api_version;
    let (a, b, c) = (vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v));
    let driver = [text(drv.driver_name_as_c_str()), text(drv.driver_info_as_c_str())];
    Ok(CardInfo {
        name: text(p.device_name_as_c_str())?,
        used,
        kind: match p.device_type {
            vk::PhysicalDeviceType::DISCRETE_GPU => "discrete",
            vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated",
            vk::PhysicalDeviceType::CPU => "software",
            _ => "other",
        },
        vendor: p.vendor_id,
        device: p.device_id,
        driver: driver.into_iter().flatten().collect::<Vec<_>>().join(" "),
        vulkan: format!("{a}.{b}.{c}"),
        vram: vram(instance, phys),
        lacks,
        lacks_2d,
        extensions,
        limits: limits(&p.limits),
        queues: queues(instance, phys),
    })
}
fn limits(l: &vk::PhysicalDeviceLimits) -> Vec<(&'static str, u64)> {
    vec![
        ("max_push_constants_size", l.max_push_constants_size as u64),
        ("max_image_dimension_2d", l.max_image_dimension2_d as u64),
        ("max_storage_buffer_range", l.max_storage_buffer_range as u64),
        ("max_memory_allocation_count", l.max_memory_allocation_count as u64),
        ("max_compute_work_group_invocations", l.max_compute_work_group_invocations as u64),
        ("max_compute_shared_memory_size", l.max_compute_shared_memory_size as u64),
        ("max_sampler_anisotropy", l.max_sampler_anisotropy as u64),
        ("timestamp_period_ps", (l.timestamp_period * 1000.0) as u64),
    ]
}
fn queues(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Vec<(u32, String)> {
    use vk::QueueFlags as Q;
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let names = [(Q::GRAPHICS, "graphics"), (Q::COMPUTE, "compute"), (Q::TRANSFER, "transfer")];
    let text = |f: Q| names.iter().filter(|n| f.contains(n.0)).map(|n| n.1).collect::<Vec<_>>().join("+");
    all.iter().map(|q| (q.queue_count, text(q.queue_flags))).filter(|q| !q.1.is_empty()).collect()
}
