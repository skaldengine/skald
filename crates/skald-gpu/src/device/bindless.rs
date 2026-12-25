//! Ein Descriptor-Set für alles: Plätze für Bilder, feste Sampler und die Raytracing-Welt.
use super::{Gpu, Image};
use anyhow::{Result, ensure};
use ash::vk;

const SAMPLERS: u32 = 16;
const WORLDS: u32 = 4;
const PROMISED: u32 = 1024;
const SHARE_OF_PICTURES: u32 = 12;
const WRITTEN: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Room {
    pub textures: u32,
    pub pictures: u32,
}
impl Room {
    pub const FULL: Self = Self { textures: 16384, pictures: 4096 };
    pub fn within(places: u32) -> Self {
        let left = places.max(PROMISED) - SAMPLERS - WORLDS;
        let pictures = (left / SHARE_OF_PICTURES).min(Self::FULL.pictures);
        Self { textures: (left - 2 * pictures).min(Self::FULL.textures), pictures }
    }
    pub fn slots(self, card: &str) -> [Slots; 2] {
        let Self { textures, pictures } = self;
        let scene = format!(
            "This scene shows more textures at once than the {textures} that {card} can reach. Use fewer materials and \
             models in one scene, or let several of them share a set of textures."
        );
        let own = format!(
            "The renderer needs more pictures at once than the {pictures} that {card} can reach. Show fewer views and \
             screens at the same time."
        );
        [Slots::from(1, textures, scene), Slots::from(0, pictures, own)]
    }
}

/// Freie Nummern in einem der beiden Bilder-Felder
pub(super) struct Slots {
    pub free: Vec<u32>,
    next: u32,
    most: u32,
    full: String,
}
impl Slots {
    pub fn from(next: u32, most: u32, full: String) -> Self {
        Self { free: vec![], next, most, full }
    }
    pub fn get(&mut self) -> Result<u32> {
        match self.free.pop() {
            Some(s) => Ok(s),
            None => self.row(1),
        }
    }
    /// So viele hintereinander
    fn row(&mut self, n: u32) -> Result<u32> {
        ensure!(n <= self.most - self.next, "{}", self.full);
        self.next += n;
        Ok(self.next - n)
    }
}

pub(super) struct Bindless {
    pub set_layout: vk::DescriptorSetLayout,
    pub layout: vk::PipelineLayout,
    pub set: vk::DescriptorSet,
}
impl Bindless {
    /// `world`: mit Platz für die Raytracing-Welt
    pub fn new(dev: &ash::Device, room: Room, world: bool) -> Result<Self> {
        let all = vk::ShaderStageFlags::ALL;
        let mut bindings = vec![
            (0, vk::DescriptorType::SAMPLED_IMAGE, room.textures),
            (1, vk::DescriptorType::STORAGE_IMAGE, room.pictures),
            (2, vk::DescriptorType::SAMPLER, SAMPLERS),
            (WRITTEN, vk::DescriptorType::SAMPLED_IMAGE, room.pictures),
        ];
        if world {
            bindings.push((3, vk::DescriptorType::ACCELERATION_STRUCTURE_KHR, WORLDS));
        }
        let lb: Vec<_> = bindings
            .iter()
            .map(|(i, t, n)| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(*i)
                    .descriptor_type(*t)
                    .descriptor_count(*n)
                    .stage_flags(all)
            })
            .collect();
        let uab = vk::DescriptorBindingFlags::PARTIALLY_BOUND
            | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND
            | vk::DescriptorBindingFlags::UPDATE_UNUSED_WHILE_PENDING;
        let fl = [uab, uab, vk::DescriptorBindingFlags::PARTIALLY_BOUND, uab, uab];
        let mut bf = vk::DescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(&fl[..bindings.len()]);
        unsafe {
            let set_layout = dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default()
                    .flags(vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL)
                    .bindings(&lb)
                    .push_next(&mut bf),
                None,
            )?;
            let sizes: Vec<_> =
                bindings.iter().map(|(_, t, n)| vk::DescriptorPoolSize { ty: *t, descriptor_count: *n }).collect();
            let pool = dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND)
                    .max_sets(1)
                    .pool_sizes(&sizes),
                None,
            )?;
            let set = dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&[set_layout]),
            )?[0];
            let pc = [vk::PushConstantRange { stage_flags: all, offset: 0, size: 128 }];
            let layout = dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[set_layout]).push_constant_ranges(&pc),
                None,
            )?;
            Ok(Self { set_layout, layout, set })
        }
    }

    /// Feste Sampler. Reihenfolge muss zu shaders/common.slang passen.
    /// Den kleinsten statt des mittleren Werts gibt es nur mit `minmax`
    pub fn samplers(&self, dev: &ash::Device, minmax: bool) -> Result<()> {
        let lin = vk::Filter::LINEAR;
        let near = vk::Filter::NEAREST;
        let (rep, clamp) = (vk::SamplerAddressMode::REPEAT, vk::SamplerAddressMode::CLAMP_TO_EDGE);
        for (i, (f, a, aniso, least)) in [
            (lin, rep, 8.0, None),
            (lin, clamp, 0.0, None),
            (near, clamp, 0.0, None),
            (lin, clamp, 0.0, Some(vk::SamplerReductionMode::MIN)),
            (lin, rep, 0.0, None),
        ]
        .into_iter()
        .enumerate()
        {
            let mut red = vk::SamplerReductionModeCreateInfo::default()
                .reduction_mode(least.unwrap_or(vk::SamplerReductionMode::WEIGHTED_AVERAGE));
            let mut ci = vk::SamplerCreateInfo::default()
                .mag_filter(f)
                .min_filter(f)
                .mipmap_mode(if f == lin && least.is_none() {
                    vk::SamplerMipmapMode::LINEAR
                } else {
                    vk::SamplerMipmapMode::NEAREST
                })
                .address_mode_u(a)
                .address_mode_v(a)
                .address_mode_w(a)
                .anisotropy_enable(aniso > 1.0)
                .max_anisotropy(aniso)
                .max_lod(vk::LOD_CLAMP_NONE);
            if minmax && least.is_some() {
                ci = ci.push_next(&mut red);
            }
            unsafe {
                let s = dev.create_sampler(&ci, None)?;
                dev.update_descriptor_sets(
                    &[vk::WriteDescriptorSet::default()
                        .dst_set(self.set)
                        .dst_binding(2)
                        .dst_array_element(i as u32)
                        .descriptor_type(vk::DescriptorType::SAMPLER)
                        .image_info(&[vk::DescriptorImageInfo { sampler: s, ..Default::default() }])],
                    &[],
                );
            }
        }
        Ok(())
    }
}

