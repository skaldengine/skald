use super::formats::flags;
use anyhow::{Context, Result};
use ash::vk;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, ffi::CStr};

const CARDS: [(&str, &str); 3] = [
    ("hd620", include_str!("../../cards/hd620.toml")),
    ("gtx1060", include_str!("../../cards/gtx1060.toml")),
    ("uhd", include_str!("../../cards/uhd.toml")),
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Role {
    pub source: String,
    pub name: String,
    pub kind: String,
    pub vendor: u32,
    pub device: u32,
    pub driver: String,
    pub vulkan: String,
    pub heaps: Vec<(u64, bool)>,
    pub queues: Vec<(u32, String)>,
    pub present: Vec<String>,
    pub subgroup: [u32; 2],
    pub least: bool,
    pub group: [u32; 3],
    pub extensions: Vec<String>,
    pub features: Vec<String>,
    pub limits: BTreeMap<String, u64>,
    pub formats: BTreeMap<String, String>,
}
impl Role {
    pub fn wanted() -> Result<Option<Self>> {
        let name = std::env::var("SKALD_AS").unwrap_or_default();
        if name.trim().is_empty() { Ok(None) } else { Self::named(name.trim()).map(Some) }
    }
    pub fn named(name: &str) -> Result<Self> {
        let card = CARDS.iter().find(|c| c.0.eq_ignore_ascii_case(name)).with_context(|| {
            let known: Vec<_> = CARDS.iter().map(|c| c.0).collect();
            format!("SKALD_AS asks for the card '{name}', but Skald can only play these: {}.", known.join(", "))
        })?;
        toml::from_str(card.1).with_context(|| format!("the description of the card '{}' is broken", card.0))
    }
    pub fn title(&self, host: &str) -> String {
        format!("{} (played by {host})", self.name)
    }
    pub fn can(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f == feature)
    }
    pub fn knows(&self, extension: &CStr) -> bool {
        self.extensions.iter().any(|e| e.as_bytes() == extension.to_bytes())
    }
    pub fn shows(&self, mode: vk::PresentModeKHR) -> bool {
        let mode = format!("{mode:?}");
        self.present.contains(&mode)
    }
    pub fn limit(&self, name: &str) -> u64 {
        self.limits[name]
    }
    pub fn vram(&self) -> u64 {
        self.heaps.iter().filter(|h| h.1).map(|h| h.0).max().unwrap_or(0)
    }
    pub fn side_queues(&self) -> u32 {
        let fits = |q: &&(u32, String)| q.1.contains("compute") && !q.1.contains("graphics");
        self.queues.iter().find(fits).map_or(0, |q| q.0)
    }
    pub fn format(&self, format: vk::Format, have: vk::FormatFeatureFlags) -> vk::FormatFeatureFlags {
        let name = format!("{format:?}");
        let mine = self.formats.get(&name).map_or(vk::FormatFeatureFlags::empty(), |l| flags(l));
        have & (mine | !flags("SLWACBD"))
    }
    pub fn edge(&self, ty: vk::ImageType) -> u32 {
        let name = match ty {
            vk::ImageType::TYPE_1D => "max_image_dimension1_d",
            vk::ImageType::TYPE_3D => "max_image_dimension3_d",
            _ => "max_image_dimension2_d",
        };
        self.limit(name) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::FormatFeatureFlags as F;

    fn both() -> [Role; 2] {
        ["hd620", "GTX1060"].map(|n| Role::named(n).unwrap())
    }
    #[test]
    fn numbers_are_those_of_the_reports() {
        let [hd, gtx] = both();
        assert_eq!((hd.vram() >> 20, gtx.vram() >> 20), (4030, 6031));
        assert_eq!((hd.side_queues(), gtx.side_queues()), (0, 8));
        assert_eq!((hd.edge(vk::ImageType::TYPE_2D), gtx.edge(vk::ImageType::TYPE_3D)), (16384, 16384));
        assert_eq!((hd.limit("max_compute_shared_memory_size"), hd.group), (32768, [1024, 1024, 64]));
        assert_eq!((hd.subgroup, gtx.subgroup), ([8, 32], [32, 32]));
        assert!(hd.source.contains("54417") && gtx.source.contains("52505"));
    }
    #[test]
    fn a_file_a_card_wrote_about_itself_can_be_played() {
        let r = Role::named("uhd").unwrap();
        assert!(r.source.starts_with("skald doctor --card"));
        assert_eq!((r.device, r.subgroup, r.side_queues(), r.vram()), (0x9a78, [8, 32], 0, 4187648000));
        assert_eq!((r.limit("max_per_set_descriptors"), r.limit("max_push_constants_size")), (6159, 256));
        assert!(r.can("shader_float16") && r.can("timeline_semaphore") && r.shows(vk::PresentModeKHR::FIFO));
        assert!(!r.knows(c"VK_EXT_mesh_shader") && !r.knows(c"VK_KHR_acceleration_structure"));
    }
    #[test]
    fn a_card_hides_what_the_real_one_lacks() {
        let [hd, gtx] = both();
        assert!(!hd.can("shader_storage_image_read_without_format") && hd.can("shader_float16"));
        assert!(gtx.can("shader_storage_image_read_without_format") && !gtx.can("shader_float16"));
        assert!(!hd.knows(c"VK_KHR_acceleration_structure") && gtx.knows(c"VK_KHR_acceleration_structure"));
        for r in [&hd, &gtx] {
            assert!(!r.knows(c"VK_EXT_mesh_shader") && !r.knows(c"VK_KHR_ray_query"));
            assert!(r.knows(c"VK_KHR_swapchain") && r.knows(c"VK_EXT_memory_budget"));
        }
        assert!(!hd.shows(vk::PresentModeKHR::MAILBOX) && hd.shows(vk::PresentModeKHR::FIFO));
        assert!(gtx.shows(vk::PresentModeKHR::MAILBOX));
    }
    #[test]
    fn formats_lose_only_what_the_real_card_cannot_do() {
        let [hd, _] = both();
        let all = F::SAMPLED_IMAGE | F::STORAGE_IMAGE | F::STORAGE_IMAGE_ATOMIC | F::SAMPLED_IMAGE_FILTER_MINMAX;
        assert_eq!(hd.format(vk::Format::R16G16_SFLOAT, all), all & !F::STORAGE_IMAGE_ATOMIC);
        assert_eq!(hd.format(vk::Format::R32_SFLOAT, all), all);
        assert_eq!(hd.format(vk::Format::D32_SFLOAT, all), F::SAMPLED_IMAGE | F::SAMPLED_IMAGE_FILTER_MINMAX);
        assert_eq!(hd.format(vk::Format::R64_UINT, all), F::SAMPLED_IMAGE_FILTER_MINMAX);
    }
    #[test]
    fn a_card_nobody_described_is_an_error() {
        let e = Role::named("riva128").unwrap_err().to_string();
        assert_eq!(e, "SKALD_AS asks for the card 'riva128', but Skald can only play these: hd620, gtx1060, uhd.");
    }
}
