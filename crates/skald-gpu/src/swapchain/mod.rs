//! Die Bilder des Fensters: anlegen und bei neuer Größe ersetzen.
mod acquire;
mod pacer;

pub use acquire::Shot;
pub(crate) use pacer::Pacer;

use crate::{Gpu, Image, Use};
use anyhow::{Context, Result};
use ash::{khr, vk};
use parking_lot::Mutex;
use std::sync::{Arc, atomic::AtomicU32};

/// Mehr, als je zugleich geholt und noch nicht verbraucht sind
const SEMS: usize = 8;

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
    /// Meldungen, dass ein geholtes Bild frei ist, reihum
    sems: Vec<vk::Semaphore>,
    turn: AtomicU32,
    early: Mutex<Option<Shot>>,
    pub(crate) lock: Arc<Mutex<()>>,
    /// Je gezeichnetem Bild zwei zeigen, siehe [`Self::twice`]
    pub(crate) pacer: Option<Pacer>,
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
            loader: khr::swapchain::Device::new(&gpu.hooked, &gpu.dev),
            gpu: gpu.clone(),
            surface,
            raw: vk::SwapchainKHR::null(),
            images: vec![],
            done: vec![],
            sems: vec![],
            turn: AtomicU32::new(0),
            early: Mutex::new(None),
            lock: Arc::new(Mutex::new(())),
            pacer: None,
            sync,
            want_hdr,
            hdr: None,
            can_hdr: false,
        };
        s.resize(size)?;
        Ok(s)
    }

    /// Platz für zwei Bilder je gezeichnetem Bild schaffen oder aufgeben. Rückgabe: ob es sie jetzt gibt
    pub fn twice(&mut self, on: bool) -> Result<bool> {
        let on = on && self.side().is_some();
        if on != self.pacer.is_some() {
            let [w, h, _] = self.images.first().map_or([0; 3], |i| i.size);
            self.build((w, h), on)?;
        }
        Ok(self.pacer.is_some())
    }
    pub fn shows_twice(&self) -> bool {
        self.pacer.is_some()
    }
    /// Abstände der seit dem letzten Aufruf gezeigten Bilder (ms). Leer, solange es keine errechneten gibt
    pub fn gaps(&self) -> Vec<f32> {
        self.pacer.as_ref().map(Pacer::gaps).unwrap_or_default()
    }
    /// Warten, bis alles vor dem letzten Bild angezeigt ist
    pub fn catch_up(&self) {
        self.pacer.iter().for_each(Pacer::catch_up);
    }
    /// Die zweite Warteschlange, falls sie in dieses Fenster zeigen darf
    fn side(&self) -> Option<(vk::Queue, u32)> {
        let (g, s) = (&self.gpu, self.gpu.side.as_ref()?);
        let may = unsafe { self.sl.get_physical_device_surface_support(g.phys, s.family, self.surface) };
        may.unwrap_or(false).then_some((s.show, s.family))
    }
    pub fn resize(&mut self, size: (u32, u32)) -> Result<()> {
        let twice = self.pacer.is_some();
        self.build(size, twice)
    }
    fn build(&mut self, size: (u32, u32), twice: bool) -> Result<()> {
        // Erst zu Ende zeigen, was noch unterwegs ist
        self.pacer = None;
        *self.early.lock() = None;
        let side = self.side().filter(|_| twice);
        let families = [self.gpu.family, side.map_or(0, |s| s.1)];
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
            let fmt = wide.map(|w| w.0).or_else(|| formats.iter().find(plain).or(formats.first()).copied());
            let fmt = fmt.context("The graphics driver offers no picture format for this window.")?;
            let extent = if caps.current_extent.width != u32::MAX {
                caps.current_extent
            } else {
                let (lo, hi) = (caps.min_image_extent, caps.max_image_extent);
                let fit = |v: u32, lo: u32, hi: u32| if v == 0 { 0 } else { v.min(hi).max(lo) };
                vk::Extent2D { width: fit(size.0, lo.width, hi.width), height: fit(size.1, lo.height, hi.height) }
            };
            if extent.width == 0 || extent.height == 0 {
                return Ok(());
            }
            let mode = *self.sync.modes().iter().find(|m| modes.contains(m)).unwrap_or(&vk::PresentModeKHR::FIFO);
            // Undurchsichtig, wo es das gibt. Sonst das Erste, was der Treiber kann: Das Bild ist überall deckend
            use vk::CompositeAlphaFlagsKHR as Alpha;
            let opaque = [Alpha::OPAQUE, Alpha::INHERIT, Alpha::PRE_MULTIPLIED, Alpha::POST_MULTIPLIED];
            let opaque = opaque.into_iter().find(|a| caps.supported_composite_alpha.contains(*a));
            let max = if caps.max_image_count == 0 { 8 } else { caps.max_image_count };
            let old = self.raw;
            // Eins ist zu sehen, je zwei gehören zum vorigen und zum nächsten gezeichneten Bild
            let count = if twice { (caps.min_image_count + 3).max(5) } else { (caps.min_image_count + 1).max(3) };
            let (sharing, families) = if twice {
                (vk::SharingMode::CONCURRENT, &families[..])
            } else {
                (vk::SharingMode::EXCLUSIVE, &families[..1])
            };
            self.raw = self.loader.create_swapchain(
                &vk::SwapchainCreateInfoKHR::default()
                    .surface(self.surface)
                    .image_sharing_mode(sharing)
                    .queue_family_indices(families)
                    .min_image_count(count.min(max))
                    .image_format(fmt.format)
                    .image_color_space(fmt.color_space)
                    .image_extent(extent)
                    .image_array_layers(1)
                    .image_usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::COLOR_ATTACHMENT)
                    .pre_transform(caps.current_transform)
                    .composite_alpha(opaque.unwrap_or(Alpha::OPAQUE))
                    .present_mode(mode)
                    .clipped(true)
                    .old_swapchain(old),
                None,
            )?;
            for i in self.images.drain(..) {
                self.gpu.dev.destroy_image_view(i.view, None);
            }
            for s in self.done.drain(..).chain(self.sems.drain(..)) {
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
                    bin: self.gpu.garbage.clone(),
                });
                self.done.push(self.gpu.dev.create_semaphore(&Default::default(), None)?);
            }
            for _ in 0..SEMS {
                self.sems.push(self.gpu.dev.create_semaphore(&Default::default(), None)?);
            }
        }
        if let Some((queue, _)) = side {
            let (gpu, loader, lock) = (self.gpu.clone(), self.loader.clone(), self.lock.clone());
            self.pacer = Some(Pacer::new(pacer::Line { gpu, loader, raw: self.raw, queue, lock })?);
        }
        Ok(())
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
        self.pacer = None;
        unsafe {
            self.gpu.wait_idle();
            for i in self.images.drain(..) {
                self.gpu.dev.destroy_image_view(i.view, None);
            }
            for s in self.done.drain(..).chain(self.sems.drain(..)) {
                self.gpu.dev.destroy_semaphore(s, None);
            }
            self.loader.destroy_swapchain(self.raw, None);
            self.sl.destroy_surface(self.surface, None);
        }
    }
}
