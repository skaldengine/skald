//! Bilder: Beschreibung, Speicher, Sichten und ihr Platz im Descriptor-Set.
use super::{Bin, Garbage, Gpu, Use, turns::Held};
use anyhow::{Context, Result};
use ash::vk;
use gpu_allocator::{
    MemoryLocation,
    vulkan::{AllocationCreateDesc, AllocationScheme},
};
use std::sync::atomic::AtomicU32;

pub struct ImageDesc<'a> {
    pub name: &'a str,
    pub format: vk::Format,
    pub size: [u32; 3],
    pub mips: u32,
    pub layers: u32,
    pub usage: vk::ImageUsageFlags,
}
impl<'a> ImageDesc<'a> {
    pub fn d2(name: &'a str, format: vk::Format, w: u32, h: u32) -> Self {
        Self {
            name,
            format,
            size: [w, h, 1],
            mips: 1,
            layers: 1,
            usage: vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC,
        }
    }
    pub fn d3(name: &'a str, format: vk::Format, w: u32, h: u32, d: u32) -> Self {
        Self { size: [w, h, d], ..Self::d2(name, format, w, h) }
    }
    /// So viele Stufen, oder weniger, wenn ein kleines Bild vorher bei einem Punkt ankommt
    pub fn mips(mut self, m: u32) -> Self {
        let edge = self.size.iter().fold(1, |a, s| a.max(*s));
        self.mips = m.min(edge.ilog2() + 1);
        self
    }
    pub fn storage(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::STORAGE;
        self
    }
    pub fn color(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::COLOR_ATTACHMENT;
        self
    }
    pub fn depth(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
        self.usage &= !vk::ImageUsageFlags::TRANSFER_DST;
        self
    }
}

pub struct Image {
    pub raw: vk::Image,
    pub view: vk::ImageView,
    pub mip_views: Vec<vk::ImageView>,
    pub format: vk::Format,
    pub size: [u32; 3],
    pub mips: u32,
    pub aspect: vk::ImageAspectFlags,
    /// Index in das bindless Textur-Array.
    pub tex: u32,
    /// Indizes in das bindless Storage-Array, einer pro Mip.
    pub rw: Vec<u32>,
    pub(crate) state: AtomicU32,
    pub(crate) alloc: Option<Held>,
    pub(crate) bin: Bin,
}
/// Wie bei Buffern. Bilder eines Fensters haben keinen eigenen Speicher und gehen mit ihm
impl Drop for Image {
    fn drop(&mut self) {
        if let Some(a) = self.alloc.take() {
            let mut v = std::mem::take(&mut self.mip_views);
            v.push(self.view);
            self.bin.lock().push(Garbage::Image(self.raw, v, a, self.tex, std::mem::take(&mut self.rw)));
        }
    }
}
impl Image {
    pub fn w(&self) -> u32 {
        self.size[0]
    }
    pub fn h(&self) -> u32 {
        self.size[1]
    }
}

/// Speicherbilder kennen kein sRGB: geschrieben wird durch eine lineare Sicht, gelesen wie gewohnt
fn stored(d: &ImageDesc) -> vk::Format {
    if d.usage.contains(vk::ImageUsageFlags::STORAGE) && d.format == vk::Format::R8G8B8A8_SRGB {
        vk::Format::R8G8B8A8_UNORM
    } else {
        d.format
    }
}

impl Gpu {
    pub fn image(&self, d: &ImageDesc) -> Result<Image> {
        let raw = self.bare_image(d)?;
        unsafe {
            let alloc = self
                .allocate(&AllocationCreateDesc {
                    name: d.name,
                    requirements: self.dev.get_image_memory_requirements(raw),
                    location: MemoryLocation::GpuOnly,
                    linear: false,
                    allocation_scheme: AllocationScheme::GpuAllocatorManaged,
                })
                .inspect_err(|_| self.dev.destroy_image(raw, None))
                .with_context(|| self.full(format!("the picture '{}' {:?}", d.name, d.size)))?;
            self.dev.bind_image_memory(raw, alloc.memory(), alloc.offset())?;
            self.dressed(d, raw, Held::Own(alloc))
        }
    }

