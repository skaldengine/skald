use super::{
    card::{Card, asked},
    formats, instance,
    role::Role,
    survey::{self, CardInfo},
};
use anyhow::{Context, Result};
use ash::vk;
use std::{collections::BTreeMap, fmt::Debug};

pub fn card_file() -> Result<String> {
    let (_entry, instance, _) = instance::open(instance::load()?, None, false, &[])?;
    let text = chosen(&instance).and_then(|phys| described(&instance, phys));
    unsafe { instance.destroy_instance(None) };
    text
}
fn chosen(instance: &ash::Instance) -> Result<vk::PhysicalDevice> {
    if let Ok(card) = Card::best(instance) {
        return Ok(card.phys);
    }
    Ok(asked(instance)?.first().context("this computer has no graphics card with a driver for Vulkan")?.0)
}
fn described(instance: &ash::Instance, phys: vk::PhysicalDevice) -> Result<String> {
    let info = survey::card(instance, phys, true, None)?;
    let version = unsafe { instance.get_physical_device_properties(phys) }.api_version;
    let has = |name: &std::ffi::CStr| info.extensions.iter().any(|e| e.as_bytes() == name.to_bytes());

    let mut v11 = vk::PhysicalDeviceVulkan11Features::default();
    let mut v12 = vk::PhysicalDeviceVulkan12Features::default();
    let mut v13 = vk::PhysicalDeviceVulkan13Features::default();
    let mut mesh = vk::PhysicalDeviceMeshShaderFeaturesEXT::default();
    let mut accel = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default();
    let mut query = vk::PhysicalDeviceRayQueryFeaturesKHR::default();
    let mut can = vk::PhysicalDeviceFeatures2::default();
    let mut p11 = vk::PhysicalDeviceVulkan11Properties::default();
    let mut p12 = vk::PhysicalDeviceVulkan12Properties::default();
    let mut p13 = vk::PhysicalDeviceVulkan13Properties::default();
    let mut most = vk::PhysicalDeviceProperties2::default();
    if version >= vk::API_VERSION_1_2 {
        can = can.push_next(&mut v11).push_next(&mut v12);
        most = most.push_next(&mut p11).push_next(&mut p12);
    }
    if version >= vk::API_VERSION_1_3 {
        can = can.push_next(&mut v13);
        most = most.push_next(&mut p13);
    }
    if has(ash::ext::mesh_shader::NAME) {
        can = can.push_next(&mut mesh);
    }
    if has(ash::khr::acceleration_structure::NAME) {
        can = can.push_next(&mut accel);
    }
    if has(ash::khr::ray_query::NAME) {
        can = can.push_next(&mut query);
    }
    unsafe {
        instance.get_physical_device_features2(phys, &mut can);
        instance.get_physical_device_properties2(phys, &mut most);
    }
    let (core, limits) = (can.features, most.properties.limits);
    let features: [&dyn Debug; 7] = [&core, &v11, &v12, &v13, &mesh, &accel, &query];
    let families = unsafe { instance.get_physical_device_queue_family_properties(phys) };
    let memory = unsafe { instance.get_physical_device_memory_properties(phys) };
    let notes = [
        format!("missing for 2D: {:?}", info.lacks.base),
        format!("missing for 3D: {:?}", info.lacks.solid),
        format!("missing for the way with mesh shaders and rays: {:?} {:?}", info.lacks.mesh, info.lacks.rays),
        format!("subgroups can: {:?}", p11.subgroup_supported_operations),
        format!("subgroups work in: {:?}", p11.subgroup_supported_stages),
        format!("subgroups of a chosen size work in: {:?}", p13.required_subgroup_size_stages),
        format!("a tick of the clock lasts {} ns", limits.timestamp_period),
        format!("bits of the clock per queue family: {:?}", list(&families, |q| q.timestamp_valid_bits)),
        format!("kinds of memory: {:?}", list(memory.memory_types_as_slice(), |t| (t.heap_index, t.property_flags))),
        "the ways to show a picture need a window and were not asked, FIFO works everywhere".into(),
    ];
    let role = Role {
        subgroup: match p13.min_subgroup_size {
            0 => [p11.subgroup_size; 2],
            least => [least, p13.max_subgroup_size],
        },
        least: p12.filter_minmax_single_component_formats == vk::TRUE,
        group: limits.max_compute_work_group_size,
        features: features.iter().flat_map(|f| flags_on(*f)).collect(),
        limits: [&limits as &dyn Debug, &p11, &p12, &p13].iter().flat_map(|p| bounds(*p)).collect(),
        formats: formats::all(instance, phys),
        ..role(info)
    };
    written(&notes, &role)
}
fn list<T, V>(all: &[T], value: impl Fn(&T) -> V) -> Vec<V> {
    all.iter().map(value).collect()
}
fn role(info: CardInfo) -> Role {
    Role {
        source: format!("skald doctor --card, Skald {}", env!("CARGO_PKG_VERSION")),
        name: info.name,
        kind: info.kind,
        vendor: info.vendor,
        device: info.device,
        driver: info.driver,
        vulkan: info.vulkan,
        heaps: info.heaps,
        queues: info.queues,
        present: vec!["FIFO".into()],
        subgroup: [0; 2],
        least: false,
        group: [0; 3],
        extensions: info.extensions,
        features: vec![],
        limits: BTreeMap::new(),
        formats: BTreeMap::new(),
    }
}
fn written(notes: &[String], role: &Role) -> Result<String> {
    let notes: String = notes.iter().map(|n| format!("# {}\n", n.replace(['\r', '\n'], " "))).collect();
    Ok(notes + &toml::to_string_pretty(role).context("could not write down what the card can do")?)
}

