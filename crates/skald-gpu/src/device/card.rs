//! Die beste eingebaute Grafikkarte finden und ihre Eckdaten lesen.
use anyhow::{Context, Result, bail};
use ash::{ext, khr, vk};
use std::ffi::CStr;

/// Ohne diese Erweiterungen läuft Skald nicht.
pub(super) const NEED: [&CStr; 4] = [
    ext::mesh_shader::NAME,
    khr::ray_query::NAME,
    khr::acceleration_structure::NAME,
    khr::deferred_host_operations::NAME,
];

#[derive(Clone, Debug, Default)]
pub struct Limits {
    pub name: String,
    pub vendor: u32,
    pub driver: String,
    pub vram: u64,
    pub scratch_align: u64,
    pub timestamp_ns: f64,
}

pub(super) struct Card {
    pub phys: vk::PhysicalDevice,
    pub family: u32,
    /// Zweite Warteschlange, die nur rechnet: Sie zeigt Bilder an, während die erste noch zeichnet
    pub side: Option<u32>,
    /// Kann sagen, wie viel Speicher belegt und erlaubt ist
    pub mem_budget: bool,
    name: String,
    vram: u64,
    props: vk::PhysicalDeviceProperties,
}
impl Card {
    /// Beste Karte mit allen Pflicht-Erweiterungen wählen.
    pub fn best(instance: &ash::Instance) -> Result<Self> {
        let mut best: Option<((bool, u64), Self)> = None;
        let mut missing = vec![];
        for phys in unsafe { instance.enumerate_physical_devices()? } {
            let props = unsafe { instance.get_physical_device_properties(phys) };
            let have = unsafe { instance.enumerate_device_extension_properties(phys)? };
            let lacks: Vec<_> =
                NEED.iter().filter(|n| !have.iter().any(|h| h.extension_name_as_c_str() == Ok(**n))).collect();
            let name = props.device_name_as_c_str()?.to_string_lossy().to_string();
            if !lacks.is_empty() || props.api_version < vk::API_VERSION_1_3 {
                missing.push(format!("{name}: lacks {lacks:?}"));
                continue;
            }
            let vram = vram(instance, phys);
            let score = (props.device_type == vk::PhysicalDeviceType::DISCRETE_GPU, vram);
            if best.as_ref().is_none_or(|(s, _)| *s < score) {
                let mem_budget = have.iter().any(|h| h.extension_name_as_c_str() == Ok(ext::memory_budget::NAME));
                best = Some((score, Self { phys, family: 0, side: None, mem_budget, name, vram, props }));
            }
        }
        let Some((_, card)) = best else {
            bail!(
                "No suitable graphics card found. Skald needs Vulkan 1.3 with mesh shaders and ray queries \
                 (RTX 20, RX 6000, Arc A or newer). {missing:?}"
            )
        };
        Ok(Self { family: family(instance, card.phys)?, side: side(instance, card.phys), ..card })
    }

    pub fn limits(&self, instance: &ash::Instance) -> Result<Limits> {
        let mut asp = vk::PhysicalDeviceAccelerationStructurePropertiesKHR::default();
        let mut drv = vk::PhysicalDeviceDriverProperties::default();
        let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut asp).push_next(&mut drv);
        unsafe { instance.get_physical_device_properties2(self.phys, &mut p2) };
        Ok(Limits {
            name: self.name.clone(),
            vendor: self.props.vendor_id,
            driver: drv.driver_info_as_c_str()?.to_string_lossy().to_string(),
            vram: self.vram,
            scratch_align: asp.min_acceleration_structure_scratch_offset_alignment as u64,
            timestamp_ns: self.props.limits.timestamp_period as f64,
        })
    }
}

/// Größter eigener Speicher der Karte in Bytes
fn vram(instance: &ash::Instance, phys: vk::PhysicalDevice) -> u64 {
    let mem = unsafe { instance.get_physical_device_memory_properties(phys) };
    mem.memory_heaps_as_slice()
        .iter()
        .filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .map(|h| h.size)
        .max()
        .unwrap_or(0)
}

/// Warteschlange, die rechnen, aber nicht zeichnen kann
fn side(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Option<u32> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let fits = |q: vk::QueueFlags| q.contains(vk::QueueFlags::COMPUTE) && !q.contains(vk::QueueFlags::GRAPHICS);
    all.iter().position(|q| fits(q.queue_flags)).map(|i| i as u32)
}

/// Warteschlange, die zeichnen und rechnen kann
fn family(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Result<u32> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let want = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
    Ok(all.iter().position(|q| q.queue_flags.contains(want)).context("no graphics queue")? as u32)
}
