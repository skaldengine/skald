use crate::{Gpu, device::is_off, missing_words};
use anyhow::{Result, ensure};
use std::collections::HashMap;

const HEADER_WORDS: usize = 5;
const WORKGROUP: u32 = 4;
const LOCAL_SIZE: u32 = 17;
const CAPABILITIES: [(u32, &str); 36] = [
    (2, "geometry_shader"),
    (3, "tessellation_shader"),
    (9, "shader_float16"),
    (10, "shader_float64"),
    (11, "shader_int64"),
    (12, "shader_buffer_int64_atomics"),
    (22, "shader_int16"),
    (25, "shader_image_gather_extended"),
    (28, "shader_uniform_buffer_array_dynamic_indexing"),
    (29, "shader_sampled_image_array_dynamic_indexing"),
    (30, "shader_storage_buffer_array_dynamic_indexing"),
    (31, "shader_storage_image_array_dynamic_indexing"),
    (32, "shader_clip_distance"),
    (33, "shader_cull_distance"),
    (35, "sample_rate_shading"),
    (39, "shader_int8"),
    (42, "shader_resource_min_lod"),
    (49, "shader_storage_image_extended_formats"),
    (55, "shader_storage_image_read_without_format"),
    (56, "shader_storage_image_write_without_format"),
    (4427, "shader_draw_parameters"),
    (4433, "storage_buffer16_bit_access"),
    (4448, "storage_buffer8_bit_access"),
    (4472, "ray_query"),
    (4479, "ray_tracing_pipeline"),
    (5016, "shader_image_int64_atomics"),
    (5283, "mesh_shader"),
    (5284, "fragment_shader_barycentric"),
    (5302, "runtime_descriptor_array"),
    (5307, "shader_sampled_image_array_non_uniform_indexing"),
    (5309, "shader_storage_image_array_non_uniform_indexing"),
    (5345, "vulkan_memory_model"),
    (5346, "vulkan_memory_model_device_scope"),
    (5347, "buffer_device_address"),
    (5379, "shader_demote_to_helper_invocation"),
    (6033, "shader_buffer_float32_atomic_add"),
];

#[derive(Debug, Default, PartialEq)]
struct Asks {
    features: Vec<&'static str>,
    group: Option<[u32; 3]>,
    shared: u64,
}
fn asks(code: &[u32]) -> Asks {
    let mut out = Asks::default();
    let mut sizes = HashMap::<u32, u64>::new();
    let mut numbers = HashMap::<u32, u32>::new();
    let mut shared = HashMap::<u32, u32>::new();
    let mut at = HEADER_WORDS;
    while let Some(first) = code.get(at) {
        let n = (first >> 16).max(1) as usize;
        let w = &code[at..(at + n).min(code.len())];
        let size = |id: &u32| sizes.get(id).copied().unwrap_or(0);
        let made = match (first & 0xffff, &w[1..]) {
            (20, [id]) => Some((*id, 4)),
            (21 | 22, [id, bits, ..]) => Some((*id, (*bits as u64).div_ceil(8))),
            (23 | 24, [id, part, count]) => Some((*id, size(part) * *count as u64)),
            (28, [id, part, count]) => Some((*id, size(part) * numbers.get(count).copied().unwrap_or(0) as u64)),
            (30, [id, parts @ ..]) => Some((*id, parts.iter().map(size).sum())),
            (59, [kind, _, WORKGROUP, ..]) => {
                out.shared += shared.get(kind).map_or(0, size);
                None
            }
            _ => None,
        };
        sizes.extend(made);
        match (first & 0xffff, &w[1..]) {
            (17, [capability]) => out.features.extend(CAPABILITIES.iter().find(|c| c.0 == *capability).map(|c| c.1)),
            (16, [_, LOCAL_SIZE, x, y, z]) => out.group = Some([*x, *y, *z]),
            (32, [id, WORKGROUP, part]) => shared.extend([(*id, *part)]),
            (43, [_, id, value, ..]) => numbers.extend([(*id, *value)]),
            _ => {}
        }
        at += n;
    }
    out
}

impl Gpu {
    pub(super) fn accepts(&self, shader: &str, code: &[u32]) -> Result<()> {
        let Some(role) = &self.role else { return Ok(()) };
        let (a, card, parts) = (asks(code), &role.name, self.extras.parts());
        let lacks: Vec<_> = a.features.into_iter().filter(|f| !role.can(f) || is_off(f, &parts)).collect();
        ensure!(lacks.is_empty(), "{shader} needs {}, which Skald does not have on {card}.", missing_words(&lacks));
        let group = a.group.unwrap_or([1; 3]);
        let points: u64 = group.iter().map(|g| *g as u64).product();
        let most = role.limit("max_compute_work_group_invocations");
        let fits = points <= most && group.iter().zip(&role.group).all(|(a, b)| a <= b);
        ensure!(fits, "{shader} computes {group:?} points at once, {card} takes at most {most} in {:?}.", role.group);
        let most = role.limit("max_compute_shared_memory_size");
        ensure!(a.shared <= most, "{shader} shares {} bytes in a group, {card} takes at most {most}.", a.shared);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(all: &[&[u32]]) -> Vec<u32> {
        let mut code = vec![0x0723_0203, 0x0001_0600, 0, 60, 0];
        for one in all {
            code.push((one.len() as u32) << 16 | one[0]);
            code.extend(&one[1..]);
        }
        code
    }
    #[test]
    fn reads_what_a_shader_asks_for() {
        let code = module(&[
            &[17, 1],
            &[17, 9],
            &[17, 4472],
            &[16, 1, 17, 8, 8, 1],
            &[21, 2, 32, 0],
            &[22, 3, 32],
            &[23, 4, 3, 4],
            &[43, 2, 5, 100],
            &[28, 6, 4, 5],
            &[30, 7, 6, 3],
            &[32, 8, 4, 7],
            &[32, 9, 7, 7],
            &[59, 8, 10, 4],
            &[59, 9, 11, 7],
        ]);
        let a = asks(&code);
        assert_eq!(a.features, ["shader_float16", "ray_query"]);
        assert_eq!((a.group, a.shared), (Some([8, 8, 1]), 1604));
    }
    #[test]
    fn a_broken_file_ends_the_reading() {
        assert_eq!(asks(&[]), Asks::default());
        assert_eq!(asks(&[0, 0, 0, 0, 0, 9 << 16 | 17, 9]).group, None);
        assert_eq!(asks(&[0, 0, 0, 0, 0, 17]), Asks::default());
    }
}