fn numbers(facts: &dyn Debug) -> Vec<(String, u64)> {
    let text = format!("{facts:?}");
    let words: Vec<&str> = text.split([' ', ',', '{', '}']).filter(|w| !w.is_empty()).collect();
    let number =
        |w: &str| w.parse::<u64>().ok().or_else(|| w.parse::<f64>().ok().filter(|v| *v >= 0.0).map(|v| v as u64));
    words.windows(2).filter_map(|w| Some((w[0].strip_suffix(':')?.to_string(), number(w[1])?))).collect()
}
fn flags_on(facts: &dyn Debug) -> Vec<String> {
    numbers(facts).into_iter().filter(|n| n.1 == 1).map(|n| n.0).collect()
}
fn bounds(facts: &dyn Debug) -> Vec<(String, u64)> {
    let all = numbers(facts).into_iter();
    all.filter(|n| n.0.starts_with("max_") || n.0.starts_with("min_"))
        .map(|n| (n.0, n.1.min(i64::MAX as u64)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_is_on_and_how_far_it_goes() {
        let v12 = vk::PhysicalDeviceVulkan12Features::default().shader_int8(true).timeline_semaphore(true);
        assert_eq!(flags_on(&v12), ["shader_int8", "timeline_semaphore"]);
        let limits = vk::PhysicalDeviceLimits {
            max_image_dimension2_d: 16384,
            max_sampler_anisotropy: 16.0,
            max_per_stage_resources: u32::MAX,
            min_texel_offset: -8,
            timestamp_period: 52.0,
            ..Default::default()
        };
        let found: BTreeMap<_, _> = bounds(&limits).into_iter().collect();
        assert_eq!((found["max_image_dimension2_d"], found["max_sampler_anisotropy"]), (16384, 16));
        assert_eq!(found["max_per_stage_resources"], u32::MAX as u64);
        assert!(!found.contains_key("min_texel_offset") && !found.contains_key("timestamp_period"));
        let whole = vk::PhysicalDeviceVulkan13Properties { max_buffer_size: u64::MAX, ..Default::default() };
        assert!(bounds(&whole).contains(&("max_buffer_size".into(), i64::MAX as u64)));
    }
    #[test]
    fn asks_for_every_limit_the_known_cards_have() {
        let limits = vk::PhysicalDeviceLimits::default();
        let v11 = vk::PhysicalDeviceVulkan11Properties::default();
        let v13 = vk::PhysicalDeviceVulkan13Properties::default();
        let facts: [&dyn Debug; 3] = [&limits, &v11, &v13];
        let found: BTreeMap<_, _> = facts.iter().flat_map(|f| bounds(*f)).collect();
        for name in Role::named("hd620").unwrap().limits.keys() {
            assert!(found.contains_key(name), "{name}");
        }
        assert!(found.contains_key("max_per_set_descriptors"));
    }
    #[test]
    fn what_is_written_can_be_played() {
        let mut role = Role::named("hd620").unwrap();
        role.name = "A \"card\" \\ of mine".into();
        let text = written(&["missing: []\nnothing".into()], &role).unwrap();
        assert!(text.starts_with("# missing: [] nothing\n"), "{text}");
        let again: Role = toml::from_str(&text).unwrap();
        assert_eq!((&again.name, again.vram(), &again.limits), (&role.name, role.vram(), &role.limits));
        assert!(again.can("shader_float16") && again.knows(c"VK_KHR_swapchain"));
        assert_eq!(again.formats, role.formats);
    }
}
