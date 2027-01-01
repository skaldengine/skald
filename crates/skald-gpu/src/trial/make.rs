use super::{
    numbers::without_chains,
    ways::{Store, Way},
};
use crate::{
    Gpu,
    pipeline::{order::types_first, programs},
    vk,
};
use anyhow::{Result, ensure};
use std::ffi::CString;

const LARGE: usize = 16 << 10;
const ALL: vk::ShaderStageFlags = vk::ShaderStageFlags::from_raw(0x11);

pub struct Part {
    pub stage: vk::ShaderStageFlags,
    pub code: Vec<u32>,
    pub entry: CString,
}
pub struct Bench<'a> {
    gpu: &'a Gpu,
    dev: ash::Device,
    layout: vk::PipelineLayout,
    store: vk::PipelineCache,
    way: Way,
}
impl<'a> Bench<'a> {
    pub fn new(gpu: &'a Gpu, way: Way) -> Result<Self> {
        let dev = if way.small_device { small_device(gpu)? } else { gpu.dev.clone() };
        let layout = if way.small_table { small_table(&dev)? } else { gpu.layout };
        let mut ci = vk::PipelineCacheCreateInfo::default();
        if way.store == Store::Dangling {
            ci = ci.initial_data(&[]);
        }
        let store = match way.store {
            Store::Nothing => vk::PipelineCache::null(),
            _ => unsafe { dev.create_pipeline_cache(&ci, None)? },
        };
        Ok(Self { gpu, dev, layout, store, way })
    }
    pub fn stored(&self) -> Result<usize> {
        Ok(programs(&self.dev, self.store)?.len())
    }
    fn code(&self, p: &Part) -> Vec<u32> {
        let mut code = p.code.clone();
        if self.way.sorted {
            code = types_first(code);
        }
        if self.way.numbers {
            code = without_chains(&code).unwrap_or(code);
        }
        if self.way.older {
            code[1] = code[1].min(0x0001_0500);
        }
        code
    }
    pub fn build(&self, parts: &[Part], colors: &[vk::Format]) -> Result<vk::Pipeline> {
        let mut modules = vec![];
        for p in parts {
            let code = self.code(p);
            let ci = vk::ShaderModuleCreateInfo::default().code(&code);
            modules.push(unsafe { self.dev.create_shader_module(&ci, None)? });
        }
        let stages: Vec<_> = parts
            .iter()
            .zip(&modules)
            .map(|(p, m)| vk::PipelineShaderStageCreateInfo::default().stage(p.stage).module(*m).name(&p.entry))
            .collect();
        let made = if parts[0].stage == vk::ShaderStageFlags::COMPUTE {
            self.compute(stages[0], parts[0].code.len() > LARGE)
        } else {
            self.graphics(&stages, colors)
        };
        modules.into_iter().for_each(|m| unsafe { self.dev.destroy_shader_module(m, None) });
        let made = made?;
        ensure!(made != vk::Pipeline::null(), "the driver says SUCCESS, but the pipeline is empty");
        Ok(made)
    }
    fn flags(&self) -> vk::PipelineCreateFlags {
        if self.way.slow { vk::PipelineCreateFlags::DISABLE_OPTIMIZATION } else { Default::default() }
    }
    fn compute(&self, stage: vk::PipelineShaderStageCreateInfo, large: bool) -> Result<vk::Pipeline> {
        let mut eight = vk::PipelineShaderStageRequiredSubgroupSizeCreateInfo::default().required_subgroup_size(8);
        let stage = if large && self.gpu.limits.eight { stage.push_next(&mut eight) } else { stage };
        let ci = vk::ComputePipelineCreateInfo::default().flags(self.flags()).stage(stage).layout(self.layout);
        Ok(unsafe { self.dev.create_compute_pipelines(self.store, &[ci], None) }.map_err(|e| e.1)?[0])
    }
    fn graphics(&self, stages: &[vk::PipelineShaderStageCreateInfo], colors: &[vk::Format]) -> Result<vk::Pipeline> {
        use vk::BlendFactor as B;
        let (w, whole) =
            (self.way, vk::Rect2D { offset: Default::default(), extent: vk::Extent2D { width: 64, height: 64 } });
        let view = [vk::Viewport { width: 64.0, height: 64.0, max_depth: 1.0, ..Default::default() }];
        let cut = [whole];
        let vi = vk::PipelineVertexInputStateCreateInfo::default();
        let ia = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let mut vp = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        if w.fixed {
            vp = vp.viewports(&view).scissors(&cut);
        }
        let rs = vk::PipelineRasterizationStateCreateInfo::default()
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);
        let ms = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let ds = vk::PipelineDepthStencilStateCreateInfo::default().depth_compare_op(vk::CompareOp::ALWAYS);
        let mixes =
            |f: &vk::Format| w.blend && !matches!(*f, vk::Format::R32G32B32A32_UINT | vk::Format::R32G32B32A32_SINT);
        let mix = |f: &vk::Format| {
            vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(mixes(f))
                .src_color_blend_factor(B::ONE)
                .src_alpha_blend_factor(B::ONE)
                .dst_color_blend_factor(B::ONE_MINUS_SRC_ALPHA)
                .dst_alpha_blend_factor(B::ONE_MINUS_SRC_ALPHA)
        };
        let blend: Vec<_> = colors.iter().map(mix).collect();
        let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend);
        let dy = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
        let mut ri = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(colors);
        let mut ci = vk::GraphicsPipelineCreateInfo::default()
            .flags(self.flags())
            .stages(stages)
            .vertex_input_state(&vi)
            .input_assembly_state(&ia)
            .viewport_state(&vp)
            .rasterization_state(&rs)
            .multisample_state(&ms)
            .color_blend_state(&cb)
            .layout(self.layout);
        if w.depth {
            ci = ci.depth_stencil_state(&ds);
        }
        if !w.fixed {
            ci = ci.dynamic_state(&dy);
        }
        ci = if w.pass { ci.render_pass(self.pass(colors)?) } else { ci.push_next(&mut ri) };
        Ok(unsafe { self.dev.create_graphics_pipelines(self.store, &[ci], None) }.map_err(|e| e.1)?[0])
    }
    fn pass(&self, colors: &[vk::Format]) -> Result<vk::RenderPass> {
        let layout = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
        let one = |f: &vk::Format| {
            vk::AttachmentDescription::default()
                .format(*f)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .final_layout(layout)
        };
        let all: Vec<_> = colors.iter().map(one).collect();
        let uses: Vec<_> = (0..all.len()).map(|i| vk::AttachmentReference { attachment: i as u32, layout }).collect();
        let sub = [vk::SubpassDescription::default().color_attachments(&uses)];
        let ci = vk::RenderPassCreateInfo::default().attachments(&all).subpasses(&sub);
        Ok(unsafe { self.dev.create_render_pass(&ci, None)? })
    }
}

