//! Die Bilder des Fensters: anlegen, bei neuer Größe ersetzen und das nächste holen.
use crate::{Gpu, Image, Use};
use anyhow::Result;
use ash::{khr, vk};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Instant,
};

/// Wie Bilder auf den Bildschirm warten
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sync {
    /// Jedes Bild wartet auf den Bildschirm
    #[default]
    On,
    /// Wie `On`, aber ein verspätetes Bild erscheint sofort
    Adaptive,
    /// Ungebremst rechnen, zeigen, was zuletzt fertig wurde
    Fast,
    /// Sofort zeigen, auch mitten im Bildaufbau
    Off,
}
impl Sync {
    fn modes(self) -> &'static [vk::PresentModeKHR] {
        use vk::PresentModeKHR as M;
        match self {
            Self::On => &[],
            Self::Adaptive => &[M::FIFO_RELAXED],
            Self::Fast => &[M::MAILBOX, M::IMMEDIATE],
            Self::Off => &[M::IMMEDIATE, M::MAILBOX],
        }
    }
}
/// Farbraum eines Bildschirms mit hohem Kontrast
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdrSpace {
    /// Linear, 1.0 = 80 cd/m²
    Linear = 1,
    /// Rec. 2020 mit der Kurve PQ
    Pq = 2,
}

pub struct Swapchain {
    gpu: Arc<Gpu>,
    pub surface: vk::SurfaceKHR,
    sl: khr::surface::Instance,
    pub(crate) loader: khr::swapchain::Device,
    pub(crate) raw: vk::SwapchainKHR,
    pub images: Vec<Image>,
    pub(crate) done: Vec<vk::Semaphore>,
    pub sync: Sync,
    /// HDR, falls der Bildschirm es gerade kann. Gilt ab dem nächsten [`Self::resize`]
    pub want_hdr: bool,
    pub hdr: Option<HdrSpace>,
    /// Kann der Bildschirm gerade HDR?
    pub can_hdr: bool,
}

impl Swapchain {
    pub fn new(
        gpu: &Arc<Gpu>,
        display: raw_window_handle::RawDisplayHandle,
        window: raw_window_handle::RawWindowHandle,
        size: (u32, u32),
        sync: Sync,
        want_hdr: bool,
    ) -> Result<Self> {
        let surface = unsafe { ash_window::create_surface(&gpu.entry, &gpu.instance, display, window, None)? };
        let mut s = Self {
            sl: khr::surface::Instance::new(&gpu.entry, &gpu.instance),
            loader: khr::swapchain::Device::new(&gpu.instance, &gpu.dev),
            gpu: gpu.clone(),
            surface,
            raw: vk::SwapchainKHR::null(),
            images: vec![],
            done: vec![],
            sync,
            want_hdr,
            hdr: None,
            can_hdr: false,
        };
        s.resize(size)?;
        Ok(s)
    }

