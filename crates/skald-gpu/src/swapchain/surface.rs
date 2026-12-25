use super::Swapchain;
use crate::Gpu;
use anyhow::{Result, bail};
use ash::{khr, vk};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

pub(super) struct Host {
    pub display: RawDisplayHandle,
    pub window: RawWindowHandle,
}
#[allow(unsafe_code, reason = "numbers and pointers that only the driver reads, and the window outlives its pictures")]
unsafe impl Send for Host {}
#[allow(unsafe_code, reason = "see Send")]
unsafe impl Sync for Host {}

impl Host {
    pub fn surface(&self, gpu: &Gpu, sl: &khr::surface::Instance) -> Result<vk::SurfaceKHR> {
        unsafe {
            let s = ash_window::create_surface(&gpu.entry, &gpu.instance, self.display, self.window, None)?;
            if !sl.get_physical_device_surface_support(gpu.phys, gpu.family, s).unwrap_or(false) {
                sl.destroy_surface(s, None);
                bail!(
                    "{} cannot show pictures in this window. If the computer has another graphics card, name it in the \
                     environment variable SKALD_CARD; `skald doctor` lists them.",
                    gpu.limits.name
                );
            }
            Ok(s)
        }
    }
}

impl Swapchain {
    pub(super) fn caps(&mut self) -> Result<vk::SurfaceCapabilitiesKHR> {
        let ask = |s: &Self| unsafe { s.sl.get_physical_device_surface_capabilities(s.gpu.phys, s.surface) };
        let first = ask(self);
        if !matches!(first, Err(vk::Result::ERROR_SURFACE_LOST_KHR)) {
            return self.gpu.told(first);
        }
        log::warn!("The graphics driver lost the window, its pictures are created anew");
        self.clear();
        unsafe {
            self.loader.destroy_swapchain(std::mem::take(&mut self.raw), None);
            self.sl.destroy_surface(std::mem::take(&mut self.surface), None);
        }
        self.surface = self.host.surface(&self.gpu, &self.sl)?;
        let again = ask(self);
        self.gpu.told(again)
    }
    pub(super) fn clear(&mut self) {
        unsafe {
            for i in self.images.drain(..) {
                self.gpu.dev.destroy_image_view(i.view, None);
            }
            for s in self.done.drain(..).chain(self.sems.drain(..)) {
                self.gpu.dev.destroy_semaphore(s, None);
            }
        }
    }
}
