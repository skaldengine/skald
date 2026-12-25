//! Die beste eingebaute Grafikkarte finden und ihre Eckdaten lesen.
use super::{able, features, words::missing_words};
use anyhow::{Context, Result, bail, ensure};
use ash::{ext, khr, vk};
use std::ffi::{CStr, CString};

/// Ohne diese Erweiterungen gibt es kein 3D, nur Spiele aus 2D-Szenen.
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
    /// Strahlen-Pipelines: Größe eines Eintrags der Shader-Tabelle, Abstand der Einträge und der Abschnitte
    pub ray_handle: [u64; 3],
    /// Rechnet auf Wunsch immer acht Punkte nebeneinander, siehe [`crate::pipeline`]
    pub eight: bool,
}

/// Warteschlangen, die rechnen, aber nicht zeichnen
#[derive(Clone, Copy)]
pub(super) struct SideFamily {
    pub family: u32,
    /// So viele davon richtet Skald ein
    pub queues: u32,
}

pub(super) struct Card {
    pub phys: vk::PhysicalDevice,
    pub family: u32,
    /// Zweite Warteschlange, die nur rechnet
    pub side: Option<SideFamily>,
    pub exts: Vec<CString>,
    /// Kann sie 3D? Sonst fehlt ihr dafür das hier
    pub lacks: Vec<String>,
    name: String,
    vram: u64,
    props: vk::PhysicalDeviceProperties,
}
impl Card {
    /// Beste Karte wählen: eine, die 3D kann, wenn es sie gibt. Eine, die sich nicht befragen lässt, hält die anderen
    /// nicht auf. SKALD_CARD nennt eine andere, siehe [`named`]
    pub fn best(instance: &ash::Instance) -> Result<Self> {
        let mut best: Option<(Rank, Self)> = None;
        let mut missing = vec![];
        for (phys, name) in asked(instance)? {
            let props = unsafe { instance.get_physical_device_properties(phys) };
            let have = match unsafe { instance.enumerate_device_extension_properties(phys) } {
                Ok(h) => h,
                Err(e) => {
                    missing.push(format!("{name} does not answer: {e}."));
                    continue;
                }
            };
            if props.api_version < vk::API_VERSION_1_3 {
                missing.push(format!("{name} lacks Vulkan 1.3, a newer driver may bring it."));
                continue;
            }
            let lacks = features::lacks(instance, phys, false);
            if !lacks.is_empty() {
                missing.push(format!("{name} lacks {}.", missing_words(&lacks)));
                continue;
            }
            let lacks = solid(instance, phys, &have);
            let vram = vram(instance, phys);
            let score = rank(props.device_type, borrowed(instance, phys), lacks.is_empty(), vram);
            if best.as_ref().is_none_or(|(s, _)| *s < score) {
                let exts = have.iter().filter_map(|h| Some(h.extension_name_as_c_str().ok()?.to_owned())).collect();
                best = Some((score, Self { phys, family: 0, side: None, exts, lacks, name, vram, props }));
            }
        }
        let Some((_, card)) = best else {
            bail!(
                "No suitable graphics card found. 3D games need Vulkan 1.3 with mesh shaders and ray queries \
                 (RTX 20, RX 6000, Arc A or newer), 2D games Vulkan 1.3 (GTX 900, RX 400 or newer). {}",
                if missing.is_empty() {
                    "Vulkan finds no card at all here: install or update the graphics driver.".into()
                } else {
                    missing.join(" ")
                }
            )
        };
        Ok(Self { family: family(instance, card.phys)?, side: side(instance, card.phys), ..card })
    }

