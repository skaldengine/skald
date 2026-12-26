use crate::{Card, Shaders, formats};
use anyhow::Result;
use skald_draw::{Depth, Does, Draw, Format, Pass, Slot, Step, Target};
use wgpu::*;

pub const BUFFERS: u32 = 16;

pub enum Pipe {
    Compute(ComputePipeline),
    Draw(RenderPipeline),
}

pub fn is_own(pass: &Pass, buffer: usize) -> bool {
    pass.steps.iter().any(|s| s.writes.contains(&Slot::Buffer(buffer)))
}

pub fn layout(device: &Device, pass: &Pass, step: &Step) -> BindGroupLayout {
    let visibility = match step.does {
        Does::Compute { .. } => ShaderStages::COMPUTE,
        Does::Raster { .. } => ShaderStages::VERTEX_FRAGMENT,
    };
    let view_dimension = TextureViewDimension::D2;
    let one = |slot: &Slot, writes: bool| {
        let (binding, ty) = match *slot {
            Slot::Image(i) if writes => {
                let (access, format) = (StorageTextureAccess::WriteOnly, formats::raw(pass.images[i].1));
                (i as u32, BindingType::StorageTexture { access, format, view_dimension })
            }
            Slot::Image(i) => {
                let sample_type = formats::sampled(pass.images[i].1);
                (i as u32, BindingType::Texture { sample_type, view_dimension, multisampled: false })
            }
            Slot::Buffer(i) if is_own(pass, i) => {
                let ty = BufferBindingType::Storage { read_only: !writes };
                let ty = BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
                (BUFFERS + i as u32, ty)
            }
            Slot::Buffer(_) => return None,
        };
        Some(BindGroupLayoutEntry { binding, visibility, ty, count: None })
    };
    let reads = step.reads.iter().filter_map(|s| one(s, false));
    let entries: Vec<_> = reads.chain(step.writes.iter().filter_map(|s| one(s, true))).collect();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(step.name()), entries: &entries })
}

pub fn pipes(card: &Card, shaders: &Shaders, pass: &Pass, step: &Step, own: &BindGroupLayout) -> Result<Vec<Pipe>> {
    let device = &card.device;
    let common = [Some(&card.tables), Some(&card.shared.0), Some(own)];
    let pipeline_layout = |groups: &[Option<&BindGroupLayout>]| {
        let desc = PipelineLayoutDescriptor { label: Some(step.name()), bind_group_layouts: groups, immediate_size: 0 };
        device.create_pipeline_layout(&desc)
    };
    match &step.does {
        Does::Compute { file, entry, .. } => {
            let (layout, module) = (pipeline_layout(&common), shaders.module(device, file, entry)?);
            let desc = ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                cache: None,
            };
            Ok(vec![Pipe::Compute(device.create_compute_pipeline(&desc))])
        }
        Does::Raster { targets, depth, draws } => {
            let one = |d: &Draw| {
                let sheets = (d.sheets > 0).then(|| Some(&card.sheets[d.sheets as usize]));
                let groups: Vec<_> = common.into_iter().chain(sheets).collect();
                let on = On { pass, targets, depth };
                Ok(Pipe::Draw(raster(device, shaders, d, &on, &pipeline_layout(&groups))?))
            };
            draws.iter().map(one).collect()
        }
    }
}

struct On<'a> {
    pass: &'a Pass,
    targets: &'a [Target],
    depth: &'a Option<Depth>,
}
impl On<'_> {
    fn format(&self, slot: Slot) -> Format {
        match slot {
            Slot::Image(i) => self.pass.images[i].1,
            Slot::Buffer(i) => unreachable!("nobody draws on the buffer '{}'", self.pass.buffers[i]),
        }
    }
}

fn raster(device: &Device, shaders: &Shaders, d: &Draw, on: &On, layout: &PipelineLayout) -> Result<RenderPipeline> {
    let [corners, points] = [0, 1].map(|n| shaders.module(device, d.file, d.entries[n]));
    let color = |t: &Target| {
        let format = formats::raw(on.format(t.image));
        Some(ColorTargetState { format, blend: formats::blend(d.blend), write_mask: ColorWrites::ALL })
    };
    let targets: Vec<_> = on.targets.iter().map(color).collect();
    let depth_stencil = on.depth.map(|z| DepthStencilState {
        format: formats::raw(on.format(z.image)),
        depth_write_enabled: Some(z.writes),
        depth_compare: Some(CompareFunction::GreaterEqual),
        stencil: Default::default(),
        bias: Default::default(),
    });
    Ok(device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(d.name),
        layout: Some(layout),
        vertex: VertexState {
            module: &corners?,
            entry_point: None,
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: PrimitiveState { cull_mode: d.one_sided.then_some(Face::Back), ..Default::default() },
        depth_stencil,
        multisample: Default::default(),
        fragment: Some(FragmentState {
            module: &points?,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &targets,
        }),
        multiview_mask: None,
        cache: None,
    }))
}
