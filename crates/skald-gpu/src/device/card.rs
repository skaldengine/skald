use super::{
    demands::{self, Lacks},
    role::Role,
    words::{missing_words, old_driver},
};
use anyhow::{Context, Result, bail, ensure};
use ash::{khr, vk};
use std::ffi::{CStr, CString};

const INTEL: u32 = 0x8086;

#[derive(Clone, Debug, Default)]
pub struct Limits {
    pub name: String,
    pub vendor: u32,
    pub driver: String,
    pub vram: u64,
    pub built_in: bool,
    pub scratch_align: u64,
    pub timestamp_ns: f64,
    pub ray_handle: [u64; 3],
    pub eight: bool,
    pub places: u32,
    pub plain: bool,
}
impl Limits {
    pub fn is_small(&self) -> bool {
        self.built_in && self.vram < 6 << 30
    }
}

#[derive(Clone, Copy)]
pub(super) struct SideFamily {
    pub family: u32,
    pub queues: u32,
}

pub(super) struct Card {
    pub phys: vk::PhysicalDevice,
    pub family: u32,
    pub side: Option<SideFamily>,
    pub exts: Vec<CString>,
    pub lacks: Lacks,
    pub role: Option<Role>,
    name: String,
    vram: u64,
    props: vk::PhysicalDeviceProperties,
}
impl Card {
    pub fn best(instance: &ash::Instance) -> Result<Self> {
        let mut best: Option<(Rank, Self)> = None;
        let mut missing = vec![];
        let role = Role::wanted()?;
        for (phys, name) in asked(instance)? {
            let props = unsafe { instance.get_physical_device_properties(phys) };
            let exts = match extensions(instance, phys, role.as_ref()) {
                Ok(e) => e,
                Err(e) => {
                    missing.push(format!("{name} does not answer: {e}."));
                    continue;
                }
            };
            if props.api_version < vk::API_VERSION_1_3 {
                missing.push(old_driver(&name, props.vendor_id));
                continue;
            }
            let lacks = demands::lacks(instance, phys, &exts, role.as_ref());
            if !lacks.base.is_empty() {
                missing.push(format!("{name} lacks {}.", missing_words(&lacks.base)));
                continue;
            }
            let vram = vram(instance, phys);
            let score = rank(props.device_type, borrowed(instance, phys), way(&lacks), vram);
            if best.as_ref().is_none_or(|(s, _)| *s < score) {
                let role = role.clone();
                best = Some((score, Self { phys, family: 0, side: None, exts, lacks, role, name, vram, props }));
            }
        }
        let Some((_, card)) = best else {
            bail!(
                "No suitable graphics card found. Skald needs Vulkan 1.3 (GTX 900, RX 400, Intel HD 600 or newer), and \
                 3D games show everything from RTX 20, RX 6000 and Arc A on. {}",
                if missing.is_empty() {
                    "Vulkan finds no card at all here: install or update the graphics driver.".into()
                } else {
                    missing.join(" ")
                }
            )
        };
        let most = card.role.as_ref().map_or(u32::MAX, Role::side_queues);
        Ok(Self { family: family(instance, card.phys)?, side: side(instance, card.phys, most), ..card })
    }

    pub fn limits(&self, instance: &ash::Instance) -> Result<Limits> {
        let mut asp = vk::PhysicalDeviceAccelerationStructurePropertiesKHR::default();
        let mut drv = vk::PhysicalDeviceDriverProperties::default();
        let mut rp = vk::PhysicalDeviceRayTracingPipelinePropertiesKHR::default();
        let mut wide = vk::PhysicalDeviceSubgroupSizeControlProperties::default();
        let mut v11 = vk::PhysicalDeviceVulkan11Properties::default();
        let mut p2 =
            vk::PhysicalDeviceProperties2::default().push_next(&mut drv).push_next(&mut wide).push_next(&mut v11);
        let has = |n: &CStr| self.exts.iter().any(|e| e.as_c_str() == n);
        if has(khr::acceleration_structure::NAME) {
            p2 = p2.push_next(&mut asp);
        }
        if has(khr::ray_tracing_pipeline::NAME) {
            p2 = p2.push_next(&mut rp);
        }
        unsafe { instance.get_physical_device_properties2(self.phys, &mut p2) };
        let role = self.role.as_ref();
        let vram = role.map_or(self.vram, |r| self.vram.min(r.vram()));
        let vendor = role.map_or(self.props.vendor_id, |r| r.vendor);
        let built_in =
            role.map_or(self.props.device_type != vk::PhysicalDeviceType::DISCRETE_GPU, |r| r.kind != "discrete");
        Ok(Limits {
            name: role.map_or_else(|| self.name.clone(), |r| r.title(&self.name)),
            vendor,
            driver: drv.driver_info_as_c_str()?.to_string_lossy().to_string(),
            vram: less(vram, std::env::var("SKALD_VRAM").ok().as_deref()),
            built_in,
            plain: plain(vendor, built_in, std::env::var("SKALD_PLAIN").ok().as_deref()),
            scratch_align: asp.min_acceleration_structure_scratch_offset_alignment.max(1) as u64,
            timestamp_ns: self.props.limits.timestamp_period as f64,
            ray_handle: [
                rp.shader_group_handle_size as u64,
                rp.shader_group_handle_alignment as u64,
                rp.shader_group_base_alignment as u64,
            ],
            places: role
                .map_or(u64::MAX, |r| r.limit("max_per_set_descriptors"))
                .min(v11.max_per_set_descriptors as u64) as u32,
            eight: role.is_none_or(|r| r.subgroup[0] == 8)
                && wide.min_subgroup_size == 8
                && wide.required_subgroup_size_stages.contains(vk::ShaderStageFlags::COMPUTE),
        })
    }
}