    pub fn limits(&self, instance: &ash::Instance) -> Result<Limits> {
        let mut asp = vk::PhysicalDeviceAccelerationStructurePropertiesKHR::default();
        let mut drv = vk::PhysicalDeviceDriverProperties::default();
        let mut rp = vk::PhysicalDeviceRayTracingPipelinePropertiesKHR::default();
        let mut wide = vk::PhysicalDeviceSubgroupSizeControlProperties::default();
        let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut drv).push_next(&mut wide);
        if self.lacks.is_empty() {
            p2 = p2.push_next(&mut asp);
        }
        if self.exts.iter().any(|e| e.as_c_str() == khr::ray_tracing_pipeline::NAME) {
            p2 = p2.push_next(&mut rp);
        }
        unsafe { instance.get_physical_device_properties2(self.phys, &mut p2) };
        Ok(Limits {
            name: self.name.clone(),
            vendor: self.props.vendor_id,
            driver: drv.driver_info_as_c_str()?.to_string_lossy().to_string(),
            vram: less(self.vram, std::env::var("SKALD_VRAM").ok().as_deref()),
            scratch_align: asp.min_acceleration_structure_scratch_offset_alignment.max(1) as u64,
            timestamp_ns: self.props.limits.timestamp_period as f64,
            ray_handle: [
                rp.shader_group_handle_size as u64,
                rp.shader_group_handle_alignment as u64,
                rp.shader_group_base_alignment as u64,
            ],
            eight: wide.min_subgroup_size == 8
                && wide.required_subgroup_size_stages.contains(vk::ShaderStageFlags::COMPUTE),
        })
    }
}

/// Was dieser Karte für 3D fehlt. Eine Erweiterung zu haben heißt noch nicht, alles daraus zu können
pub(super) fn solid(
    instance: &ash::Instance,
    phys: vk::PhysicalDevice,
    have: &[vk::ExtensionProperties],
) -> Vec<String> {
    let has = |n: &CStr| have.iter().any(|h| h.extension_name_as_c_str() == Ok(n));
    let lacks: Vec<_> = NEED.iter().filter(|n| !has(n)).map(|n| n.to_string_lossy().to_string()).collect();
    if !lacks.is_empty() {
        return lacks;
    }
    let mut lacks = features::lacks(instance, phys, true);
    if !able::finds_least(instance, phys) && !lacks.contains(&"sampler_filter_minmax") {
        lacks.push("sampler_filter_minmax");
    }
    lacks.iter().map(|s| s.to_string()).collect()
}

/// `SKALD_VRAM=6000`: so tun, als hätte die Karte nur so viele MB, um kleine Karten auf einer großen zu prüfen
fn less(vram: u64, only: Option<&str>) -> u64 {
    only.and_then(|v| v.trim().parse::<u64>().ok()).map_or(vram, |mb| vram.min(mb.max(1024) << 20))
}
/// Alle Karten mit ihrem Namen, oder nur die, um die SKALD_CARD bittet
pub(super) fn asked(instance: &ash::Instance) -> Result<Vec<(vk::PhysicalDevice, String)>> {
    let all = unsafe { instance.enumerate_physical_devices()? };
    let all: Vec<_> = all.into_iter().map(|p| (p, name(instance, p))).collect();
    let Ok(want) = std::env::var("SKALD_CARD") else { return Ok(all) };
    let names: Vec<_> = all.iter().map(|a| a.1.as_str()).collect();
    let k = named(&names, &want);
    ensure!(!k.is_empty(), "SKALD_CARD asks for '{want}', but this computer has: {}.", names.join(", "));
    Ok(all.into_iter().enumerate().filter(|a| k.contains(&a.0)).map(|a| a.1).collect())
}
fn name(instance: &ash::Instance, phys: vk::PhysicalDevice) -> String {
    let p = unsafe { instance.get_physical_device_properties(phys) };
    p.device_name_as_c_str().map_or("A card".into(), |n| n.to_string_lossy().to_string())
}
/// Welche Karten meint `want`? Ein Teil des Namens, oder die Nummer in der Liste von `skald doctor`, ab 1
fn named(names: &[&str], want: &str) -> Vec<usize> {
    let want = want.trim().to_lowercase();
    if want.is_empty() {
        return (0..names.len()).collect();
    }
    if let Some(k) = want.parse::<usize>().ok().filter(|k| (1..=names.len()).contains(k)) {
        return vec![k - 1];
    }
    (0..names.len()).filter(|i| names[*i].to_lowercase().contains(&want)).collect()
}
/// Übersetzt ihr Treiber nur in Direct3D? Windows bietet dieselbe Karte dann zweimal an, und der eigene Treiber kann mehr
fn borrowed(instance: &ash::Instance, phys: vk::PhysicalDevice) -> bool {
    let mut drv = vk::PhysicalDeviceDriverProperties::default();
    let mut p = vk::PhysicalDeviceProperties2::default().push_next(&mut drv);
    unsafe { instance.get_physical_device_properties2(phys, &mut p) };
    drv.driver_id == vk::DriverId::MESA_DOZEN
}