fn small_device(gpu: &Gpu) -> Result<ash::Device> {
    let mut v11 = vk::PhysicalDeviceVulkan11Features::default().shader_draw_parameters(true);
    let mut v12 = vk::PhysicalDeviceVulkan12Features::default()
        .buffer_device_address(true)
        .descriptor_indexing(true)
        .runtime_descriptor_array(true)
        .scalar_block_layout(true);
    let mut v13 = vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true).maintenance4(true);
    let core =
        vk::PhysicalDeviceFeatures::default().shader_int64(true).shader_sampled_image_array_dynamic_indexing(true);
    let mut all = vk::PhysicalDeviceFeatures2::default()
        .features(core)
        .push_next(&mut v11)
        .push_next(&mut v12)
        .push_next(&mut v13);
    let queue = [vk::DeviceQueueCreateInfo::default().queue_family_index(gpu.family).queue_priorities(&[1.0])];
    let ci = vk::DeviceCreateInfo::default().queue_create_infos(&queue).push_next(&mut all);
    Ok(unsafe { gpu.instance.create_device(gpu.phys, &ci, None)? })
}
fn small_table(dev: &ash::Device) -> Result<vk::PipelineLayout> {
    let row = |at, kind, n| {
        vk::DescriptorSetLayoutBinding::default().binding(at).descriptor_type(kind).descriptor_count(n).stage_flags(ALL)
    };
    let rows = [row(0, vk::DescriptorType::SAMPLED_IMAGE, 64), row(2, vk::DescriptorType::SAMPLER, 16)];
    let push = [vk::PushConstantRange { stage_flags: ALL, offset: 0, size: 128 }];
    unsafe {
        let set =
            [dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&rows), None)?];
        let ci = vk::PipelineLayoutCreateInfo::default().set_layouts(&set).push_constant_ranges(&push);
        Ok(dev.create_pipeline_layout(&ci, None)?)
    }
}