pub(super) fn extensions(
    instance: &ash::Instance,
    phys: vk::PhysicalDevice,
    role: Option<&Role>,
) -> Result<Vec<CString>, vk::Result> {
    let have = unsafe { instance.enumerate_device_extension_properties(phys) }?;
    let names = have.iter().filter_map(|h| Some(h.extension_name_as_c_str().ok()?.to_owned()));
    Ok(names.filter(|n| role.is_none_or(|r| r.knows(n))).collect())
}
fn way(lacks: &Lacks) -> u8 {
    match (lacks.solid.is_empty(), lacks.mesh.is_empty() && lacks.rays.is_empty()) {
        (true, true) => 2,
        (true, false) => 1,
        _ => 0,
    }
}

fn plain(vendor: u32, built_in: bool, asked: Option<&str>) -> bool {
    match asked.map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => vendor == INTEL && built_in,
    }
}
fn less(vram: u64, only: Option<&str>) -> u64 {
    only.and_then(|v| v.trim().parse::<u64>().ok()).map_or(vram, |mb| vram.min(mb.max(1024) << 20))
}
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
fn borrowed(instance: &ash::Instance, phys: vk::PhysicalDevice) -> bool {
    let mut drv = vk::PhysicalDeviceDriverProperties::default();
    let mut p = vk::PhysicalDeviceProperties2::default().push_next(&mut drv);
    unsafe { instance.get_physical_device_properties2(phys, &mut p) };
    drv.driver_id == vk::DriverId::MESA_DOZEN
}

type Rank = (bool, u8, u8, u64);
fn rank(kind: vk::PhysicalDeviceType, borrowed: bool, way: u8, vram: u64) -> Rank {
    use vk::PhysicalDeviceType as T;
    let own = match kind {
        T::DISCRETE_GPU => 2,
        T::INTEGRATED_GPU => 1,
        _ => 0,
    };
    (kind != T::CPU && !borrowed, way, own, vram)
}

pub(super) fn vram(instance: &ash::Instance, phys: vk::PhysicalDevice) -> u64 {
    let mem = unsafe { instance.get_physical_device_memory_properties(phys) };
    mem.memory_heaps_as_slice()
        .iter()
        .filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .map(|h| h.size)
        .max()
        .unwrap_or(0)
}

fn family(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Result<u32> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let want = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
    Ok(all.iter().position(|q| q.queue_flags.contains(want)).context("no graphics queue")? as u32)
}

fn side(instance: &ash::Instance, phys: vk::PhysicalDevice, most: u32) -> Option<SideFamily> {
    let all = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let fits = |f: vk::QueueFlags| f.contains(vk::QueueFlags::COMPUTE) && !f.contains(vk::QueueFlags::GRAPHICS);
    let i = all.iter().position(|q| fits(q.queue_flags) && q.timestamp_valid_bits > 0)?;
    Some(SideFamily { family: i as u32, queues: all[i].queue_count.min(3).min(most) }).filter(|s| s.queues > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::PhysicalDeviceType as T;
    #[test]
    fn a_laptop_takes_its_own_card_and_never_the_processor() {
        let gb = 1 << 30;
        let inner = rank(T::INTEGRATED_GPU, false, 2, 32 * gb);
        assert!(rank(T::DISCRETE_GPU, false, 2, 6 * gb) > inner);
        assert!(rank(T::DISCRETE_GPU, false, 1, 8 * gb) < inner);
        assert!(rank(T::DISCRETE_GPU, false, 1, 6 * gb) > rank(T::INTEGRATED_GPU, false, 1, 8 * gb));
        assert!(rank(T::CPU, false, 2, 64 * gb) < rank(T::INTEGRATED_GPU, false, 0, gb));
        assert!(rank(T::DISCRETE_GPU, true, 2, 8 * gb) < rank(T::DISCRETE_GPU, false, 2, 8 * gb));
    }
    #[test]
    fn one_half_of_the_way_with_rays_is_no_better_than_none() {
        let lacks = |mesh: &[&str], rays: &[&str]| Lacks {
            mesh: mesh.iter().map(|s| s.to_string()).collect(),
            rays: rays.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        };
        assert_eq!(way(&lacks(&[], &[])), 2);
        assert_eq!((way(&lacks(&["x"], &[])), way(&lacks(&[], &["x"])), way(&lacks(&["x"], &["x"]))), (1, 1, 1));
        assert_eq!(way(&Lacks { solid: vec!["x".into()], ..Default::default() }), 0);
    }
    #[test]
    fn small_is_a_card_in_the_processor_with_little_memory() {
        let small = |built_in, vram| Limits { built_in, vram, ..Default::default() }.is_small();
        assert!(small(true, 4_187_648_000));
        assert!(!small(true, 16 << 30) && !small(false, 4 << 30));
    }
    #[test]
    fn intel_inside_the_processor_draws_menus_in_the_plain_way() {
        assert!(plain(INTEL, true, None) && !plain(INTEL, false, None) && !plain(0x1002, true, None));
        assert!(plain(0x10de, false, Some("1")) && !plain(INTEL, true, Some(" 0 ")));
    }
    #[test]
    fn a_card_is_named_by_a_part_or_a_number() {
        let all = ["Intel(R) UHD Graphics", "NVIDIA GeForce RTX 4060 Laptop GPU"];
        assert_eq!(named(&all, "rtx"), [1]);
        assert_eq!(named(&all, " 1 "), [0]);
        assert_eq!(named(&all, "4060"), [1]);
        assert_eq!(named(&all, ""), [0, 1]);
        assert!(named(&all, "radeon").is_empty());
    }
}