    pub fn resize(&mut self, size: (u32, u32)) -> Result<()> {
        unsafe {
            self.gpu.wait_idle();
            let caps = self.sl.get_physical_device_surface_capabilities(self.gpu.phys, self.surface)?;
            let modes = self.sl.get_physical_device_surface_present_modes(self.gpu.phys, self.surface)?;
            let formats = self.sl.get_physical_device_surface_formats(self.gpu.phys, self.surface)?;
            let wide = hdr_format(&formats);
            self.can_hdr = wide.is_some();
            let wide = wide.filter(|_| self.want_hdr);
            self.hdr = wide.map(|w| w.1);
            // UNORM: die Tonkurve schreibt bereits sRGB-kodiert.
            let plain = |f: &&vk::SurfaceFormatKHR| {
                matches!(f.format, vk::Format::B8G8R8A8_UNORM | vk::Format::R8G8B8A8_UNORM)
                    && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            };
            let fmt = wide.map_or_else(|| formats.iter().find(plain).copied().unwrap_or(formats[0]), |w| w.0);
            let extent = if caps.current_extent.width != u32::MAX {
                caps.current_extent
            } else {
                vk::Extent2D { width: size.0, height: size.1 }
            };
            if extent.width == 0 || extent.height == 0 {
                return Ok(());
            }
            let mode = *self.sync.modes().iter().find(|m| modes.contains(m)).unwrap_or(&vk::PresentModeKHR::FIFO);
            let max = if caps.max_image_count == 0 { 8 } else { caps.max_image_count };
            let old = self.raw;
            self.raw = self.loader.create_swapchain(
                &vk::SwapchainCreateInfoKHR::default()
                    .surface(self.surface)
                    .min_image_count((caps.min_image_count + 1).max(3).min(max))
                    .image_format(fmt.format)
                    .image_color_space(fmt.color_space)
                    .image_extent(extent)
                    .image_array_layers(1)
                    .image_usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::COLOR_ATTACHMENT)
                    .pre_transform(caps.current_transform)
                    .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                    .present_mode(mode)
                    .clipped(true)
                    .old_swapchain(old),
                None,
            )?;
            for i in self.images.drain(..) {
                self.gpu.dev.destroy_image_view(i.view, None);
            }
            for s in self.done.drain(..) {
                self.gpu.dev.destroy_semaphore(s, None);
            }
            if old != vk::SwapchainKHR::null() {
                self.loader.destroy_swapchain(old, None);
            }
            for raw in self.loader.get_swapchain_images(self.raw)? {
                let view = self.gpu.dev.create_image_view(
                    &vk::ImageViewCreateInfo::default()
                        .image(raw)
                        .view_type(vk::ImageViewType::TYPE_2D)
                        .format(fmt.format)
                        .subresource_range(vk::ImageSubresourceRange {
                            aspect_mask: vk::ImageAspectFlags::COLOR,
                            base_mip_level: 0,
                            level_count: 1,
                            base_array_layer: 0,
                            layer_count: 1,
                        }),
                    None,
                )?;
                self.images.push(Image {
                    raw,
                    view,
                    mip_views: vec![],
                    format: fmt.format,
                    size: [extent.width, extent.height, 1],
                    mips: 1,
                    aspect: vk::ImageAspectFlags::COLOR,
                    tex: u32::MAX,
                    rw: vec![],
                    state: AtomicU32::new(Use::Undefined as u32),
                    alloc: None,
                });
                self.done.push(self.gpu.dev.create_semaphore(&Default::default(), None)?);
            }
        }
        Ok(())
    }

    /// Nächstes Fensterbild. `None`: Fenster neu anlegen. Erst nach [`Gpu::begin`] aufrufen.
    pub fn acquire(&self, cmd: &crate::Cmd) -> Result<Option<u32>> {
        let sem = self.gpu.frames[cmd.idx].lock().acquire;
        let t = Instant::now();
        let r = unsafe { self.loader.acquire_next_image(self.raw, u64::MAX, sem, vk::Fence::null()) };
        self.gpu.waited.fetch_add(t.elapsed().as_micros() as u64, Ordering::Relaxed);
        match r {
            Ok((i, _)) => Ok(Some(i)),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}

/// Bestes Format für HDR, das der Bildschirm in diesem Moment anbietet
fn hdr_format(all: &[vk::SurfaceFormatKHR]) -> Option<(vk::SurfaceFormatKHR, HdrSpace)> {
    use vk::{ColorSpaceKHR as C, Format as F};
    let find = |f: F, c: C| all.iter().find(|x| x.format == f && x.color_space == c).copied();
    let pq = [F::A2B10G10R10_UNORM_PACK32, F::A2R10G10B10_UNORM_PACK32]
        .into_iter()
        .find_map(|f| find(f, C::HDR10_ST2084_EXT))
        .map(|f| (f, HdrSpace::Pq));
    pq.or_else(|| Some((find(F::R16G16B16A16_SFLOAT, C::EXTENDED_SRGB_LINEAR_EXT)?, HdrSpace::Linear)))
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        unsafe {
            self.gpu.wait_idle();
            for i in self.images.drain(..) {
                self.gpu.dev.destroy_image_view(i.view, None);
            }
            for s in self.done.drain(..) {
                self.gpu.dev.destroy_semaphore(s, None);
            }
            self.loader.destroy_swapchain(self.raw, None);
            self.sl.destroy_surface(self.surface, None);
        }
    }
}
