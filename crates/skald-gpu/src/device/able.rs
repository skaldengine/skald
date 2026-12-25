use super::{Gpu, ImageDesc};
use anyhow::{Result, bail, ensure};
use ash::vk;
use std::collections::HashMap;

type Kind = (i32, u32, i32, u32);
type Most = ([u32; 3], u32, u32);
pub(super) type Known = HashMap<Kind, Most>;

const USES: [(vk::ImageUsageFlags, vk::FormatFeatureFlags, &str); 4] = [
    (vk::ImageUsageFlags::SAMPLED, vk::FormatFeatureFlags::SAMPLED_IMAGE, "read"),
    (vk::ImageUsageFlags::STORAGE, vk::FormatFeatureFlags::STORAGE_IMAGE, "write from a shader to"),
    (vk::ImageUsageFlags::COLOR_ATTACHMENT, vk::FormatFeatureFlags::COLOR_ATTACHMENT, "draw into"),
    (
        vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
        vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT,
        "keep the depth in",
    ),
];
const PLAIN: [vk::Format; 2] = [vk::Format::R32_UINT, vk::Format::D32_SFLOAT];

fn missing(want: vk::ImageUsageFlags, have: vk::FormatFeatureFlags) -> Option<&'static str> {
    USES.iter().find(|u| want.contains(u.0) && !have.contains(u.1)).map(|u| u.2)
}
pub(super) fn finds_least(instance: &ash::Instance, phys: vk::PhysicalDevice) -> bool {
    let f = unsafe { instance.get_physical_device_format_properties(phys, vk::Format::R32_SFLOAT) };
    f.optimal_tiling_features.contains(vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_MINMAX)
}

impl Gpu {
    pub(super) fn able(&self, d: &ImageDesc, ty: vk::ImageType, flags: vk::ImageCreateFlags) -> Result<()> {
        let kind = (d.format.as_raw(), d.usage.as_raw(), ty.as_raw(), flags.as_raw());
        let known = self.known.lock().get(&kind).copied();
        let (edge, mips, layers) = match known {
            Some(k) => k,
            None => {
                let k = self.ask_image(d, ty, flags)?;
                self.known.lock().insert(kind, k);
                k
            }
        };
        let fits = d.size.iter().zip(&edge).all(|(a, b)| a <= b);
        ensure!(
            fits && d.mips <= mips && d.layers <= layers,
            "The picture '{}' with {:?} points is too large: {} takes at most {edge:?}.",
            d.name,
            d.size,
            self.limits.name
        );
        Ok(())
    }
    fn ask_image(&self, d: &ImageDesc, ty: vk::ImageType, flags: vk::ImageCreateFlags) -> Result<Most> {
        let (i, tiling, card) = (&self.instance, vk::ImageTiling::OPTIMAL, &self.limits.name);
        let have = unsafe { i.get_physical_device_format_properties(self.phys, d.format) }.optimal_tiling_features;
        let r =
            unsafe { i.get_physical_device_image_format_properties(self.phys, d.format, ty, tiling, d.usage, flags) };
        let m = match r {
            Ok(m) => m,
            Err(vk::Result::ERROR_FORMAT_NOT_SUPPORTED) => {
                if let Some(what) = missing(d.usage, have).filter(|_| flags.is_empty()) {
                    bail!("{card} cannot {what} pictures of the format {:?}, which '{}' needs.", d.format, d.name);
                }
                log::warn!("{card} may not support the picture '{}' with the format {:?}", d.name, d.format);
                return Ok(([u32::MAX; 3], u32::MAX, u32::MAX));
            }
            Err(e) => return self.told(Err(e)),
        };
        let soft = vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
        if !have.contains(soft) && !PLAIN.contains(&d.format) {
            log::warn!("{card} cannot smooth pictures of the format {:?}: '{}' may look coarse", d.format, d.name);
        }
        let e = m.max_extent;
        Ok(([e.width, e.height, e.depth], m.max_mip_levels, m.max_array_layers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::{FormatFeatureFlags as F, ImageUsageFlags as U};
    #[test]
    fn names_the_first_thing_a_format_cannot_do() {
        let have = F::SAMPLED_IMAGE | F::COLOR_ATTACHMENT;
        assert_eq!(missing(U::SAMPLED | U::COLOR_ATTACHMENT, have), None);
        assert_eq!(missing(U::SAMPLED | U::STORAGE, have), Some("write from a shader to"));
        assert_eq!(missing(U::TRANSFER_DST, F::empty()), None);
    }
}
