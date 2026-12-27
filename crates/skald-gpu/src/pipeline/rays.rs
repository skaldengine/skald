use super::{build::How, make::Maker};
use crate::{Buffer, Gpu};
use anyhow::{Context, Result, anyhow};
use ash::vk;
use gpu_allocator::MemoryLocation;

pub struct Rays {
    pub raw: vk::Pipeline,
    pub(super) table: Buffer,
    pub(crate) parts: [vk::StridedDeviceAddressRegionKHR; 3],
}

fn groups(stages: &[vk::PipelineShaderStageCreateInfo]) -> Vec<vk::RayTracingShaderGroupCreateInfoKHR<'static>> {
    use vk::{RayTracingShaderGroupTypeKHR as T, ShaderStageFlags as S};
    let none = vk::RayTracingShaderGroupCreateInfoKHR::default()
        .general_shader(vk::SHADER_UNUSED_KHR)
        .closest_hit_shader(vk::SHADER_UNUSED_KHR)
        .any_hit_shader(vk::SHADER_UNUSED_KHR)
        .intersection_shader(vk::SHADER_UNUSED_KHR);
    let mut out: Vec<vk::RayTracingShaderGroupCreateInfoKHR> = vec![];
    for (i, s) in stages.iter().enumerate() {
        let i = i as u32;
        match s.stage {
            S::CLOSEST_HIT_KHR => out.push(none.ty(T::TRIANGLES_HIT_GROUP).closest_hit_shader(i)),
            S::ANY_HIT_KHR => match out.last_mut().filter(|g| g.closest_hit_shader != vk::SHADER_UNUSED_KHR) {
                Some(g) if g.any_hit_shader == vk::SHADER_UNUSED_KHR => g.any_hit_shader = i,
                _ => out.push(none.ty(T::TRIANGLES_HIT_GROUP).any_hit_shader(i)),
            },
            _ => out.push(none.ty(T::GENERAL).general_shader(i)),
        }
    }
    out
}

impl Maker {
    pub(super) fn link_rays(
        &self,
        stages: &[vk::PipelineShaderStageCreateInfo],
        depth: u32,
        how: How,
    ) -> Result<Option<Rays>> {
        let rt = self.gpu.rays.as_ref().context("this graphics card has no ray tracing pipelines")?;
        let groups = groups(stages);
        let ci = vk::RayTracingPipelineCreateInfoKHR::default()
            .flags(self.flags(how))
            .stages(stages)
            .groups(&groups)
            .max_pipeline_ray_recursion_depth(depth)
            .layout(self.gpu.layout);
        let made = unsafe { rt.create_ray_tracing_pipelines(vk::DeferredOperationKHR::null(), how.cache, &[ci], None) };
        let raw = match made {
            Err((_, vk::Result::PIPELINE_COMPILE_REQUIRED)) if how.known => return Ok(None),
            r => r.map_err(|(_, e)| anyhow!("Pipeline {e:?}"))?[0],
        };
        let count = |s: vk::ShaderStageFlags| stages.iter().filter(|x| x.stage == s).count();
        let miss = count(vk::ShaderStageFlags::MISS_KHR);
        let (table, parts) = self.gpu.table(raw, groups.len(), miss)?;
        Ok(Some(Rays { raw, table, parts }))
    }
}

impl Gpu {
    fn table(
        &self,
        p: vk::Pipeline,
        n: usize,
        miss: usize,
    ) -> Result<(Buffer, [vk::StridedDeviceAddressRegionKHR; 3])> {
        let rt = self.rays.as_ref().context("this graphics card has no ray tracing pipelines")?;
        let [size, step, base] = self.limits.ray_handle;
        let h = unsafe { rt.get_ray_tracing_shader_group_handles(p, 0, n as u32, n * size as usize)? };
        let stride = size.next_multiple_of(step);
        let mut at = 0;
        let mut spans = [(0, 0, 0); 3];
        for (s, (first, count)) in spans.iter_mut().zip([(0, 1), (1, miss), (1 + miss, n - 1 - miss)]) {
            *s = (at, first, count);
            at = (at + stride * count as u64).next_multiple_of(base);
        }
        let usage = vk::BufferUsageFlags::SHADER_BINDING_TABLE_KHR;
        let mut b = self.buffer_for("shader table", at + base, MemoryLocation::CpuToGpu, usage)?;
        let begin = b.addr.next_multiple_of(base) - b.addr;
        let size = size as usize;
        for (at, first, count) in spans {
            for k in 0..count {
                let to = (begin + at) as usize + k * stride as usize;
                let from = (first + k) * size;
                b.mapped()[to..to + size].copy_from_slice(&h[from..from + size]);
            }
        }
        let parts = spans.map(|(at, _, count)| {
            vk::StridedDeviceAddressRegionKHR::default()
                .device_address(if count > 0 { b.addr + begin + at } else { 0 })
                .stride(stride)
                .size(stride * count as u64)
        });
        Ok((b, parts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::ShaderStageFlags as S;

    #[test]
    fn stages_become_groups() {
        let all: Vec<_> = [S::RAYGEN_KHR, S::MISS_KHR, S::MISS_KHR, S::CLOSEST_HIT_KHR, S::ANY_HIT_KHR]
            .map(|s| vk::PipelineShaderStageCreateInfo::default().stage(s))
            .into();
        let g = groups(&all);
        assert_eq!(g.len(), 4);
        assert_eq!((g[3].closest_hit_shader, g[3].any_hit_shader), (3, 4));
        assert_eq!(g[2].general_shader, 2);
    }
}
