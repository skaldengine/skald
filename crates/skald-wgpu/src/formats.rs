use skald_draw::{Blend, Format};
use wgpu::{BlendComponent, BlendFactor as F, BlendState, TextureFormat, TextureSampleType};

pub fn raw(f: Format) -> TextureFormat {
    match f {
        Format::R8 => TextureFormat::R8Unorm,
        Format::Rg8 => TextureFormat::Rg8Unorm,
        Format::Rgba8 => TextureFormat::Rgba8Unorm,
        Format::Rg16F => TextureFormat::Rg16Float,
        Format::Rgba16F => TextureFormat::Rgba16Float,
        Format::Rg11b10F => TextureFormat::Rg11b10Ufloat,
        Format::R32F => TextureFormat::R32Float,
        Format::R32U => TextureFormat::R32Uint,
        Format::Rg32U => TextureFormat::Rg32Uint,
        Format::Depth32F => TextureFormat::Depth32Float,
    }
}

pub fn sampled(f: Format) -> TextureSampleType {
    match f {
        Format::R32U | Format::Rg32U => TextureSampleType::Uint,
        Format::Depth32F => TextureSampleType::Depth,
        Format::R32F => TextureSampleType::Float { filterable: false },
        _ => TextureSampleType::Float { filterable: true },
    }
}

pub fn blend(b: Blend) -> Option<BlendState> {
    let mix = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, ..BlendComponent::REPLACE };
    match b {
        Blend::Off => None,
        Blend::Premul => Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        Blend::Add => Some(BlendState { color: mix(F::One, F::One), alpha: mix(F::One, F::One) }),
        Blend::Multiply => Some(BlendState { color: mix(F::Zero, F::Src), alpha: mix(F::Zero, F::One) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_format_can_be_drawn_on_exactly_when_the_description_says_so() {
        use Format::*;
        for f in [R8, Rg8, Rgba8, Rg16F, Rgba16F, Rg11b10F, R32F, R32U, Rg32U] {
            let can = raw(f).guaranteed_format_features(Default::default()).allowed_usages;
            assert_eq!(can.contains(wgpu::TextureUsages::RENDER_ATTACHMENT), f.can_be_drawn(), "{f:?}");
            assert_eq!(can.contains(wgpu::TextureUsages::STORAGE_BINDING), f.can_be_written(), "{f:?}");
        }
    }
}
