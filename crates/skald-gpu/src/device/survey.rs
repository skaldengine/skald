//! Alle Karten im Rechner mit ihren Eckdaten und dem, was ihnen fehlt, ohne eine davon einzurichten.
use super::{
    card::{self, Card, asked, vram},
    demands::{self, Lacks},
    formats, instance,
    role::Role,
};
use anyhow::Result;
use ash::vk;

pub struct CardInfo {
    pub name: String,
    /// Auf dieser läuft Skald
    pub used: bool,
    pub kind: String,
    pub vendor: u32,
    pub device: u32,
    pub driver: String,
    pub vulkan: String,
    pub vram: u64,
    pub lacks: Lacks,
    pub plays: Option<String>,
    pub heaps: Vec<(u64, bool)>,
    pub formats: Vec<(String, String)>,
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
    let role = Role::wanted()?;
    let best = Card::best(&instance).map(|c| c.phys);
    let used = |p: vk::PhysicalDevice| best.as_ref().is_ok_and(|b| *b == p);
    let out = all.into_iter().map(|p| card(&instance, p, used(p), role.as_ref())).collect();
    unsafe { instance.destroy_instance(None) };
    out
}
fn card(instance: &ash::Instance, phys: vk::PhysicalDevice, used: bool, role: Option<&Role>) -> Result<CardInfo> {
    let mut drv = vk::PhysicalDeviceDriverProperties::default();
    let mut v11 = vk::PhysicalDeviceVulkan11Properties::default();
    let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut drv).push_next(&mut v11);
    unsafe { instance.get_physical_device_properties2(phys, &mut p2) };
    let p = p2.properties;
    let text = |s: Result<&std::ffi::CStr, _>| s.map(|s: &std::ffi::CStr| s.to_string_lossy().to_string());
    let have = card::extensions(instance, phys, role).unwrap_or_default();
    let mut extensions: Vec<_> = have.iter().map(|e| e.to_string_lossy().to_string()).collect();
    extensions.sort();
    let lacks = match p.api_version >= vk::API_VERSION_1_3 {
        true => demands::lacks(instance, phys, &have, role),
        false => Lacks { base: vec!["Vulkan 1.3".into()], ..Default::default() },
    };
    let v = p.api_version;
    let (a, b, c) = (vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v));
    let driver = [text(drv.driver_name_as_c_str()), text(drv.driver_info_as_c_str())];
    let info = CardInfo {
        name: text(p.device_name_as_c_str())?,
        used,
        kind: match p.device_type {
            vk::PhysicalDeviceType::DISCRETE_GPU => "discrete",
            vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated",
            vk::PhysicalDeviceType::CPU => "software",
            _ => "other",
        }
        .into(),
        vendor: p.vendor_id,
        device: p.device_id,
        driver: driver.into_iter().flatten().collect::<Vec<_>>().join(" "),
        vulkan: format!("{a}.{b}.{c}"),
        vram: vram(instance, phys),
        lacks,
        plays: None,
        heaps: heaps(instance, phys),
        formats: formats::list(instance, phys, role),
        extensions,
        limits: limits(&p.limits, v11.max_per_set_descriptors),
        queues: queues(instance, phys),
    };
    Ok(match role {
        Some(r) => info.played(r),
        None => info,
    })
}
impl CardInfo {
    fn played(self, r: &Role) -> Self {
        let limits = self.limits.into_iter().map(|(name, have)| match name {
            "timestamp_period_ps" => (name, have),
            "max_image_dimension_2d" => (name, have.min(r.limit("max_image_dimension2_d"))),
            _ => (name, have.min(r.limit(name))),
        });
        Self {
            name: r.title(&self.name),
            kind: r.kind.clone(),
            vendor: r.vendor,
            device: r.device,
            driver: r.driver.clone(),
            vulkan: r.vulkan.clone(),
            vram: self.vram.min(r.vram()),
            plays: Some(r.source.clone()),
            heaps: r.heaps.clone(),
            limits: limits.collect(),
            queues: r.queues.clone(),
            ..self
        }
    }
}
fn heaps(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Vec<(u64, bool)> {
    let mem = unsafe { instance.get_physical_device_memory_properties(phys) };
    let own = |h: &vk::MemoryHeap| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL);
    mem.memory_heaps_as_slice().iter().map(|h| (h.size, own(h))).collect()
}
fn limits(l: &vk::PhysicalDeviceLimits, places: u32) -> Vec<(&'static str, u64)> {
    vec![
        ("max_push_constants_size", l.max_push_constants_size as u64),
        ("max_image_dimension_2d", l.max_image_dimension2_d as u64),
        ("max_storage_buffer_range", l.max_storage_buffer_range as u64),
        ("max_memory_allocation_count", l.max_memory_allocation_count as u64),
        ("max_compute_work_group_invocations", l.max_compute_work_group_invocations as u64),
        ("max_compute_shared_memory_size", l.max_compute_shared_memory_size as u64),
        ("max_sampler_anisotropy", l.max_sampler_anisotropy as u64),
        ("max_per_set_descriptors", places as u64),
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_played_card_shows_its_own_numbers_and_never_more_than_the_real_one_has() {
        let real = CardInfo {
            name: "Real".into(),
            used: true,
            kind: "discrete".into(),
            vendor: 1,
            device: 2,
            driver: "3".into(),
            vulkan: "1.4.0".into(),
            vram: 2 << 30,
            lacks: Lacks::default(),
            plays: None,
            heaps: vec![],
            formats: vec![],
            extensions: vec![],
            limits: limits(
                &vk::PhysicalDeviceLimits {
                    max_image_dimension2_d: 32768,
                    max_compute_shared_memory_size: 1024,
                    timestamp_period: 1.0,
                    ..Default::default()
                },
                1 << 20,
            ),
            queues: vec![],
        };
        let i = real.played(&Role::named("hd620").unwrap());
        assert_eq!((i.name.as_str(), i.kind.as_str()), ("Intel(R) HD Graphics 620 (played by Real)", "integrated"));
        assert_eq!((i.vendor, i.vulkan.as_str(), i.vram), (0x8086, "1.3.215", 2 << 30));
        let limit = |n| i.limits.iter().find(|l| l.0 == n).unwrap().1;
        assert_eq!(limit("max_image_dimension_2d"), 16384);
        assert_eq!((limit("max_compute_shared_memory_size"), limit("timestamp_period_ps")), (1024, 1000));
        assert_eq!(limit("max_per_set_descriptors"), 6160);
        assert!(i.plays.unwrap().contains("54417"));
    }
}