    /// Sichten und Plätze im Descriptor-Set für ein Bild, das seinen Speicher schon hat
    pub(super) fn dressed(&self, d: &ImageDesc, raw: vk::Image, alloc: Held) -> Result<Image> {
        let store = stored(d);
        let aspect = if d.usage.contains(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT) {
            vk::ImageAspectFlags::DEPTH
        } else {
            vk::ImageAspectFlags::COLOR
        };
        let mk = |mip: u32, n: u32, format: vk::Format| {
            let usage = if format == store { d.usage } else { d.usage & !vk::ImageUsageFlags::STORAGE };
            let range = vk::ImageSubresourceRange {
                aspect_mask: aspect,
                base_mip_level: mip,
                level_count: n,
                base_array_layer: 0,
                layer_count: d.layers,
            };
            self.image_view(raw, d, format, usage, range)
        };
        let view = mk(0, d.mips, d.format)?;
        let tex = self.sampled.lock().get()?;
        let layout = if aspect == vk::ImageAspectFlags::DEPTH {
            vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL
        } else {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        };
        self.write_image(0, tex, vk::DescriptorType::SAMPLED_IMAGE, view, layout);
        let (mut mip_views, mut rw) = (vec![], vec![]);
        if d.usage.contains(vk::ImageUsageFlags::STORAGE) {
            for m in 0..d.mips {
                let v = mk(m, 1, store)?;
                let s = self.storage.lock().get()?;
                self.write_image(1, s, vk::DescriptorType::STORAGE_IMAGE, v, vk::ImageLayout::GENERAL);
                mip_views.push(v);
                rw.push(s);
            }
        }
        Ok(Image {
            raw,
            view,
            mip_views,
            format: d.format,
            size: d.size,
            mips: d.mips,
            aspect,
            tex,
            rw,
            state: AtomicU32::new(Use::Undefined as u32),
            alloc: Some(alloc),
            bin: self.garbage.clone(),
        })
    }

    /// Bild noch ohne Speicher
    pub(super) fn bare_image(&self, d: &ImageDesc) -> Result<vk::Image> {
        // Bekommt es Sichten in zwei Formaten?
        let flags = if stored(d) != d.format {
            vk::ImageCreateFlags::MUTABLE_FORMAT | vk::ImageCreateFlags::EXTENDED_USAGE
        } else {
            Default::default()
        };
        // Geladenes und Speicherbilder lesen beide Warteschlangen. Nur Zeichenflächen gehören der ersten allein:
        // Geteilt könnten manche Karten sie nicht mehr verdichten
        let drawn = vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
        let both = if d.usage.intersects(drawn) { vec![] } else { self.families() };
        let ty = if d.size[2] > 1 { vk::ImageType::TYPE_3D } else { vk::ImageType::TYPE_2D };
        self.able(d, ty, flags)?;
        let mut ci = vk::ImageCreateInfo::default()
            .flags(flags)
            .image_type(ty)
            .format(d.format)
            .extent(vk::Extent3D { width: d.size[0], height: d.size[1], depth: d.size[2] })
            .mip_levels(d.mips)
            .array_layers(d.layers)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(d.usage);
        if both.len() > 1 {
            ci = ci.sharing_mode(vk::SharingMode::CONCURRENT).queue_family_indices(&both);
        }
        Ok(unsafe { self.dev.create_image(&ci, None)? })
    }

    fn image_view(
        &self,
        raw: vk::Image,
        d: &ImageDesc,
        format: vk::Format,
        usage: vk::ImageUsageFlags,
        range: vk::ImageSubresourceRange,
    ) -> Result<vk::ImageView> {
        let ty = match (d.size[2] > 1, d.layers) {
            (true, _) => vk::ImageViewType::TYPE_3D,
            (_, 1) => vk::ImageViewType::TYPE_2D,
            _ => vk::ImageViewType::TYPE_2D_ARRAY,
        };
        let mut only = vk::ImageViewUsageCreateInfo::default().usage(usage);
        let ci = vk::ImageViewCreateInfo::default()
            .push_next(&mut only)
            .image(raw)
            .view_type(ty)
            .format(format)
            .subresource_range(range);
        Ok(unsafe { self.dev.create_image_view(&ci, None)? })
    }
}
