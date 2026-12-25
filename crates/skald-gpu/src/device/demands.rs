use super::{formats, role::Role};
use ash::{ext, khr, vk};
use std::ffi::{CStr, CString};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts<T> {
    pub base: T,
    pub solid: T,
    pub mesh: T,
    pub rays: T,
}
pub type Lacks = Parts<Vec<String>>;
impl Lacks {
    pub fn all(&self) -> Vec<String> {
        [&self.base, &self.solid, &self.mesh, &self.rays].into_iter().flatten().cloned().collect()
    }
}

const MESH: [&CStr; 1] = [ext::mesh_shader::NAME];
const RAYS: [&CStr; 3] = [khr::ray_query::NAME, khr::acceleration_structure::NAME, khr::deferred_host_operations::NAME];
const LEAST: &str = "sampler_filter_minmax";

macro_rules! demand {
    ($name:ident, $type:ty, $($part:ident [$($flag:ident),* $(,)?]),* $(,)?) => {
        pub(super) struct $name;
        impl $name {
            pub(super) fn on(want: &Parts<bool>) -> $type {
                <$type>::default()$($(.$flag(want.$part))*)*
            }
            fn lacks(have: &$type, may: &dyn Fn(&str) -> bool, out: &mut Lacks) {
                $($(if have.$flag == 0 || !may(stringify!($flag)) {
                    out.$part.push(stringify!($flag).to_string());
                })*)*
            }
            fn given(name: &str, want: &Parts<bool>) -> Option<bool> {
                $($(if name == stringify!($flag) {
                    return Some(want.$part);
                })*)*
                None
            }
        }
    };
}
demand!(
    Core,
    vk::PhysicalDeviceFeatures,
    base [
        shader_storage_image_write_without_format,
        sampler_anisotropy,
        independent_blend,
        texture_compression_bc,
        shader_sampled_image_array_dynamic_indexing,
        shader_storage_image_array_dynamic_indexing,
        shader_int64,
    ],
    solid [shader_int16, multi_draw_indirect, geometry_shader],
);
demand!(
    V11,
    vk::PhysicalDeviceVulkan11Features<'static>,
    base[shader_draw_parameters],
    solid[storage_buffer16_bit_access],
);
demand!(
    V12,
    vk::PhysicalDeviceVulkan12Features<'static>,
    base [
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
    solid [
        shader_storage_image_array_non_uniform_indexing,
        draw_indirect_count,
        storage_buffer8_bit_access,
        shader_int8,
        vulkan_memory_model,
        vulkan_memory_model_device_scope,
        sampler_filter_minmax,
    ],
    rays [shader_float16],
);
demand!(
    V13,
    vk::PhysicalDeviceVulkan13Features<'static>,
    base [dynamic_rendering, synchronization2, maintenance4, shader_demote_to_helper_invocation, subgroup_size_control],
);
demand!(Mesh, vk::PhysicalDeviceMeshShaderFeaturesEXT<'static>, mesh [mesh_shader, task_shader]);
demand!(
    Accel,
    vk::PhysicalDeviceAccelerationStructureFeaturesKHR<'static>,
    rays [acceleration_structure, descriptor_binding_acceleration_structure_update_after_bind],
);
demand!(Query, vk::PhysicalDeviceRayQueryFeaturesKHR<'static>, rays[ray_query]);

pub(super) fn extensions(want: &Parts<bool>) -> Vec<&'static CStr> {
    let mesh = if want.mesh { &MESH[..] } else { &[] };
    let rays = if want.rays { &RAYS[..] } else { &[] };
    [mesh, rays].concat()
}
pub(crate) fn is_off(name: &str, want: &Parts<bool>) -> bool {
    let lists = [Core::given, V11::given, V12::given, V13::given, Mesh::given, Accel::given, Query::given];
    lists.iter().find_map(|l| l(name, want)) == Some(false)
}

pub(super) fn lacks(
    instance: &ash::Instance,
    phys: vk::PhysicalDevice,
    known: &[CString],
    role: Option<&Role>,
) -> Lacks {
    let missing = |all: &[&CStr]| -> Vec<String> {
        let gone = all.iter().filter(|n| !known.iter().any(|k| k.as_c_str() == **n));
        gone.map(|n| n.to_string_lossy().to_string()).collect()
    };
    let mut out = Lacks { mesh: missing(&MESH), rays: missing(&RAYS), ..Default::default() };
    let (mesh, rays) = (out.mesh.is_empty(), out.rays.is_empty());
    let (mut v11, mut v12, mut v13) = Default::default();
    let (mut ms, mut asf, mut rq) = Default::default();
    let mut f = vk::PhysicalDeviceFeatures2::default().push_next(&mut v11).push_next(&mut v12).push_next(&mut v13);
    if mesh {
        f = f.push_next(&mut ms);
    }
    if rays {
        f = f.push_next(&mut asf).push_next(&mut rq);
    }
    unsafe { instance.get_physical_device_features2(phys, &mut f) };
    let core = f.features;
    let may = |name: &str| role.is_none_or(|r| r.can(name));
    Core::lacks(&core, &may, &mut out);
    V11::lacks(&v11, &may, &mut out);
    V12::lacks(&v12, &may, &mut out);
    V13::lacks(&v13, &may, &mut out);
    if mesh {
        Mesh::lacks(&ms, &may, &mut out);
    }
    if rays {
        Accel::lacks(&asf, &may, &mut out);
        Query::lacks(&rq, &may, &mut out);
    }
    if !out.solid.iter().any(|l| l == LEAST) && !formats::finds_least(instance, phys, role) {
        out.solid.push(LEAST.into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(name: &str) -> Lacks {
        let role = Role::named(name).unwrap();
        let may = |n: &str| role.can(n);
        let everything = Parts { base: true, solid: true, mesh: true, rays: true };
        let mut out = Lacks::default();
        Core::lacks(&Core::on(&everything), &may, &mut out);
        V11::lacks(&V11::on(&everything), &may, &mut out);
        V12::lacks(&V12::on(&everything), &may, &mut out);
        V13::lacks(&V13::on(&everything), &may, &mut out);
        Mesh::lacks(&Mesh::on(&everything), &may, &mut out);
        Accel::lacks(&Accel::on(&everything), &may, &mut out);
        Query::lacks(&Query::on(&everything), &may, &mut out);
        out
    }
    #[test]
    fn the_old_cards_have_all_that_3d_needs_without_mesh_shaders_and_rays() {
        for name in ["hd620", "gtx1060", "uhd"] {
            let l = played(name);
            assert!(l.base.is_empty() && l.solid.is_empty(), "{name}: {l:?}");
            assert_eq!(l.mesh, ["mesh_shader", "task_shader"], "{name}");
            assert!(l.rays.iter().any(|r| r == "ray_query"), "{name}: {l:?}");
        }
        assert_eq!(played("gtx1060").rays, ["shader_float16", "ray_query"]);
        assert!(["hd620", "uhd"].iter().all(|n| !played(n).rays.iter().any(|r| r == "shader_float16")));
    }
    #[test]
    fn a_part_that_is_off_asks_for_nothing() {
        let want = Parts { base: true, solid: true, ..Default::default() };
        assert_eq!(V12::on(&want).shader_float16, 0);
        assert_eq!((V12::on(&want).shader_int8, V12::on(&want).timeline_semaphore), (1, 1));
        assert_eq!((Mesh::on(&want).mesh_shader, Query::on(&want).ray_query), (0, 0));
        assert!(extensions(&want).is_empty());
        assert_eq!(extensions(&Parts { mesh: true, ..want }), MESH);
        assert_eq!(extensions(&Parts { rays: true, ..want }), RAYS);
    }
    #[test]
    fn says_what_a_device_was_not_given() {
        let want = Parts { base: true, solid: true, mesh: true, rays: false };
        assert!(is_off("ray_query", &want) && is_off("shader_float16", &want));
        assert!(!is_off("shader_int64", &want) && !is_off("mesh_shader", &want) && !is_off("logic_op", &want));
    }
}
