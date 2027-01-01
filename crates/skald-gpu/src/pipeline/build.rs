use super::{Blend, Kind, PipeDesc, Rays, at_work::AtWork, cold, make::Maker, note::Making, pushed::places, stand_in};
use anyhow::{Context, Result, anyhow, ensure};
use ash::vk;
use std::{collections::HashMap, sync::atomic::Ordering::Relaxed, time::Instant};

type Raw = Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>;

pub(super) enum Built {
    Plain(vk::Pipeline),
    Rays(Rays),
    Skipped,
}

const LARGE: usize = 64 << 10;

#[derive(Clone, Copy)]
pub(super) struct How {
    pub cache: vk::PipelineCache,
    pub known: bool,
    pub slow: bool,
}
pub(super) fn program(d: &PipeDesc, sum: u64) -> String {
    format!("{} [{}] {sum:016x}", d.file, d.name)
}

impl Maker {
    pub(super) fn find(&self, d: &PipeDesc, hash: &HashMap<String, u64>) -> Result<Built> {
        let known = if self.cache.is_new() { None } else { self.known(d, hash)? };
        known.map_or_else(|| self.build(d, hash), Ok)
    }
    pub(super) fn known(&self, d: &PipeDesc, hash: &HashMap<String, u64>) -> Result<Option<Built>> {
        let _busy = self.cache.busy.read();
        let known = self.gpu.limits.asks;
        let r = self.make(d, hash, How { cache: self.cache.raw, known, slow: false })?;
        self.cache.answers.fetch_or(known && r.is_some(), Relaxed);
        Ok(r)
    }
    pub(super) fn build(&self, d: &PipeDesc, hash: &HashMap<String, u64>) -> Result<Built> {
        let nothing = || format!("{} [{}]: the graphics driver made nothing", d.file, d.name);
        let turn = self.cache.now.enter((d.clone(), self.print(d, &mut hash.clone())?));
        if turn.again
            && let Some(b) = self.known(d, hash)?
        {
            return Ok(b);
        }
        if !self.cache.answers.load(Relaxed) {
            let _busy = self.cache.busy.read();
            return self.make(d, hash, How { cache: self.cache.raw, known: false, slow: false })?.with_context(nothing);
        }
        let dev = &self.gpu.dev;
        let cache = unsafe { dev.create_pipeline_cache(&Default::default(), None)? };
        let begin = Instant::now();
        let r = self.make(d, hash, How { cache, known: false, slow: false });
        if r.is_ok() {
            let _work = AtWork::on(format!("adding {} [{}], which is done, to what is stored", d.file, d.name));
            self.cache.take_in(cache, begin.elapsed());
        }
        unsafe { dev.destroy_pipeline_cache(cache, None) };
        r?.with_context(nothing)
    }
    fn make(&self, d: &PipeDesc, hash: &HashMap<String, u64>, how: How) -> Result<Option<Built>> {
        unsafe {
            let dev = &self.gpu.dev;
            let code = |e: &str, s| {
                let file = self.paths.real(d.file, e);
                if self.paths.blank { stand_in::code(file, e) } else { self.paths.code(file, e, s, hash[file]) }
            };
            let mut mods = vec![];
            let mut names = vec![];
            let mut long = 0;
            let mut addresses = 0;
            if matches!(d.kind, Kind::Rays { .. }) && self.gpu.rays.is_none() {
                for (e, s) in &d.entries {
                    code(e, *s)?;
                }
                return Ok(Some(Built::Skipped));
            }
            for (e, s) in &d.entries {
                let mut code = code(e, *s)?;
                self.gpu.accepts(&format!("{} [{e}]", d.file), &code)?;
                if let Some(nr) = cold::number(self.paths.real(d.file, e)) {
                    cold::stamp(&mut code, nr);
                }
                long += code.len();
                addresses |= places(&code);
                mods.push(dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)?);
                names.push(std::ffi::CString::new(*e)?);
            }
            log::debug!("building {} [{}]", d.file, d.name);
            let _slow = Slow(d, Instant::now());
            let what = if how.known { "looking whether it knows" } else { "making" };
            let _work = AtWork::on(format!("{what} {} [{}]", d.file, d.name));
            let program = program(d, self.sum(d, hash));
            let how = How { slow: self.care.slows(&program), ..how };
            let _making = Making::new(self.care.note(&program));
            let narrow = self.gpu.limits.eight && long > LARGE;
            let mut eight = vk::PipelineShaderStageRequiredSubgroupSizeCreateInfo::default().required_subgroup_size(8);
            let stages: Vec<_> = d
                .entries
                .iter()
                .enumerate()
                .map(|(i, (_, s))| {
                    vk::PipelineShaderStageCreateInfo::default().stage(*s).module(mods[i]).name(&names[i])
                })
                .collect();
            let r = match &d.kind {
                Kind::Rays { depth } => {
                    let r = self.link_rays(&stages, *depth, how);
                    mods.into_iter().for_each(|m| dev.destroy_shader_module(m, None));
                    let Some(r) = r.with_context(|| format!("{} [{}]", d.file, d.name))? else { return Ok(None) };
                    self.gpu.know_places(r.raw, addresses);
                    return Ok(Some(Built::Rays(r)));
                }
                Kind::Compute => dev.create_compute_pipelines(
                    how.cache,
                    &[vk::ComputePipelineCreateInfo::default()
                        .flags(self.flags(how))
                        .stage(if narrow { stages[0].push_next(&mut eight) } else { stages[0] })
                        .layout(self.gpu.layout)],
                    None,
                ),
                Kind::Graphics { colors, blend, depth, depth_write, depth_test, cull } => {
                    let ds = vk::PipelineDepthStencilStateCreateInfo::default()
                        .depth_test_enable(depth.is_some())
                        .depth_write_enable(*depth_write)
                        .depth_compare_op(*depth_test);
                    let mut ri = vk::PipelineRenderingCreateInfo::default()
                        .color_attachment_formats(colors)
                        .depth_attachment_format(depth.unwrap_or(vk::Format::UNDEFINED));
                    self.graphics(&stages, &vec![mix(*blend); colors.len()], &ds, *cull, &mut ri, how)
                }
            };
            for m in mods {
                dev.destroy_shader_module(m, None);
            }
            let made = match r {
                Err((_, vk::Result::PIPELINE_COMPILE_REQUIRED)) if how.known => return Ok(None),
                r => r.map_err(|(_, e)| anyhow!("{} [{}]: Pipeline {e:?}", d.file, d.name))?[0],
            };
            ensure!(
                made != vk::Pipeline::null(),
                "{} [{}]: the graphics driver says it is done, but it made nothing. Update the driver of the card.",
                d.file,
                d.name
            );
            self.gpu.know_places(made, addresses);
            Ok(Some(Built::Plain(made)))
        }
    }

    pub(super) fn flags(&self, how: How) -> vk::PipelineCreateFlags {
        use vk::PipelineCreateFlags as F;
        let quick = if how.slow { F::DISABLE_OPTIMIZATION } else { F::empty() };
        quick | if how.known { F::FAIL_ON_PIPELINE_COMPILE_REQUIRED } else { F::empty() }
    }
    unsafe fn graphics(
        &self,
        stages: &[vk::PipelineShaderStageCreateInfo],
        blend: &[vk::PipelineColorBlendAttachmentState],
        ds: &vk::PipelineDepthStencilStateCreateInfo,
        cull: vk::CullModeFlags,
        ri: &mut vk::PipelineRenderingCreateInfo,
        how: How,
    ) -> Raw {
        let vi = vk::PipelineVertexInputStateCreateInfo::default();
        let ia = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let vp = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let rs = vk::PipelineRasterizationStateCreateInfo::default()
            .cull_mode(cull)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);
        let mss = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(blend);
        let dy = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
        let ci = vk::GraphicsPipelineCreateInfo::default()
            .flags(self.flags(how))
            .stages(stages)
            .vertex_input_state(&vi)
            .input_assembly_state(&ia)
            .viewport_state(&vp)
            .rasterization_state(&rs)
            .multisample_state(&mss)
            .depth_stencil_state(ds)
            .color_blend_state(&cb)
            .dynamic_state(&dy)
            .layout(self.gpu.layout)
            .push_next(ri);
        unsafe { self.gpu.dev.create_graphics_pipelines(how.cache, &[ci], None) }
    }
}

fn mix(blend: Blend) -> vk::PipelineColorBlendAttachmentState {
    let all = vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA);
    let dst = match blend {
        Blend::Off => return all,
        Blend::Premul => vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
        Blend::Add => vk::BlendFactor::ONE,
        Blend::Multiply => {
            return all
                .blend_enable(true)
                .src_color_blend_factor(vk::BlendFactor::ZERO)
                .dst_color_blend_factor(vk::BlendFactor::SRC_COLOR)
                .src_alpha_blend_factor(vk::BlendFactor::ZERO)
                .dst_alpha_blend_factor(vk::BlendFactor::ONE);
        }
    };
    all.blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::ONE)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_color_blend_factor(dst)
        .dst_alpha_blend_factor(dst)
}

struct Slow<'a>(&'a PipeDesc, Instant);
impl Drop for Slow<'_> {
    fn drop(&mut self) {
        let s = self.1.elapsed().as_secs_f32();
        if s > if cold::measuring() { 1.0 } else { 5.0 } {
            log::info!("The graphics driver needed {s:.1} s for {} [{}]", self.0.file, self.0.name);
        }
    }
}
