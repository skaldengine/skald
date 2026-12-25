use super::role::Role;
use ash::vk::{self, Format as F, FormatFeatureFlags as Can};
use std::collections::BTreeMap;

const ABILITIES: [(char, Can, &str); 7] = [
    ('S', Can::SAMPLED_IMAGE, "read"),
    ('L', Can::SAMPLED_IMAGE_FILTER_LINEAR, "smooth"),
    ('W', Can::STORAGE_IMAGE, "write"),
    ('A', Can::STORAGE_IMAGE_ATOMIC, "atomic"),
    ('C', Can::COLOR_ATTACHMENT, "draw"),
    ('B', Can::COLOR_ATTACHMENT_BLEND, "blend"),
    ('D', Can::DEPTH_STENCIL_ATTACHMENT, "depth"),
];
const USED: [F; 22] = [
    F::R8_UNORM,
    F::R8G8_UNORM,
    F::R8G8B8A8_UNORM,
    F::R8G8B8A8_SRGB,
    F::B8G8R8A8_UNORM,
    F::A2B10G10R10_UNORM_PACK32,
    F::B10G11R11_UFLOAT_PACK32,
    F::R16_UNORM,
    F::R16_SFLOAT,
    F::R16G16_SFLOAT,
    F::R16G16B16A16_UNORM,
    F::R16G16B16A16_SFLOAT,
    F::R32_UINT,
    F::R32_SFLOAT,
    F::R32G32_SFLOAT,
    F::R32G32B32A32_SFLOAT,
    F::D32_SFLOAT,
    F::BC4_UNORM_BLOCK,
    F::BC5_UNORM_BLOCK,
    F::BC6H_UFLOAT_BLOCK,
    F::BC7_UNORM_BLOCK,
    F::BC7_SRGB_BLOCK,
];

pub(super) fn flags(letters: &str) -> Can {
    ABILITIES.iter().filter(|a| letters.contains(a.0)).fold(Can::empty(), |all, a| all | a.1)
}
fn letters(can: Can) -> String {
    ABILITIES.iter().filter(|a| can.contains(a.1)).map(|a| a.0).collect()
}
fn words(can: Can) -> String {
    let all: Vec<_> = ABILITIES.iter().filter(|a| can.contains(a.1)).map(|a| a.2).collect();
    if all.is_empty() { "nothing".into() } else { all.join(", ") }
}
pub(super) fn abilities(instance: &ash::Instance, phys: vk::PhysicalDevice, f: F, role: Option<&Role>) -> Can {
    let have = unsafe { instance.get_physical_device_format_properties(phys, f) }.optimal_tiling_features;
    role.map_or(have, |r| r.format(f, have))
}
pub(super) fn list(instance: &ash::Instance, phys: vk::PhysicalDevice, role: Option<&Role>) -> Vec<(String, String)> {
    USED.iter().map(|f| (format!("{f:?}"), words(abilities(instance, phys, *f, role)))).collect()
}
pub(super) fn all(instance: &ash::Instance, phys: vk::PhysicalDevice) -> BTreeMap<String, String> {
    let every = (F::R4G4_UNORM_PACK8.as_raw()..=F::ASTC_12X12_SRGB_BLOCK.as_raw()).map(F::from_raw);
    let rows = every.map(|f| (format!("{f:?}"), letters(abilities(instance, phys, f, None))));
    rows.filter(|r| !r.1.is_empty()).collect()
}
pub(super) fn finds_least(instance: &ash::Instance, phys: vk::PhysicalDevice, role: Option<&Role>) -> bool {
    role.is_none_or(|r| r.least)
        && abilities(instance, phys, F::R32_SFLOAT, role).contains(Can::SAMPLED_IMAGE_FILTER_MINMAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters_and_words_say_the_same() {
        assert_eq!(words(flags("SLC")), "read, smooth, draw");
        assert_eq!(words(flags("")), "nothing");
        assert_eq!(letters(flags("CLS")), "SLC");
    }
    #[test]
    fn the_old_cards_can_read_every_format() {
        for name in ["hd620", "gtx1060", "uhd"] {
            let r = Role::named(name).unwrap();
            for f in USED {
                let can = r.format(f, flags("SLWACBD"));
                assert!(can.contains(Can::SAMPLED_IMAGE), "{name} {f:?}: {}", words(can));
            }
        }
    }
}