/// Rechnet eine echte Karte mit eigenem Treiber, kann sie 3D, ist sie eine eigene, und wie viel Speicher hat sie?
type Rank = (bool, bool, u8, u64);
/// Laptops haben zwei Karten, und unter Linux bietet sich auch der Prozessor als eine an, mit dem ganzen Arbeitsspeicher
/// als Grafikspeicher. Er kommt nur dran, wenn es sonst nichts gibt
fn rank(kind: vk::PhysicalDeviceType, borrowed: bool, solid: bool, vram: u64) -> Rank {
    use vk::PhysicalDeviceType as T;
    let own = match kind {
        T::DISCRETE_GPU => 2,
        T::INTEGRATED_GPU => 1,
        _ => 0,
    };
    (kind != T::CPU && !borrowed, solid, own, vram)
}

/// Größter eigener Speicher der Karte in Bytes
pub(super) fn vram(instance: &ash::Instance, phys: vk::PhysicalDevice) -> u64 {
    let mem = unsafe { instance.get_physical_device_memory_properties(phys) };
    mem.memory_heaps_as_slice()
        .iter()
        .filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .map(|h| h.size)
        .max()
        .unwrap_or(0)
}

/// Warteschlange, die zeichnen und rechnen kann
fn family(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Result<u32> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let want = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
    Ok(all.iter().position(|q| q.queue_flags.contains(want)).context("no graphics queue")? as u32)
}

/// Warteschlangen, die neben der ersten herlaufen: eine zum Rechnen und, wenn möglich, je
/// eine zum Laden und zum Anzeigen
fn side(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Option<SideFamily> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let fits = |f: vk::QueueFlags| f.contains(vk::QueueFlags::COMPUTE) && !f.contains(vk::QueueFlags::GRAPHICS);
    let i = all.iter().position(|q| fits(q.queue_flags) && q.timestamp_valid_bits > 0)?;
    Some(SideFamily { family: i as u32, queues: all[i].queue_count.min(3) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::PhysicalDeviceType as T;
    #[test]
    fn a_laptop_takes_its_own_card_and_never_the_processor() {
        let gb = 1 << 30;
        let inner = rank(T::INTEGRATED_GPU, false, true, 32 * gb);
        assert!(rank(T::DISCRETE_GPU, false, true, 6 * gb) > inner);
        // Eine alte eigene Karte verliert gegen eine eingebaute, die 3D kann
        assert!(rank(T::DISCRETE_GPU, false, false, 8 * gb) < inner);
        assert!(rank(T::CPU, false, true, 64 * gb) < rank(T::INTEGRATED_GPU, false, false, gb));
        assert!(rank(T::DISCRETE_GPU, true, true, 8 * gb) < rank(T::DISCRETE_GPU, false, true, 8 * gb));
    }
    #[test]
    fn a_card_is_named_by_a_part_or_a_number() {
        let all = ["Intel(R) UHD Graphics", "NVIDIA GeForce RTX 4060 Laptop GPU"];
        assert_eq!(named(&all, "rtx"), [1]);
        assert_eq!(named(&all, " 1 "), [0]);
        // Eine Zahl, die keine Nummer ist, steht im Namen
        assert_eq!(named(&all, "4060"), [1]);
        assert_eq!(named(&all, ""), [0, 1]);
        assert!(named(&all, "radeon").is_empty());
    }
}