impl Gpu {
    /// Zusammenhängende Nummern, auch wenn andere Threads gleichzeitig Bilder anlegen.
    pub fn reserve_images(&self, n: u32) -> Result<u32> {
        self.sampled.lock().row(n)
    }
    /// Ein Bild zusätzlich unter einer festen Nummer eintragen: 0 oder aus `reserve_images`.
    pub fn fixed_image(&self, img: &Image, slot: u32) {
        let layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        self.write_image(0, slot, vk::DescriptorType::SAMPLED_IMAGE, img.view, layout);
    }
    pub(super) fn write_storage(&self, slot: u32, view: vk::ImageView) {
        let layout = vk::ImageLayout::GENERAL;
        self.write_image(1, slot, vk::DescriptorType::STORAGE_IMAGE, view, layout);
        self.write_image(WRITTEN, slot, vk::DescriptorType::SAMPLED_IMAGE, view, layout);
    }
    pub(super) fn write_image(
        &self,
        binding: u32,
        idx: u32,
        ty: vk::DescriptorType,
        view: vk::ImageView,
        layout: vk::ImageLayout,
    ) {
        let info = [vk::DescriptorImageInfo { sampler: vk::Sampler::null(), image_view: view, image_layout: layout }];
        unsafe {
            self.dev.update_descriptor_sets(
                &[vk::WriteDescriptorSet::default()
                    .dst_set(self.set)
                    .dst_binding(binding)
                    .dst_array_element(idx)
                    .descriptor_type(ty)
                    .image_info(&info)],
                &[],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_full_table_is_an_error() {
        let mut s = Slots::from(1, 4, "full".into());
        assert_eq!((s.get().unwrap(), s.row(2).unwrap()), (1, 2));
        assert_eq!((s.get().unwrap_err().to_string(), s.row(1).is_err()), ("full".into(), true));
        s.free.push(3);
        assert_eq!(s.get().unwrap(), 3);
    }
    #[test]
    fn shaders_know_where_storage_images_are_read() {
        let text = include_str!("../../../../shaders/image_access.slang");
        assert!(text.contains(&format!("[[vk::binding({WRITTEN}, 0)]]")));
    }
    #[test]
    fn a_small_card_gets_tables_of_its_size() {
        for places in [0, 1024, 6160, 24_612, 100_000, u32::MAX] {
            let Room { textures, pictures } = Room::within(places);
            assert!(textures + 2 * pictures + SAMPLERS + WORLDS <= places.max(PROMISED), "{places}");
            assert!(textures >= 800 && pictures >= 80, "{places}");
        }
        assert_eq!(Room::within(6160), Room { textures: 5118, pictures: 511 });
        assert_eq!(Room::within(u32::MAX), Room::FULL);
        let [mut textures, _] = Room::within(6160).slots("Intel HD 620");
        let e = textures.row(5118).unwrap_err().to_string();
        assert!(e.starts_with("This scene shows more textures at once than the 5118 that Intel HD 620 can reach."));
    }
}
