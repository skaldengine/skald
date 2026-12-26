use crate::{Blend, Kind, PipeDesc};
use ash::vk;
use skald_draw::{Does, Draw, Format, Pass, Slot};

pub fn pipe_descs(pass: &Pass) -> Vec<PipeDesc> {
    let mut out = vec![];
    for step in &pass.steps {
        match &step.does {
            Does::Compute { file, entry, .. } => out.push(PipeDesc::compute(file, entry)),
            Does::Raster { targets, depth, draws } => {
                let colors: Vec<_> = targets.iter().map(|t| vk_format(format(pass, t.image))).collect();
                let depth = depth.map(|d| (vk_format(format(pass, d.image)), d.writes));
                out.extend(draws.iter().map(|d| graphics(d, colors.clone(), depth)));
            }
        }
    }
    out
}

fn graphics(d: &Draw, colors: Vec<vk::Format>, depth: Option<(vk::Format, bool)>) -> PipeDesc {
    use vk::ShaderStageFlags as S;
    PipeDesc {
        name: d.name,
        file: d.file,
        entries: vec![(d.entries[0], S::VERTEX), (d.entries[1], S::FRAGMENT)],
        kind: Kind::Graphics {
            colors,
            blend: match d.blend {
                skald_draw::Blend::Off => Blend::Off,
                skald_draw::Blend::Premul => Blend::Premul,
                skald_draw::Blend::Add => Blend::Add,
                skald_draw::Blend::Multiply => Blend::Multiply,
            },
            depth: depth.map(|d| d.0),
            depth_write: depth.is_none_or(|d| d.1),
            depth_test: vk::CompareOp::GREATER_OR_EQUAL,
            cull: if d.one_sided { vk::CullModeFlags::BACK } else { vk::CullModeFlags::NONE },
        },
    }
}

fn format(pass: &Pass, slot: Slot) -> Format {
    match slot {
        Slot::Image(i) => pass.images[i].1,
        Slot::Buffer(i) => unreachable!("nobody draws on the buffer '{}'", pass.buffers[i]),
    }
}

pub(super) fn vk_format(f: Format) -> vk::Format {
    match f {
        Format::R8 => vk::Format::R8_UNORM,
        Format::Rg8 => vk::Format::R8G8_UNORM,
        Format::Rgba8 => vk::Format::R8G8B8A8_UNORM,
        Format::Rg16F => vk::Format::R16G16_SFLOAT,
        Format::Rgba16F => vk::Format::R16G16B16A16_SFLOAT,
        Format::Rg11b10F => vk::Format::B10G11R11_UFLOAT_PACK32,
        Format::R32F => vk::Format::R32_SFLOAT,
        Format::R32U => vk::Format::R32_UINT,
        Format::Rg32U => vk::Format::R32G32_UINT,
        Format::Depth32F => vk::Format::D32_SFLOAT,
    }
}
